// Date : 01/01/2027
// Sélection de fenêtre sur bureau figé, sans activation.
#![windows_subsystem = "windows"]
#![allow(unsafe_op_in_unsafe_fn)]
use std::{
    cell::RefCell,
    ptr::{null, null_mut},
};
use windows_sys::{
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        Storage::Xps::PrintWindow,
        System::{DataExchange::*, LibraryLoader::*, Memory::*, Threading::*},
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
    core::w,
};
mod image;
mod installer;
mod settings;
struct Surface {
    dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    bits: *const u8,
    w: i32,
    h: i32,
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
        }
    }
}
impl Surface {
    unsafe fn new(w: i32, h: i32) -> Option<Self> {
        if w <= 0 || h <= 0 || w as i64 * h as i64 > 48_000_000 {
            return None;
        }
        let dc = CreateCompatibleDC(null_mut());
        if dc.is_null() {
            return None;
        }
        let mut info = BITMAPINFO::default();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: 40,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        };
        let mut ptr = null_mut();
        let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut ptr, null_mut(), 0);
        if bmp.is_null() {
            DeleteDC(dc);
            return None;
        }
        let old = SelectObject(dc, bmp);
        if old.is_null() {
            DeleteObject(bmp);
            DeleteDC(dc);
            return None;
        }
        Some(Self {
            dc,
            bmp,
            old,
            bits: ptr.cast(),
            w,
            h,
        })
    }
    unsafe fn slice(&self) -> &[u8] {
        GdiFlush();
        std::slice::from_raw_parts(self.bits, 4 * (self.w * self.h) as usize)
    }
}
#[derive(Clone, Copy)]
struct Target {
    hw: HWND,
    r: RECT,
    pid: u32,
    valid: bool,
}
unsafe fn frame(hw: HWND) -> Option<RECT> {
    let mut r = RECT::default();
    if (DwmGetWindowAttribute(
        hw,
        DWMWA_EXTENDED_FRAME_BOUNDS as u32,
        (&mut r as *mut RECT).cast(),
        16,
    ) != 0
        || r.right <= r.left
        || r.bottom <= r.top)
        && GetWindowRect(hw, &mut r) == 0
    {
        return None;
    }
    (r.right > r.left && r.bottom > r.top).then_some(r)
}
unsafe fn permitted(hw: HWND) -> bool {
    let mut affinity = 0;
    IsWindowVisible(hw) != 0
        && IsIconic(hw) == 0
        && IsHungAppWindow(hw) == 0
        && (GetWindowDisplayAffinity(hw, &mut affinity) == 0 || affinity == 0)
}
unsafe extern "system" fn collect(hw: HWND, l: LPARAM) -> i32 {
    if IsWindowVisible(hw) == 0 || IsIconic(hw) != 0 {
        return 1;
    }
    let mut hidden = 0u32;
    DwmGetWindowAttribute(
        hw,
        DWMWA_CLOAKED as u32,
        (&mut hidden as *mut u32).cast(),
        4,
    );

    if hidden != 0 {
        return 1;
    }
    // WS_EX_TRANSPARENT ne décrit que l'ordre de peinture. N'écarter que les calques réellement invisibles.
    let mut alpha = 255u8;
    let mut flags = 0;
    if GetWindowLongW(hw, GWL_EXSTYLE) as u32 & WS_EX_LAYERED != 0
        && GetLayeredWindowAttributes(hw, null_mut(), &mut alpha, &mut flags) != 0
        && flags & LWA_ALPHA != 0
        && alpha == 0
    {
        return 1;
    }
    if let Some(r) = frame(hw) {
        let mut name = [0u16; 128];
        let n = GetClassNameW(hw, name.as_mut_ptr(), 128);
        let class = String::from_utf16_lossy(&name[..n as usize]);
        let mut pid = 0;
        GetWindowThreadProcessId(hw, &mut pid);
        let valid = !matches!(
            class.as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "tooltips_class32"
        ) && permitted(hw);
        (*(l as *mut Vec<Target>)).push(Target { hw, r, pid, valid });
    }
    1
}
struct Region(HRGN);
impl Drop for Region {
    fn drop(&mut self) {
        unsafe {
            DeleteObject(self.0);
        }
    }
}
impl Region {
    unsafe fn rect(l: i32, t: i32, r: i32, b: i32) -> Option<Self> {
        let g = CreateRectRgn(l, t, r, b);
        if g.is_null() { None } else { Some(Self(g)) }
    }
}
// Le premier plan occupe sa zone avant de déterminer les parties visibles des fenêtres suivantes.
unsafe fn regions(list: &[Target], x: i32, y: i32, w: i32, h: i32) -> Option<Vec<Region>> {
    let libre = Region::rect(0, 0, w, h)?;
    let forme = Region::rect(0, 0, 0, 0)?;
    let mut result = Vec::with_capacity(list.len());
    for t in list {
        let b = t.r;
        let g = Region::rect(b.left - x, b.top - y, b.right - x, b.bottom - y)?;
        let mut win = RECT::default();
        if GetWindowRgn(t.hw, forme.0) != 0 && GetWindowRect(t.hw, &mut win) != 0 {
            OffsetRgn(forme.0, win.left - x, win.top - y);
            if CombineRgn(g.0, g.0, forme.0, RGN_AND) == 0 {
                return None;
            }
        }
        if CombineRgn(g.0, g.0, libre.0, RGN_AND) == 0
            || CombineRgn(libre.0, libre.0, g.0, RGN_DIFF) == 0
        {
            return None;
        }
        result.push(g);
    }
    Some(result)
}
struct Scene {
    visible: Vec<Region>,
    color: Surface,
    screen: Surface,
    x: i32,
    y: i32,
    list: Vec<Target>,
    active: Option<usize>,
    pressed: bool,
}
thread_local! {static SCENE:RefCell<Option<Scene>>=const{RefCell::new(None)};}
impl Scene {
    fn hit(&self, x: i32, y: i32) -> Option<usize> {
        self.list
            .iter()
            .enumerate()
            .find(|(i, t)| {
                x >= t.r.left
                    && x < t.r.right
                    && y >= t.r.top
                    && y < t.r.bottom
                    && unsafe { PtInRegion(self.visible[*i].0, x - self.x, y - self.y) != 0 }
            })
            .map(|(i, _)| i)
            .filter(|i| self.list[*i].valid)
    }
    unsafe fn draw(&self, dc: HDC) {
        BitBlt(
            dc,
            0,
            0,
            self.screen.w,
            self.screen.h,
            self.screen.dc,
            0,
            0,
            SRCCOPY,
        );
        if let Some(i) = self.active {
            let r = self.list[i].r;
            let save = SaveDC(dc);
            if save == 0 {
                return;
            }
            if ExtSelectClipRgn(dc, self.visible[i].0, RGN_AND) == 0 {
                RestoreDC(dc, save);
                return;
            }
            AlphaBlend(
                dc,
                r.left - self.x,
                r.top - self.y,
                r.right - r.left,
                r.bottom - r.top,
                self.color.dc,
                0,
                0,
                1,
                1,
                BLENDFUNCTION {
                    BlendOp: 0,
                    BlendFlags: 0,
                    SourceConstantAlpha: 72,
                    AlphaFormat: 0,
                },
            );
            RestoreDC(dc, save);
        }
    }
}
thread_local! {
 static CONTROL: std::cell::Cell<HWND> = const {std::cell::Cell::new(null_mut())};
 static GLASS: std::cell::Cell<HWND> = const {std::cell::Cell::new(null_mut())};
}
unsafe fn start() {
    // La visibilité Windows peut être périmée après un changement de bureau ou de premier plan.
    stop();
    let (x, y, w, h) = (
        GetSystemMetrics(SM_XVIRTUALSCREEN),
        GetSystemMetrics(SM_YVIRTUALSCREEN),
        GetSystemMetrics(SM_CXVIRTUALSCREEN),
        GetSystemMetrics(SM_CYVIRTUALSCREEN),
    );
    let Some(screen) = Surface::new(w, h) else {
        return;
    };
    let mut list = Vec::<Target>::new();
    EnumWindows(Some(collect), (&mut list as *mut Vec<Target>) as isize);
    let desktop = GetDC(null_mut());
    if desktop.is_null() {
        return;
    }
    let mut ok = BitBlt(screen.dc, 0, 0, w, h, desktop, x, y, SRCCOPY | CAPTUREBLT);
    if ok == 0 {
        ok = BitBlt(screen.dc, 0, 0, w, h, desktop, x, y, SRCCOPY);
    }
    ReleaseDC(null_mut(), desktop);
    if ok == 0 {
        #[cfg(not(test))]
        return;
    }

    let Some(visible) = regions(&list, x, y, w, h) else {
        return;
    };
    let Some(color) = Surface::new(1, 1) else {
        return;
    };
    SetPixel(color.dc, 0, 0, 0xffd085);
    let mut scene = Scene {
        visible,
        color,
        screen,
        x,
        y,
        list,
        active: None,
        pressed: false,
    };
    let mut p = POINT::default();
    GetCursorPos(&mut p);
    scene.active = scene.hit(p.x, p.y);
    let hw = window();
    if hw.is_null() {
        return;
    }
    GLASS.set(hw);
    if RegisterHotKey(hw, 2, MOD_NOREPEAT, VK_ESCAPE as u32) == 0 {
        // Échap déjà réservé par un autre outil. Un contrôle limité à la sélection suffit.
        SetTimer(hw, 3, 32, None);
    }
    SCENE.with(|c| c.replace(Some(scene)));
    if SetWindowPos(
        hw,
        HWND_TOPMOST,
        x,
        y,
        w,
        h,
        SWP_NOACTIVATE | SWP_SHOWWINDOW,
    ) == 0
    {
        stop();
        return;
    }
    SetCursor(LoadCursorW(null_mut(), IDC_ARROW));
    InvalidateRect(hw, null(), 0);
    UpdateWindow(hw);
    SetTimer(hw, 1, 60000, None);
}
unsafe fn stop() {
    let hw = GLASS.replace(null_mut());
    if hw.is_null() {
        return;
    }
    KillTimer(hw, 1);
    KillTimer(hw, 3);
    UnregisterHotKey(hw, 2);
    SCENE.with(|c| c.replace(None));
    DestroyWindow(hw);
    SetCursor(LoadCursorW(null_mut(), IDC_ARROW));
}
// Ajuster uniquement les lignes réellement non écrites par PrintWindow.
// Un noir légitime, y compris une bordure d'un pixel, reste intact.
const EMPTY: [u8; 4] = [0x5d, 0xc3, 0x71, 0xad];
fn bounds(raw: &[u8], w: i32, h: i32, r: RECT, b: RECT) -> Option<(i32, i32, i32, i32)> {
    let (mut l, mut t, mut end, mut bot) = (
        (b.left - r.left).max(0),
        (b.top - r.top).max(0),
        (b.right - r.left).min(w),
        (b.bottom - r.top).min(h),
    );
    if l >= end || t >= bot {
        return None;
    }
    let blank = |x: i32, y: i32| {
        let i = ((y * w + x) * 4) as usize;
        raw[i..i + 4] == EMPTY
    };
    while t < bot && (l..end).all(|x| blank(x, t)) {
        t += 1;
    }
    while t < bot && (l..end).all(|x| blank(x, bot - 1)) {
        bot -= 1;
    }
    if t == bot {
        return None;
    }
    while l < end && (t..bot).all(|y| blank(l, y)) {
        l += 1;
    }
    while l < end && (t..bot).all(|y| blank(end - 1, y)) {
        end -= 1;
    }
    (l < end).then_some((l, t, end - l, bot - t))
}
unsafe fn capture(t: Target) -> Option<[image::Block; 3]> {
    let mut pid = 0;
    GetWindowThreadProcessId(t.hw, &mut pid);
    if pid != t.pid || !permitted(t.hw) {
        return None;
    }
    let mut r = RECT::default();
    if GetWindowRect(t.hw, &mut r) == 0 {
        return None;
    }
    let b = frame(t.hw)?;

    let raw = Surface::new(r.right - r.left, r.bottom - r.top)?;
    GdiFlush();
    std::slice::from_raw_parts_mut(raw.bits as *mut u32, (raw.w * raw.h) as usize)
        .fill(u32::from_le_bytes(EMPTY));
    if PrintWindow(t.hw, raw.dc, 2) == 0 {
        return None;
    }
    let pixels = raw.slice();
    let (x, y, w, h) = bounds(pixels, raw.w, raw.h, r, b)?;
    let offset = ((y * raw.w + x) * 4) as usize;
    image::strided(
        &pixels[offset..],
        w as usize,
        h as usize,
        GetDpiForWindow(t.hw),
        raw.w as usize * 4,
    )
}
unsafe extern "system" fn proc(hw: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        settings::TRAY => settings::menu(hw, lp as u32),
        WM_HOTKEY if wp == 1 && hw == CONTROL.get() => {
            // Le raccourci a été validé par Windows. Alt peut déjà être relâché au traitement.
            if GetKeyState(VK_RMENU as i32) >= 0 {
                start();
            }
        }
        WM_TIMER if wp == 3 => {
            if hw == GLASS.get() && GetAsyncKeyState(VK_ESCAPE as i32) < 0 {
                stop();
            }
        }
        WM_TIMER if wp == 1 && hw == GLASS.get() => stop(),
        WM_HOTKEY if wp == 2 && hw == GLASS.get() => stop(),
        WM_CANCELMODE | WM_RBUTTONUP if hw == GLASS.get() => stop(),
        WM_DISPLAYCHANGE | WM_POWERBROADCAST | WM_ENDSESSION => {
            stop();
            return 1;
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(hw, &mut ps);
            SCENE.with_borrow(|s| {
                if let Some(scene) = s {
                    scene.draw(dc)
                }
            });
            EndPaint(hw, &ps);
        }
        WM_ERASEBKGND => return 1,
        WM_SETCURSOR => {
            SetCursor(LoadCursorW(null_mut(), IDC_ARROW));
            return 1;
        }
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as isize,
        WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP => {
            let mut chosen = None;
            if hw != GLASS.get() {
                return 0;
            }
            let changed = SCENE.with_borrow_mut(|s| {
                let Some(scene) = s else {
                    return false;
                };
                let (x, y) = (lp as i16 as i32, (lp >> 16) as i16 as i32);
                if msg == WM_MOUSEMOVE
                    && scene
                        .active
                        .is_some_and(|k| PtInRegion(scene.visible[k].0, x, y) != 0)
                {
                    return false;
                }
                let i = scene.hit(
                    scene.x + lp as i16 as i32,
                    scene.y + (lp >> 16) as i16 as i32,
                );
                let changed = i != scene.active;
                if changed {
                    for k in [scene.active, i].into_iter().flatten() {
                        InvalidateRgn(hw, scene.visible[k].0, 0);
                    }
                }
                scene.active = i;
                if msg == WM_LBUTTONDOWN {
                    scene.pressed = true;
                }
                if msg == WM_LBUTTONUP && scene.pressed {
                    chosen = i.map(|k| scene.list[k]);
                }
                changed
            });
            if msg == WM_LBUTTONUP {
                stop();
                if let Some(t) = chosen
                    && let Some(data) = capture(t)
                {
                    image::publish(CONTROL.get(), data);
                }
            } else if changed {
                UpdateWindow(hw);
            }
        }
        WM_CLOSE => {
            if hw == CONTROL.get() && settings::is_open() {
                return 0;
            }
            stop();
            if hw == CONTROL.get() {
                DestroyWindow(hw);
            }
        }
        WM_DESTROY if hw == CONTROL.get() => {
            settings::tray(hw, false);
            PostQuitMessage(0);
        }
        _ => return DefWindowProcW(hw, msg, wp, lp),
    }
    0
}
unsafe fn window() -> HWND {
    let inst = GetModuleHandleW(null());
    let class = w!("SDC.Capture.Rust.1");
    let wc = WNDCLASSW {
        lpfnWndProc: Some(proc),
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        hIcon: LoadIconW(inst, 1usize as _),
        hInstance: inst,
        lpszClassName: class,
        ..Default::default()
    };
    RegisterClassW(&wc);
    CreateWindowExW(
        WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        class,
        w!("Medusa"),
        WS_POPUP,
        0,
        0,
        0,
        0,
        null_mut(),
        null_mut(),
        inst,
        null(),
    )
}
fn main() {
    if installer::dispatch() {
        return;
    }
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let mutex = CreateMutexW(null(), 0, w!("Local\\SDC.Capture.Rust.1"));
        if mutex.is_null() || GetLastError() == ERROR_ALREADY_EXISTS {
            return;
        }
        let hw = window();
        if hw.is_null()
            || RegisterHotKey(
                hw,
                1,
                MOD_ALT | MOD_NOREPEAT,
                MapVirtualKeyW(5, MAPVK_VSC_TO_VK),
            ) == 0
        {
            return;
        }
        CONTROL.set(hw);
        settings::tray(hw, true);
        let taskbar = RegisterWindowMessageW(w!("TaskbarCreated"));
        let mut m = MSG::default();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            if m.message == taskbar && m.hwnd == hw {
                settings::tray(hw, true);
            }
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        CloseHandle(mutex);
    }
}
#[cfg(test)]
#[path = "Tests/checks.rs"]
mod checks;
