// Date : 01/01/2027
// Contrôles sur bureau de test et station privée.
use super::*;
use std::time::Instant;
#[test]
fn latency() {
    let px = [18, 80, 209, 255].repeat(1920 * 1080);
    let start = Instant::now();
    for _ in 0..10 {
        std::hint::black_box(image::compose(&px, 1920, 1080, 96));
    }
    println!("Ombre et composition {:?}", start.elapsed() / 10);
    let start = Instant::now();
    for _ in 0..10 {
        std::hint::black_box(image::formats(&px, 1920, 1080, 96).unwrap());
    }
    println!("Préparation {:?}", start.elapsed() / 10);
}
#[test]
#[ignore]
fn desktop() {
    unsafe {
        assert_eq!(std::env::var("TEST_CAPTURE").unwrap(), "desktop");
        let control = window();
        CONTROL.set(control);
        let hw = control;
        assert!(!hw.is_null());
        let make = |x: i32| {
            CreateWindowExW(
                0,
                w!("STATIC"),
                w!("test"),
                WS_POPUP | WS_VISIBLE | 6 | 0x100,
                x,
                50,
                360,
                240,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            )
        };
        let a = make(50);
        let b = make(300);
        assert!(!a.is_null() && !b.is_null());
        UpdateWindow(a);
        UpdateWindow(b);
        // Une fenêtre de premier plan peut peindre après ses voisines sans être invisible.
        SetWindowLongW(b, GWL_EXSTYLE, WS_EX_TRANSPARENT as i32);
        let initial = GetForegroundWindow();
        assert_eq!(WindowFromPoint(POINT { x: 90, y: 100 }), a);
        let now = Instant::now();
        SendMessageW(control, WM_HOTKEY, 1, 0x340001);
        let first = GLASS.get();
        assert!(!first.is_null());
        SetWindowPos(
            first,
            HWND_NOTOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
        SendMessageW(control, WM_HOTKEY, 1, 0x340001);
        let hw = GLASS.get();
        assert_ne!(hw, first);
        assert_ne!(GetWindowLongW(hw, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST, 0);
        println!("Entrée {:?}", now.elapsed());
        assert_ne!(IsWindowVisible(hw), 0);
        SendMessageW(hw, WM_SETCURSOR, hw as usize, 1);
        assert_eq!(GetCursor(), LoadCursorW(null_mut(), IDC_ARROW));
        for x in [80, 320, 500, 90, 301, 299, 320, 90] {
            assert_eq!(WindowFromPoint(POINT { x, y: 100 }), hw);
            let mut pt = POINT { x, y: 100 };
            ScreenToClient(hw, &mut pt);
            println!("point {} {}", pt.x, pt.y);
            SendMessageW(
                hw,
                WM_MOUSEMOVE,
                0,
                ((pt.x & 65535) | (pt.y << 16)) as isize,
            );
            UpdateWindow(hw);
            SCENE.with_borrow(|s| {
                let s = s.as_ref().unwrap();
                assert_eq!(s.list[s.active.unwrap()].hw, if x < 300 { a } else { b });
            });
        }
        assert_eq!(
            SendMessageW(hw, WM_MOUSEACTIVATE, 0, 0),
            MA_NOACTIVATE as isize
        );
        assert_eq!(initial, GetForegroundWindow());
        let before = GetClipboardSequenceNumber();
        SendMessageW(hw, WM_HOTKEY, 2, 0);
        assert_eq!(IsWindowVisible(hw), 0);
        assert_eq!(GetClipboardSequenceNumber(), before);
        assert_eq!(WindowFromPoint(POINT { x: 90, y: 100 }), a);
        SetWindowLongW(b, GWL_EXSTYLE, 0);
        let shape = CreateRectRgn(70, 0, 360, 240);
        assert_ne!(SetWindowRgn(b, shape, 1), 0);
        SendMessageW(control, WM_HOTKEY, 1, 0x340001);
        SCENE.with_borrow(|cell| {
            let s = cell.as_ref().unwrap();
            for (x, expected) in [(321, a), (390, b), (369, a), (370, b)] {
                assert_eq!(s.list[s.hit(x, 100).unwrap()].hw, expected);
            }
        });
        stop();
        let mut pid = 0;
        GetWindowThreadProcessId(a, &mut pid);
        let t = Target {
            hw: a,
            r: frame(a).unwrap(),
            pid,
            valid: true,
        };
        let [pic, b5, _] = capture(t).unwrap();
        preview_png("window", &pic);
        ShowWindow(a, SW_MINIMIZE);
        assert!(capture(t).is_none());
        ShowWindow(a, SW_RESTORE);
        assert!(capture(t).is_some());
        for lang in 0..=1 {
            for mode in 1..=2 {
                let d = settings::preview(lang, mode);
                assert!(!d.is_null());
                RedrawWindow(
                    d,
                    null(),
                    null_mut(),
                    RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN | RDW_UPDATENOW,
                );
                UpdateWindow(d);
                let mut v = RECT::default();
                GetWindowRect(d, &mut v);
                let surf = Surface::new(v.right - v.left, v.bottom - v.top).unwrap();
                // WM_PRINT demande aux composants natifs de peindre aussi leurs enfants sur le bureau isolé.
                SendMessageW(d, WM_PRINT, surf.dc as usize, 0x1e);
                let body = surf
                    .slice()
                    .chunks_exact((surf.w * 4) as usize)
                    .skip(32)
                    .take((surf.h - 48) as usize);
                let varied = body
                    .filter(|line| {
                        line[64..line.len() - 64]
                            .chunks_exact(4)
                            .any(|p| p[..3] != line[64..67])
                    })
                    .count();
                assert!(varied > 20, "contenu absent {lang} {mode} {varied}");
                let [p, _, _] =
                    image::formats(surf.slice(), surf.w as usize, surf.h as usize, 96).unwrap();
                preview_png(&format!("settings{lang}{mode}"), &p);
                DestroyWindow(d);
            }
        }
        settings::test_preferences();
        assert!(b5.len() > 4 * 360 * 240);
        DestroyWindow(a);
        DestroyWindow(b);
        for _ in 0..15 {
            SendMessageW(control, WM_HOTKEY, 1, 0x340001);
            let h = GLASS.get();
            assert_ne!(IsWindowVisible(h), 0);
            SendMessageW(h, WM_TIMER, 1, 0);
            assert!(GLASS.get().is_null());
        }
        DestroyWindow(control);
    }
}
#[test]
#[ignore]
fn clipboard() {
    unsafe {
        use windows_sys::Win32::System::StationsAndDesktops::*;
        let mut name = [0u16; 128];
        let mut len = 0;
        assert_ne!(
            GetUserObjectInformationW(
                GetProcessWindowStation(),
                UOI_NAME,
                name.as_mut_ptr().cast(),
                256,
                &mut len
            ),
            0
        );
        let expected = std::env::var("TEST_CAPTURE").unwrap();
        assert!(expected.starts_with("TestCapture"));
        assert_eq!(
            String::from_utf16_lossy(&name[..len as usize / 2 - 1]),
            expected
        );
        let hw = window();
        let px = [18, 80, 209, 255].repeat(1920 * 1080);
        let now = Instant::now();
        for _ in 0..5 {
            assert!(image::publish(
                hw,
                image::formats(&px, 1920, 1080, 96).unwrap()
            ));
        }
        println!("Copie {:?}", now.elapsed() / 5);
        for id in [RegisterClipboardFormatW(w!("PNG")), 17, 8, 2] {
            assert_ne!(IsClipboardFormatAvailable(id), 0);
        }
        for (w, h) in [(1920usize, 1080usize), (3840, 2160)] {
            let mut input = vec![0u8; 4 * w * h];
            let mut seed = 1234567u32;
            for (i, p) in input.chunks_exact_mut(4).enumerate() {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let value = if i % w < w / 3 {
                    seed
                } else {
                    ((i / w / 20 + i % w / 80) * 123456) as u32
                };
                p.copy_from_slice(&value.to_le_bytes());
            }
            let mut times = Vec::new();
            for run in 0..12 {
                let t = Instant::now();
                assert!(image::publish(
                    hw,
                    image::formats(&input, w, h, 96).unwrap()
                ));
                if run > 0 {
                    times.push(t.elapsed().as_micros());
                }
            }
            times.sort_unstable();
            println!("BENCH {w} median={}us max={}us", times[5], times[10]);
        }
        DestroyWindow(hw);
    }
}

#[test]
fn native_edges() {
    let mut p = EMPTY.repeat(12 * 8);
    let rect = RECT {
        left: -10,
        top: 15,
        right: 2,
        bottom: 23,
    };
    let beyond = RECT {
        left: -11,
        top: 14,
        right: 4,
        bottom: 24,
    };
    assert!(bounds(&p, 12, 8, rect, beyond).is_none());
    for y in 1..7 {
        for x in 1..11 {
            let n = 4 * (y * 12 + x);
            p[n..n + 4].copy_from_slice(&[0, 0, 0, 0]);
        }
    }
    assert_eq!(bounds(&p, 12, 8, rect, beyond), Some((1, 1, 10, 6)));
    p.fill(0);
    assert_eq!(bounds(&p, 12, 8, rect, beyond), Some((0, 0, 12, 8)));
    p[..4].copy_from_slice(&EMPTY);
    let [_, b, f] = image::formats(&p, 12, 8, 96).unwrap();
    let i = 4 * (36 * 84 + 36);
    assert_eq!(b[124 + i + 3], 0);
    assert_eq!(b[124 + i + 7], 255);
    assert_eq!(&f[40 + i..44 + i], &[255; 4]);
}

fn preview_png(name: &str, png: &[u8]) {
    if std::env::var_os("MEDUSA_PREVIEW").is_some() {
        let hex = png.iter().map(|b| format!("{b:02x}")).collect::<String>();
        println!("PREVIEW {name} {hex}");
    }
}
#[test]
fn padded_capture() {
    for (w, h) in [(3, 2), (777, 431)] {
        let mut packed = vec![];
        let mut padded = vec![];
        for j in 0..h {
            for i in 0..w {
                let pixel = if i == 0 && j == 0 {
                    EMPTY
                } else {
                    [i as u8, j as u8, (i + j) as u8, 0]
                };
                packed.extend(pixel);
                padded.extend(pixel);
            }
            padded.extend([42; 28]);
        }
        let a = image::formats(&packed, w, h, 144).unwrap();
        let b = image::strided(&padded, w, h, 144, w * 4 + 28).unwrap();
        for i in 0..3 {
            assert_eq!(&a[i][..], &b[i][..]);
        }
        let mut reader = png::Decoder::new(std::io::Cursor::new(&a[0][..]))
            .read_info()
            .unwrap();
        let mut decoded = vec![0; reader.output_buffer_size().unwrap()];
        reader.next_frame(&mut decoded).unwrap();
        for (rgba, bgra) in decoded.chunks_exact(4).zip(a[1][124..].chunks_exact(4)) {
            assert_eq!(rgba, [bgra[2], bgra[1], bgra[0], bgra[3]]);
        }
    }
}
