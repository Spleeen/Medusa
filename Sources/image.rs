// Date : 01/01/2027
// Composition BGRA et presse-papiers Windows.
use super::*;
fn kernel(size: usize, margin: usize, shift: usize) -> Vec<f64> {
    let sigma = margin as f64 / 3.;
    let mut sum = vec![0.];
    for i in 0..=2 * margin {
        let x = (i as f64 - margin as f64) / sigma;
        sum.push(sum.last().unwrap() + (-0.5 * x * x).exp());
    }
    let cdf = |n: usize| sum[n.min(2 * margin + 1)] / sum.last().unwrap();
    (0..size + 2 * margin + shift)
        .map(|i| {
            let a = (i + 1).saturating_sub(shift);
            cdf(a) - cdf(a.saturating_sub(size))
        })
        .collect()
}

// GlobalAlloc owns the final DIB. Only Windows owns it after SetClipboardData succeeds.
pub struct Block {
    handle: HGLOBAL,
    data: *mut u8,
    len: usize,
}
impl Block {
    fn new(len: usize) -> Option<Self> {
        unsafe {
            let handle = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, len);
            if handle.is_null() {
                return None;
            }
            let data = GlobalLock(handle).cast::<u8>();
            if data.is_null() {
                GlobalFree(handle);
                return None;
            }
            Some(Self { handle, data, len })
        }
    }
    fn bytes(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.data, self.len) }
    }
    fn unlock(&mut self) {
        if !self.data.is_null() {
            unsafe {
                GlobalUnlock(self.handle);
            }
            self.data = null_mut();
        }
    }
}
impl Drop for Block {
    fn drop(&mut self) {
        self.unlock();
        if !self.handle.is_null() {
            unsafe {
                GlobalFree(self.handle);
            }
        }
    }
}
#[cfg(test)]
impl std::ops::Deref for Block {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        assert!(!self.data.is_null());
        unsafe { std::slice::from_raw_parts(self.data, self.len) }
    }
}
struct Layout {
    x: Vec<f64>,
    y: Vec<f64>,
    m: usize,
    w: usize,
    h: usize,
    stride: usize,
}
impl Layout {
    fn new(w: usize, h: usize, dpi: u32, stride: usize) -> Self {
        let dpi = dpi.clamp(96, 480);
        let m = (36 * dpi / 96) as usize;
        Self {
            x: kernel(w, m, 0),
            y: kernel(h, m, (8 * dpi / 96) as usize),
            m,
            w,
            h,
            stride,
        }
    }
    fn size(&self) -> usize {
        4 * self.x.len() * self.y.len()
    }
    fn paint<const PNG: bool>(&self, src: &[u8], out: &mut [u8]) {
        let m = self.m;
        let width = self.x.len();
        for (j, row) in out.chunks_exact_mut(4 * width).enumerate() {
            let inner = (m..m + self.h).contains(&j);
            if inner {
                let offset = (j - m) * self.stride;
                let pixels = &src[offset..offset + 4 * self.w];
                for (a, b) in pixels
                    .chunks_exact(4)
                    .zip(row[4 * m..4 * (m + self.w)].chunks_exact_mut(4))
                {
                    let v = u32::from_le_bytes(a.try_into().unwrap());
                    let rgb = if PNG {
                        v.swap_bytes().rotate_right(8)
                    } else {
                        v
                    };
                    let value = if v == u32::from_le_bytes(EMPTY) {
                        0
                    } else {
                        rgb | 0xff000000
                    };
                    b.copy_from_slice(&value.to_le_bytes());
                }
            }
            let mut paint = |i: usize| row[i * 4 + 3] = (76. * self.x[i] * self.y[j]).round() as u8;
            if inner {
                for i in 0..m {
                    paint(i);
                    paint(width - 1 - i);
                }
            } else {
                for i in 0..width {
                    paint(i)
                }
            }
        }
    }
    fn dib(&self, n: usize) -> Option<Block> {
        let mut b = Block::new(n + self.size())?;
        let buf = b.bytes();
        for (chunk, value) in buf.chunks_exact_mut(4).zip([
            n as i32,
            self.x.len() as i32,
            -(self.y.len() as i32),
            0x200001,
            if n == 124 { 3 } else { 0 },
            self.size() as i32,
        ]) {
            chunk.copy_from_slice(&value.to_le_bytes());
        }
        if n == 124 {
            for (dst, v) in buf[40..60].chunks_exact_mut(4).zip([
                0xff0000u32,
                0xff00,
                0xff,
                0xff000000,
                0x73524742,
            ]) {
                dst.copy_from_slice(&v.to_le_bytes());
            }
            buf[108] = 4;
        }
        Some(b)
    }
    fn windows(&self, src: &[u8]) -> Option<(Block, Block)> {
        let mut alpha = self.dib(124)?;
        let mut flat = self.dib(40)?;
        let bgra = &mut alpha.bytes()[124..];
        self.paint::<false>(src, bgra);
        for (src, dst) in bgra
            .chunks_exact(4)
            .zip(flat.bytes()[40..].chunks_exact_mut(4))
        {
            let v = u32::from_le_bytes(src.try_into().unwrap());
            let l = 255 - (v >> 24);
            let value = if l == 0 { v } else { 0xff000000 | l * 0x010101 };
            dst.copy_from_slice(&value.to_le_bytes());
        }
        Some((alpha, flat))
    }
    fn png(&self, src: &[u8]) -> Option<Vec<u8>> {
        let mut pixels = vec![0; self.size()];
        self.paint::<true>(src, &mut pixels);
        let mut data = Vec::new();
        let mut e = png::Encoder::new(&mut data, self.x.len() as u32, self.y.len() as u32);
        e.set_color(png::ColorType::Rgba);
        e.set_compression(png::Compression::Fastest);
        let mut writer = e.write_header().ok()?;
        writer.write_image_data(&pixels).ok()?;
        writer.finish().ok()?;
        Some(data)
    }
}
#[cfg(test)]
pub fn compose(px: &[u8], w: usize, h: usize, dpi: u32) -> Vec<u8> {
    let l = Layout::new(w, h, dpi, 4 * w);
    let mut result = vec![0; l.size()];
    l.paint::<false>(px, &mut result);
    result
}
#[cfg(test)]
pub fn formats(px: &[u8], w: usize, h: usize, dpi: u32) -> Option<[Block; 3]> {
    strided(px, w, h, dpi, w * 4)
}
pub fn strided(px: &[u8], w: usize, h: usize, dpi: u32, stride: usize) -> Option<[Block; 3]> {
    if w == 0 || h == 0 || stride < 4 * w || px.len() < (h - 1) * stride + 4 * w {
        return None;
    }
    let layout = Layout::new(w, h, dpi, stride);
    let (png, (alpha, flat)) = std::thread::scope(|s| {
        let job = if w * h >= 512 * 512 {
            std::thread::Builder::new()
                .spawn_scoped(s, || layout.png(px))
                .ok()
        } else {
            None
        };
        let pair = layout.windows(px)?;
        let png = match job {
            Some(t) => t.join().ok()??,
            None => layout.png(px)?,
        };
        Some((png, pair))
    })?;
    let mut block = Block::new(png.len())?;
    block.bytes().copy_from_slice(&png);
    Some([block, alpha, flat])
}
pub unsafe fn publish(hwnd: HWND, mut blocks: [Block; 3]) -> bool {
    let ids = [RegisterClipboardFormatW(w!("PNG")), 17, 8];
    for b in &mut blocks {
        b.unlock();
    }
    for _ in 0..6 {
        if OpenClipboard(hwnd) != 0 {
            let mut ok = false;
            if EmptyClipboard() != 0 {
                for (id, mut b) in ids.into_iter().zip(blocks) {
                    if id != 0 && !SetClipboardData(id, b.handle).is_null() {
                        b.handle = null_mut();
                        ok = true;
                    }
                }
            }
            return CloseClipboard() != 0 && ok;
        }
        std::thread::sleep(std::time::Duration::from_millis(12));
    }
    false
}
#[test]
fn shadow_and_formats() {
    for (w, h, dpi) in [(1, 1, 96), (320, 240, 96), (500, 300, 144), (90, 60, 192)] {
        let p = [8, 42, 197, 0].repeat(w * h);
        let [png, b, f] = formats(&p, w, h, dpi).unwrap();
        let m = (36 * dpi / 96) as usize;
        let width = w + 2 * m;
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&b[124..128], &[0; 4]);
        assert_eq!(&f[40..44], &[255; 4]);
        let mut reader = png::Decoder::new(std::io::Cursor::new(&png[..]))
            .read_info()
            .unwrap();
        let mut decoded = vec![0; reader.output_buffer_size().unwrap()];
        reader.next_frame(&mut decoded).unwrap();
        for (i, c) in b[124..].chunks_exact(4).enumerate() {
            if (m..m + w).contains(&(i % width)) && (m..m + h).contains(&(i / width)) {
                assert_eq!(c, [8, 42, 197, 255]);
                assert_eq!(&decoded[4 * i..4 * i + 4], &[197, 42, 8, 255]);
                assert_eq!(&f[40 + 4 * i..44 + 4 * i], c);
            } else {
                assert_eq!(c[..3], [0; 3]);
                assert!(c[3] <= 76);
                assert_eq!(f[40 + 4 * i], 255 - c[3]);
            }
        }
    }
}
