// Date : 01/01/2027
// Menu de notification et réglages natifs.
use super::*;
use std::cell::Cell;
use windows_sys::Win32::UI::Shell::*;
pub const TRAY: u32 = WM_APP + 10;
const TEXT: [[&str; 12]; 2] = [
    [
        "Réglages",
        "Langue",
        "Apparence",
        "Suivre le système",
        "Clair",
        "Sombre",
        "Alt gauche + 4 ouvre la sélection.\nCliquez pour copier ou appuyez sur Échap pour annuler.",
        "Enregistrer",
        "Annuler",
        "À propos de Medusa",
        "Quitter",
        "Dans le mythe grec, le regard de Méduse pétrifie. Medusa fige le bureau le temps de choisir une fenêtre.",
    ],
    [
        "Settings",
        "Language",
        "Appearance",
        "Use system setting",
        "Light",
        "Dark",
        "Left Alt + 4 opens window selection.\nClick to copy or press Esc to cancel.",
        "Save",
        "Cancel",
        "About Medusa",
        "Quit",
        "In Greek myth, Medusa’s gaze turns people to stone. Medusa freezes the desktop while you choose a window.",
    ],
];
thread_local! {static PREF:Cell<[u8;2]>=Cell::new(load());static DIALOG:Cell<HWND>=const{Cell::new(null_mut())};}
fn path() -> std::path::PathBuf {
    #[cfg(test)]
    if let Some(dir) = std::env::var_os("MEDUSA_TEST_PREFS") {
        return std::path::PathBuf::from(dir).join("prefs.dat");
    }
    std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
        .join("Medusa")
        .join("settings.dat")
}
fn load() -> [u8; 2] {
    decode(&std::fs::read(path()).unwrap_or_default())
}
fn decode(bytes: &[u8]) -> [u8; 2] {
    match bytes {
        [a, b] if *a < 2 && *b < 3 => [*a, *b],
        _ => [0, 0],
    }
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn tr(i: usize) -> &'static str {
    TEXT[PREF.get()[0] as usize][i]
}
pub fn is_open() -> bool {
    !DIALOG.get().is_null()
}
thread_local! {static DARK:Cell<bool>=const{Cell::new(false)};}
unsafe fn theme(h: HWND) {
    use windows_sys::Win32::System::Registry::*;
    let mut light = 1u32;
    let mut len = 4;
    let mode = SendDlgItemMessageW(h, 121, CB_GETCURSEL, 0, 0);
    if mode == 0 {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            null_mut(),
            (&mut light as *mut u32).cast(),
            &mut len,
        );
    }
    let dark = (mode == 2 || mode == 0 && light == 0) as u32;
    let changed = DARK.replace(dark != 0) != (dark != 0);
    if changed {
        for id in [120, 121, 1, 2] {
            let child = GetDlgItem(h, id);
            windows_sys::Win32::UI::Controls::SetWindowTheme(
                child,
                if dark != 0 {
                    if id > 2 {
                        w!("DarkMode_CFD")
                    } else {
                        w!("DarkMode_Explorer")
                    }
                } else {
                    null()
                },
                null(),
            );
            InvalidateRect(child, null(), 1);
        }
    }
    DwmSetWindowAttribute(h, 20, (&dark as *const u32).cast(), 4);
    InvalidateRect(h, null(), 1);
}
unsafe fn labels(h: HWND, lang: usize) {
    let words = TEXT[lang];
    SetWindowTextW(
        h,
        wide(&format!(
            "{} - Medusa {}",
            words[0],
            env!("CARGO_PKG_VERSION")
        ))
        .as_ptr(),
    );
    for (id, i) in [(110, 1), (111, 2), (112, 6), (1, 7), (2, 8)] {
        SetDlgItemTextW(h, id, wide(words[i]).as_ptr());
    }
    let selected = SendDlgItemMessageW(h, 121, CB_GETCURSEL, 0, 0);
    SendDlgItemMessageW(h, 121, CB_RESETCONTENT, 0, 0);
    for v in &words[3..6] {
        SendDlgItemMessageW(h, 121, CB_ADDSTRING, 0, wide(v).as_ptr() as isize);
    }
    SendDlgItemMessageW(h, 121, CB_SETCURSEL, selected.max(0) as usize, 0);
}
unsafe extern "system" fn dialog(h: HWND, m: u32, wp: usize, _lp: isize) -> isize {
    match m {
        WM_INITDIALOG => {
            DIALOG.set(h);
            DARK.set(false);
            SendMessageW(
                h,
                WM_SETICON,
                0,
                LoadImageW(
                    GetModuleHandleW(null()),
                    1usize as _,
                    IMAGE_ICON,
                    GetSystemMetrics(SM_CXSMICON),
                    GetSystemMetrics(SM_CYSMICON),
                    LR_SHARED,
                ) as isize,
            );
            for v in ["Français", "English"] {
                SendDlgItemMessageW(h, 120, CB_ADDSTRING, 0, wide(v).as_ptr() as isize);
            }
            labels(h, PREF.get()[0] as usize);
            for id in [120, 121] {
                SendDlgItemMessageW(
                    h,
                    id,
                    CB_SETCURSEL,
                    PREF.get()[(id - 120) as usize] as usize,
                    0,
                );
            }
            theme(h);
            return 1;
        }
        WM_SETTINGCHANGE | WM_THEMECHANGED => theme(h),
        WM_COMMAND if (wp >> 16) == CBN_SELCHANGE as usize => {
            if wp & 65535 == 120 {
                let lang = SendDlgItemMessageW(h, 120, CB_GETCURSEL, 0, 0);
                if (0..=1).contains(&lang) {
                    labels(h, lang as usize);
                }
            }
            theme(h);
            return 1;
        }
        WM_CTLCOLOREDIT | WM_CTLCOLORDLG | WM_CTLCOLORSTATIC | WM_CTLCOLORLISTBOX
        | WM_CTLCOLORBTN => {
            let dark = DARK.get();
            let color = if dark { 0x202020 } else { 0xf9f9f9 };
            SetTextColor(wp as HDC, if dark { 0xf6f6f6 } else { 0x202020 });
            SetBkColor(wp as HDC, color);
            SetDCBrushColor(wp as HDC, color);
            return GetStockObject(DC_BRUSH) as isize;
        }
        WM_COMMAND if (wp & 65535) == 1 || (wp & 65535) == 2 => {
            if wp & 65535 == 1 {
                let value = [120, 121].map(|i| SendDlgItemMessageW(h, i, CB_GETCURSEL, 0, 0) as u8);
                let file = path();
                if std::fs::create_dir_all(file.parent().unwrap())
                    .and_then(|_| std::fs::write(file, value))
                    .is_err()
                {
                    MessageBoxW(
                        h,
                        if value[0] == 0 {
                            w!("Impossible d’enregistrer les réglages.")
                        } else {
                            w!("Cannot save settings.")
                        },
                        w!("Medusa"),
                        MB_ICONERROR,
                    );
                    return 1;
                }
                PREF.set(value);
            }
            EndDialog(h, 1);
            return 1;
        }
        WM_CLOSE => {
            EndDialog(h, 2);
            return 1;
        }
        WM_DESTROY => DIALOG.set(null_mut()),
        _ => {}
    }
    0
}
pub unsafe fn tray(h: HWND, add: bool) {
    let mut icon = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: h,
        uID: 1,
        uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE,
        uCallbackMessage: TRAY,
        ..Default::default()
    };
    if add {
        let size = GetSystemMetrics(SM_CXSMICON);
        icon.hIcon = LoadImageW(
            GetModuleHandleW(null()),
            1usize as _,
            IMAGE_ICON,
            size,
            size,
            LR_SHARED,
        );
        let tip = wide("Medusa - Alt + 4");
        icon.szTip[..tip.len()].copy_from_slice(&tip);
    }
    Shell_NotifyIconW(if add { NIM_ADD } else { NIM_DELETE }, &icon);
}
pub unsafe fn menu(hw: HWND, msg: u32) {
    if !matches!(msg, WM_LBUTTONUP | WM_RBUTTONUP) {
        return;
    }
    if !DIALOG.get().is_null() {
        SetForegroundWindow(DIALOG.get());
        return;
    }
    let mut id = 1;
    if msg == WM_RBUTTONUP {
        let popup = CreatePopupMenu();
        let mut p = POINT::default();
        GetCursorPos(&mut p);
        for (cmd, i) in [(1, 0), (2, 9), (3, 10)] {
            AppendMenuW(popup, MF_STRING, cmd, wide(tr(i)).as_ptr());
        }
        SetForegroundWindow(hw);
        id = TrackPopupMenu(
            popup,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            p.x,
            p.y,
            0,
            hw,
            null(),
        );
        DestroyMenu(popup);
        PostMessageW(hw, WM_NULL, 0, 0);
    }
    match id {
        1 => {
            DialogBoxParamW(
                GetModuleHandleW(null()),
                101usize as _,
                null_mut(),
                Some(dialog),
                0,
            );
        }
        2 => {
            let s = format!(
                "Medusa {}\n\n{}\n\nRust - Win32\nNicolas Richard",
                env!("CARGO_PKG_VERSION"),
                tr(11)
            );
            MessageBoxW(null_mut(), wide(&s).as_ptr(), wide(tr(9)).as_ptr(), MB_OK);
        }
        3 => {
            PostMessageW(hw, WM_CLOSE, 0, 0);
        }
        _ => {}
    }
}

#[cfg(test)]
pub unsafe fn preview(lang: u8, mode: u8) -> HWND {
    PREF.set([lang, mode]);
    let h = CreateDialogParamW(
        GetModuleHandleW(null()),
        101usize as _,
        null_mut(),
        Some(dialog),
        0,
    );
    ShowWindow(h, SW_SHOWNOACTIVATE);
    h
}
#[cfg(test)]
pub unsafe fn test_preferences() {
    assert!(std::env::var_os("MEDUSA_TEST_PREFS").is_some());
    assert_eq!(decode(&[]), [0, 0]);
    assert_eq!(decode(&[2, 5]), [0, 0]);
    let d = preview(0, 0);
    assert_eq!(
        GetNextDlgTabItem(d, GetDlgItem(d, 120), 0),
        GetDlgItem(d, 121)
    );
    for (id, value) in [(121, 2), (120, 1)] {
        SendDlgItemMessageW(d, id, CB_SETCURSEL, value, 0);
        SendMessageW(
            d,
            WM_COMMAND,
            id as usize | ((CBN_SELCHANGE as usize) << 16),
            GetDlgItem(d, id) as isize,
        );
    }
    assert!(DARK.get());
    assert_eq!(SendDlgItemMessageW(d, 121, CB_GETCURSEL, 0, 0), 2);
    let mut title = [0u16; 128];
    let n = GetWindowTextW(d, title.as_mut_ptr(), 128);
    let caption = String::from_utf16_lossy(&title[..n as usize]);
    assert!(caption.starts_with("Settings") && caption.contains(env!("CARGO_PKG_VERSION")));
    SendMessageW(d, WM_COMMAND, 1, 0);
    DestroyWindow(d);
    assert_eq!(load(), [1, 2]);
    let d = preview(1, 2);
    SendDlgItemMessageW(d, 120, CB_SETCURSEL, 0, 0);
    SendMessageW(d, WM_COMMAND, 2, 0);
    DestroyWindow(d);
    assert_eq!(load(), [1, 2]);
    std::fs::remove_file(path()).unwrap();
}
