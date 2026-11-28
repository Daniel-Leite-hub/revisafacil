use std::thread;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardSequenceNumber,
    IsClipboardFormatAvailable, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Memory::{
    GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE,
};
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP,
    VIRTUAL_KEY, VK_CONTROL, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_RCONTROL, VK_RMENU,
    VK_RSHIFT, VK_RWIN,
};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, SetForegroundWindow};

/// Limite seguro de leitura da área de transferência (512 KiB em UTF-16).
const MAX_CLIPBOARD_U16: usize = 256 * 1024;

fn open_clipboard_retry() -> bool {
    for _ in 0..8 {
        unsafe {
            if OpenClipboard(HWND::default()).is_ok() {
                return true;
            }
        }
        thread::sleep(Duration::from_millis(12));
    }
    false
}

pub fn get_clipboard_text() -> Option<String> {
    unsafe {
        if IsClipboardFormatAvailable(CF_UNICODETEXT.0 as u32).is_err() {
            return None;
        }
        if !open_clipboard_retry() {
            return None;
        }
        let result = (|| {
            let handle = GetClipboardData(CF_UNICODETEXT.0 as u32).ok()?;
            let hglobal = HGLOBAL(handle.0);
            let byte_size = GlobalSize(hglobal);
            if byte_size < 2 {
                return None;
            }
            let max_u16 = (byte_size / std::mem::size_of::<u16>()).min(MAX_CLIPBOARD_U16);
            let ptr = GlobalLock(hglobal) as *const u16;
            if ptr.is_null() {
                return None;
            }
            // Leitura estritamente limitada ao tamanho real do HGLOBAL (evita over-read se faltar NUL)
            let raw_slice = std::slice::from_raw_parts(ptr, max_u16);
            let len = raw_slice.iter().position(|&c| c == 0).unwrap_or(max_u16);
            let text = String::from_utf16_lossy(&raw_slice[..len]);
            let _ = GlobalUnlock(hglobal);
            Some(text)
        })();
        let _ = CloseClipboard();
        result
    }
}

pub fn set_clipboard_text(text: &str) -> bool {
    let utf16: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes = utf16.len() * std::mem::size_of::<u16>();

    unsafe {
        if !open_clipboard_retry() {
            return false;
        }
        let ok = (|| {
            if EmptyClipboard().is_err() {
                return false;
            }
            let hglobal = match GlobalAlloc(GMEM_MOVEABLE, bytes) {
                Ok(h) => h,
                Err(_) => return false,
            };
            let dst = GlobalLock(hglobal) as *mut u16;
            if dst.is_null() {
                let _ = GlobalFree(hglobal);
                return false;
            }
            std::ptr::copy_nonoverlapping(utf16.as_ptr(), dst, utf16.len());
            let _ = GlobalUnlock(hglobal);

            if SetClipboardData(CF_UNICODETEXT.0 as u32, HANDLE(hglobal.0)).is_ok() {
                true
            } else {
                // Se SetClipboardData falhar, a posse do HGLOBAL permanece conosco -> liberar!
                let _ = GlobalFree(hglobal);
                false
            }
        })();
        let _ = CloseClipboard();
        ok
    }
}

fn make_key_input(vk: VIRTUAL_KEY, key_up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if key_up {
                    KEYEVENTF_KEYUP
                } else {
                    Default::default()
                },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

/// Garante que teclas modificadoras (Alt/Shift/Ctrl/Win) estejam soltas antes de enviar Ctrl+C / Ctrl+V.
fn release_stuck_modifiers() {
    let mods = [
        VK_LMENU,
        VK_RMENU,
        VK_LSHIFT,
        VK_RSHIFT,
        VK_LCONTROL,
        VK_RCONTROL,
        VK_LWIN,
        VK_RWIN,
    ];
    let mut inputs = Vec::with_capacity(mods.len());
    for vk in mods {
        let state = unsafe { GetAsyncKeyState(vk.0 as i32) };
        if (state as u16 & 0x8000) != 0 {
            inputs.push(make_key_input(vk, true));
        }
    }
    if !inputs.is_empty() {
        unsafe {
            SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
        }
        thread::sleep(Duration::from_millis(15));
    }
}

fn send_ctrl_key(vk_letter: u16) {
    release_stuck_modifiers();
    let inputs = [
        make_key_input(VK_CONTROL, false),
        make_key_input(VIRTUAL_KEY(vk_letter), false),
        make_key_input(VIRTUAL_KEY(vk_letter), true),
        make_key_input(VK_CONTROL, true),
    ];
    unsafe {
        SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

fn focus_window_and_wait(hwnd: HWND) {
    if hwnd.0.is_null() {
        return;
    }
    unsafe {
        let _ = SetForegroundWindow(hwnd);
    }
    let deadline = Instant::now() + Duration::from_millis(120);
    while Instant::now() < deadline {
        if unsafe { GetForegroundWindow() } == hwnd {
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
    thread::sleep(Duration::from_millis(25));
}

/// Captura o texto selecionado na janela alvo via Ctrl+C, preservando a área de transferência anterior.
pub fn capture_selection_from(target_hwnd: HWND) -> Option<String> {
    let saved_clipboard = get_clipboard_text();

    focus_window_and_wait(target_hwnd);

    let seq_before = unsafe { GetClipboardSequenceNumber() };
    send_ctrl_key(b'C' as u16);

    let deadline = Instant::now() + Duration::from_millis(380);
    let mut changed = false;
    while Instant::now() < deadline {
        if unsafe { GetClipboardSequenceNumber() } != seq_before {
            changed = true;
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }

    let captured = if changed {
        thread::sleep(Duration::from_millis(15));
        get_clipboard_text()
    } else {
        None
    };

    if let Some(prev) = saved_clipboard {
        let _ = set_clipboard_text(&prev);
    }

    captured.filter(|s| !s.trim().is_empty())
}

/// Cola o texto revisado na janela alvo via Ctrl+V e restaura a área de transferência anterior após um breve atraso.
pub fn paste_into_window(target_hwnd: HWND, revised_text: &str) {
    let saved_clipboard = get_clipboard_text();
    if !set_clipboard_text(revised_text) {
        return;
    }

    focus_window_and_wait(target_hwnd);
    send_ctrl_key(b'V' as u16);

    if let Some(prev) = saved_clipboard {
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(320));
            let _ = set_clipboard_text(&prev);
        });
    }
}
