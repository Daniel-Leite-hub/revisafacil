use crate::clipboard;
use crate::icon;
use revisafacil::config::AppConfig;
use revisafacil::reviser::{self, RevisionResult};
use revisafacil::styles::RevisionStyle;
use std::sync::{Arc, Mutex};
use std::thread;
use windows::core::{PCWSTR, w};
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateFontW, CreateSolidBrush, DeleteObject, GetMonitorInfoW, MonitorFromPoint,
    CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, FF_SWISS, FW_NORMAL,
    FW_SEMIBOLD, HBRUSH, HFONT, MONITORINFO, MONITOR_DEFAULTTONEAREST, OUT_DEFAULT_PRECIS,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForSystem;
use windows::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, GetKeyState, SetFocus, VK_CONTROL};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetAncestor, GetWindowLongPtrW,
    GetWindowTextLengthW, GetWindowTextW, LoadCursorW, PostMessageW, RegisterClassW, SendMessageW,
    SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, SetWindowTextW, ShowWindow,
    BS_DEFPUSHBUTTON, BS_PUSHBUTTON, CS_HREDRAW, CS_VREDRAW, ES_AUTOVSCROLL, ES_MULTILINE,
    GA_ROOT, GWLP_USERDATA, HMENU, IDC_ARROW, SWP_NOMOVE, SWP_NOZORDER, SW_SHOW, WM_CLOSE,
    WM_COMMAND, WM_CREATE, WM_CTLCOLORSTATIC, WM_DESTROY, WM_KEYDOWN, WM_SETFONT, WM_USER,
    WNDCLASSW, WS_CAPTION, WS_CHILD, WS_EX_CLIENTEDGE, WS_EX_TOPMOST, WS_OVERLAPPED, WS_SYSMENU,
    WS_TABSTOP, WS_VISIBLE, WS_VSCROLL,
};

const PREVIEW_CLASS: PCWSTR = w!("RevisaFacilPreviewWnd");
const WM_APP_REV_DONE: u32 = WM_USER + 101;
const EM_SETREADONLY: u32 = 0x00CF;

const ID_BTN_NEUTRO: usize = 2001;
const ID_BTN_CASUAL: usize = 2002;
const ID_BTN_TRABALHO: usize = 2003;
const ID_BTN_FORMAL: usize = 2004;
const ID_EDIT_MAIN: usize = 2011;
const ID_LBL_STATUS: usize = 2012;
const ID_BTN_APPLY: usize = 2020;
const ID_BTN_COPY: usize = 2021;
const ID_BTN_TOGGLE_ORIG: usize = 2022;
const ID_BTN_CANCEL: usize = 2023;

struct PreviewState {
    target_hwnd: HWND,
    original_text: String,
    edited_revised_text: String,
    showing_original: bool,
    current_style: RevisionStyle,
    force_offline: bool,
    config: Arc<Mutex<AppConfig>>,
    request_seq: u64,
    latest_result: Option<RevisionResult>,
    hwnd_edit: HWND,
    hwnd_status: HWND,
    hwnd_apply: HWND,
    hwnd_copy: HWND,
    hwnd_toggle_orig: HWND,
    style_btns: [HWND; 4],
    font_normal: HFONT,
    font_bold: HFONT,
    font_editor: HFONT,
    bg_brush: HBRUSH,
}

static ACTIVE_PREVIEW: Mutex<usize> = Mutex::new(0);
static CLASS_REGISTERED: std::sync::Once = std::sync::Once::new();

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn to_crlf(s: &str) -> String {
    s.replace("\r\n", "\n").replace('\n', "\r\n")
}

fn dpi_scale(val: i32, dpi: u32) -> i32 {
    (val * dpi as i32 + 48) / 96
}

fn set_text(hwnd: HWND, text: &str) {
    let w = to_wide(text);
    unsafe {
        let _ = SetWindowTextW(hwnd, PCWSTR(w.as_ptr()));
    }
}

fn get_edit_text(hwnd: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        let copied = GetWindowTextW(hwnd, &mut buf);
        String::from_utf16_lossy(&buf[..copied as usize])
    }
}

fn set_edit_readonly(hwnd: HWND, ro: bool) {
    unsafe {
        SendMessageW(hwnd, EM_SETREADONLY, WPARAM(if ro { 1 } else { 0 }), LPARAM(0));
    }
}

fn create_font(dpi: u32, pt: i32, bold: bool) -> HFONT {
    let height = -((pt * dpi as i32) / 72);
    let face = to_wide("Segoe UI");
    let mut lf_face = [0u16; 32];
    for (i, ch) in face.iter().take(31).enumerate() {
        lf_face[i] = *ch;
    }
    unsafe {
        CreateFontW(
            height,
            0,
            0,
            0,
            if bold { FW_SEMIBOLD.0 as i32 } else { FW_NORMAL.0 as i32 },
            0,
            0,
            0,
            DEFAULT_CHARSET.0 as u32,
            OUT_DEFAULT_PRECIS.0 as u32,
            CLIP_DEFAULT_PRECIS.0 as u32,
            CLEARTYPE_QUALITY.0 as u32,
            (DEFAULT_PITCH.0 | FF_SWISS.0) as u32,
            PCWSTR(lf_face.as_ptr()),
        )
    }
}

fn apply_font(hwnd: HWND, font: HFONT) {
    unsafe {
        SendMessageW(hwnd, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
    }
}

pub fn show_preview(
    target_hwnd: HWND,
    cursor_pt: POINT,
    original_text: String,
    style: RevisionStyle,
    force_offline: bool,
    config: Arc<Mutex<AppConfig>>,
) {
    if let Ok(mut guard) = ACTIVE_PREVIEW.lock() {
        if *guard != 0 {
            let old_hwnd = HWND(*guard as *mut _);
            unsafe {
                let _ = DestroyWindow(old_hwnd);
            }
            *guard = 0;
        }
    }

    let hinstance: HINSTANCE = unsafe { GetModuleHandleW(None).unwrap_or_default().into() };

    CLASS_REGISTERED.call_once(|| unsafe {
        let bg = CreateSolidBrush(COLORREF(0x00F6F6F6));
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(preview_wnd_proc),
            hInstance: hinstance,
            hIcon: icon::load_window_icon().unwrap_or_default(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: bg,
            lpszClassName: PREVIEW_CLASS,
            ..Default::default()
        };
        let _ = RegisterClassW(&wc);
    });

    let dpi = unsafe { GetDpiForSystem().max(96) };
    let win_w = dpi_scale(470, dpi);
    let win_h = dpi_scale(298, dpi);
    let (x, y) = clamp_to_monitor(cursor_pt, win_w, win_h);

    let state = Box::new(PreviewState {
        target_hwnd,
        original_text,
        edited_revised_text: String::new(),
        showing_original: false,
        current_style: style,
        force_offline,
        config,
        request_seq: 0,
        latest_result: None,
        hwnd_edit: HWND::default(),
        hwnd_status: HWND::default(),
        hwnd_apply: HWND::default(),
        hwnd_copy: HWND::default(),
        hwnd_toggle_orig: HWND::default(),
        style_btns: [HWND::default(); 4],
        font_normal: create_font(dpi, 9, false),
        font_bold: create_font(dpi, 9, true),
        font_editor: create_font(dpi, 10, false),
        bg_brush: unsafe { CreateSolidBrush(COLORREF(0x00F6F6F6)) },
    });
    let state_ptr = Box::into_raw(state);
    let mut payload = CreatePayload {
        ptr: state_ptr,
        taken: false,
    };

    let title = to_wide("RevisaFácil");
    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_TOPMOST,
            PREVIEW_CLASS,
            PCWSTR(title.as_ptr()),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU,
            x,
            y,
            win_w,
            win_h,
            None,
            None,
            hinstance,
            Some((&mut payload as *mut CreatePayload) as *const _),
        )
    };

    if let Ok(hwnd) = hwnd {
        if let Ok(mut guard) = ACTIVE_PREVIEW.lock() {
            *guard = hwnd.0 as usize;
        }
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = SetForegroundWindow(hwnd);
        }
        start_revision_worker(hwnd, unsafe { &mut *state_ptr });
    } else if !payload.taken {
        unsafe {
            drop(Box::from_raw(state_ptr));
        }
    }
}

struct CreatePayload {
    ptr: *mut PreviewState,
    taken: bool,
}

fn clamp_to_monitor(pt: POINT, w: i32, h: i32) -> (i32, i32) {
    unsafe {
        let mon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let work = if GetMonitorInfoW(mon, &mut info).as_bool() {
            info.rcWork
        } else {
            RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1080,
            }
        };
        let mut x = pt.x + 12;
        let mut y = pt.y + 12;
        if x + w > work.right - 8 {
            x = (work.right - w - 8).max(work.left + 8);
        }
        if y + h > work.bottom - 8 {
            y = (work.bottom - h - 8).max(work.top + 8);
        }
        (x.max(work.left + 8), y.max(work.top + 8))
    }
}

fn update_style_button_labels(state: &PreviewState) {
    for (idx, style) in RevisionStyle::ALL.iter().enumerate() {
        let lbl = if *style == state.current_style {
            format!("• {}", style.label())
        } else {
            style.label().to_string()
        };
        set_text(state.style_btns[idx], &lbl);
        apply_font(
            state.style_btns[idx],
            if *style == state.current_style {
                state.font_bold
            } else {
                state.font_normal
            },
        );
    }
}

fn start_revision_worker(hwnd: HWND, state: &mut PreviewState) {
    state.request_seq += 1;
    let seq = state.request_seq;
    state.latest_result = None;
    state.showing_original = false;
    update_style_button_labels(state);

    let cfg = state.config.lock().map(|g| g.clone()).unwrap_or_default();

    let status_msg = if state.force_offline || cfg.offline_only || cfg.effective_api_key().is_none()
    {
        format!("Revisando ({}) offline...", state.current_style.label())
    } else {
        format!("Revisando ({}) com IA...", state.current_style.label())
    };

    set_text(state.hwnd_status, &status_msg);
    set_text(state.hwnd_toggle_orig, "Ver original");
    set_edit_readonly(state.hwnd_edit, true);
    set_text(state.hwnd_edit, "Aguarde...");
    unsafe {
        let _ = EnableWindow(state.hwnd_apply, false);
        let _ = EnableWindow(state.hwnd_copy, false);
        let _ = EnableWindow(state.hwnd_toggle_orig, false);
    }

    let original = state.original_text.clone();
    let style = state.current_style;
    let force_offline = state.force_offline;
    let hwnd_raw = hwnd.0 as usize;

    thread::spawn(move || {
        let res = reviser::revise(&original, style, &cfg, force_offline);
        let boxed = Box::new((seq, res));
        let ptr = Box::into_raw(boxed);
        unsafe {
            let target = HWND(hwnd_raw as *mut _);
            if PostMessageW(target, WM_APP_REV_DONE, WPARAM(0), LPARAM(ptr as isize)).is_err() {
                drop(Box::from_raw(ptr));
            }
        }
    });
}

fn current_revised_text(state: &PreviewState) -> String {
    if state.showing_original {
        state.edited_revised_text.clone()
    } else {
        get_edit_text(state.hwnd_edit)
    }
}

pub fn handle_preview_shortcut(msg_hwnd: HWND, vk: u32) -> bool {
    let active = ACTIVE_PREVIEW.lock().map(|g| *g).unwrap_or(0);
    if active == 0 {
        return false;
    }
    let preview_hwnd = HWND(active as *mut _);
    if msg_hwnd != preview_hwnd && unsafe { GetAncestor(msg_hwnd, GA_ROOT) } != preview_hwnd {
        return false;
    }

    if vk == 0x1B {
        unsafe {
            let _ = PostMessageW(preview_hwnd, WM_COMMAND, WPARAM(ID_BTN_CANCEL), LPARAM(0));
        }
        return true;
    }

    if vk == 0x0D {
        let ctrl_down = unsafe { (GetKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0 };
        let ptr = unsafe { GetWindowLongPtrW(preview_hwnd, GWLP_USERDATA) } as *const PreviewState;
        if !ptr.is_null() {
            let state = unsafe { &*ptr };
            if (ctrl_down || msg_hwnd != state.hwnd_edit) && state.latest_result.is_some() {
                unsafe {
                    let _ = PostMessageW(preview_hwnd, WM_COMMAND, WPARAM(ID_BTN_APPLY), LPARAM(0));
                }
                return true;
            }
        }
    }

    false
}

unsafe extern "system" fn preview_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CREATE => {
            let cs = &*(lparam.0 as *const windows::Win32::UI::WindowsAndMessaging::CREATESTRUCTW);
            let payload = &mut *(cs.lpCreateParams as *mut CreatePayload);
            payload.taken = true;
            let state_ptr = payload.ptr;
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
            let state = &mut *state_ptr;

            let hinst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
            let dpi = GetDpiForSystem().max(96);
            let s = |v: i32| dpi_scale(v, dpi);

            let pad = s(14);
            let content_w = s(426);

            // 1. Barra compacta de estilos
            let btn_w = (content_w - s(18)) / 4;
            let style_ids = [
                ID_BTN_NEUTRO,
                ID_BTN_CASUAL,
                ID_BTN_TRABALHO,
                ID_BTN_FORMAL,
            ];
            for i in 0..4 {
                let bx = pad + (i as i32) * (btn_w + s(6));
                let lbl = to_wide(RevisionStyle::ALL[i].label());
                let btn = CreateWindowExW(
                    Default::default(),
                    w!("BUTTON"),
                    PCWSTR(lbl.as_ptr()),
                    WS_CHILD
                        | WS_VISIBLE
                        | WS_TABSTOP
                        | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(
                            BS_PUSHBUTTON as u32,
                        ),
                    bx,
                    s(12),
                    btn_w,
                    s(28),
                    hwnd,
                    HMENU(style_ids[i] as *mut _),
                    hinst,
                    None,
                )
                .unwrap_or_default();
                apply_font(btn, state.font_normal);
                state.style_btns[i] = btn;
            }

            // 2. Uma única linha limpa de status
            let st = CreateWindowExW(
                Default::default(),
                w!("STATIC"),
                w!(""),
                WS_CHILD | WS_VISIBLE,
                pad,
                s(48),
                content_w,
                s(18),
                hwnd,
                HMENU(ID_LBL_STATUS as *mut _),
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(st, state.font_normal);
            state.hwnd_status = st;

            // 3. Caixa única limpa (editável)
            let rev_edit = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                w!("EDIT"),
                w!(""),
                WS_CHILD
                    | WS_VISIBLE
                    | WS_VSCROLL
                    | WS_TABSTOP
                    | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(
                        (ES_MULTILINE | ES_AUTOVSCROLL) as u32,
                    ),
                pad,
                s(70),
                content_w,
                s(136),
                hwnd,
                HMENU(ID_EDIT_MAIN as *mut _),
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(rev_edit, state.font_editor);
            state.hwnd_edit = rev_edit;

            // 4. Barra de ações enxuta
            let btn_y = s(216);
            let btn_h = s(30);

            let btn_apply = CreateWindowExW(
                Default::default(),
                w!("BUTTON"),
                w!("Aplicar (Enter)"),
                WS_CHILD
                    | WS_VISIBLE
                    | WS_TABSTOP
                    | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(
                        BS_DEFPUSHBUTTON as u32,
                    ),
                pad,
                btn_y,
                s(128),
                btn_h,
                hwnd,
                HMENU(ID_BTN_APPLY as *mut _),
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(btn_apply, state.font_bold);
            state.hwnd_apply = btn_apply;

            let btn_copy = CreateWindowExW(
                Default::default(),
                w!("BUTTON"),
                w!("Copiar"),
                WS_CHILD
                    | WS_VISIBLE
                    | WS_TABSTOP
                    | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(BS_PUSHBUTTON as u32),
                pad + s(134),
                btn_y,
                s(76),
                btn_h,
                hwnd,
                HMENU(ID_BTN_COPY as *mut _),
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(btn_copy, state.font_normal);
            state.hwnd_copy = btn_copy;

            let btn_orig = CreateWindowExW(
                Default::default(),
                w!("BUTTON"),
                w!("Ver original"),
                WS_CHILD
                    | WS_VISIBLE
                    | WS_TABSTOP
                    | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(BS_PUSHBUTTON as u32),
                pad + s(216),
                btn_y,
                s(102),
                btn_h,
                hwnd,
                HMENU(ID_BTN_TOGGLE_ORIG as *mut _),
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(btn_orig, state.font_normal);
            state.hwnd_toggle_orig = btn_orig;

            let btn_cancel = CreateWindowExW(
                Default::default(),
                w!("BUTTON"),
                w!("Cancelar"),
                WS_CHILD
                    | WS_VISIBLE
                    | WS_TABSTOP
                    | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(BS_PUSHBUTTON as u32),
                pad + content_w - s(98),
                btn_y,
                s(98),
                btn_h,
                hwnd,
                HMENU(ID_BTN_CANCEL as *mut _),
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(btn_cancel, state.font_normal);

            let _ = SetWindowPos(hwnd, HWND::default(), 0, 0, s(470), s(298), SWP_NOZORDER | SWP_NOMOVE);
            LRESULT(0)
        }
        WM_APP_REV_DONE => {
            let payload = Box::from_raw(lparam.0 as *mut (u64, RevisionResult));
            let (seq, res) = *payload;
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PreviewState;
            if !ptr.is_null() {
                let state = &mut *ptr;
                if seq == state.request_seq {
                    let status_line = if res.fallback_notice.is_some() && res.engine.is_offline() {
                        format!("{} • {} ms (fallback offline)", res.engine.display_label(), res.elapsed_ms)
                    } else {
                        format!("{} • {} ms", res.engine.display_label(), res.elapsed_ms)
                    };
                    set_text(state.hwnd_status, &status_line);
                    let crlf = to_crlf(&res.revised);
                    state.edited_revised_text = crlf.clone();
                    state.showing_original = false;
                    set_edit_readonly(state.hwnd_edit, false);
                    set_text(state.hwnd_edit, &crlf);
                    let _ = EnableWindow(state.hwnd_apply, true);
                    let _ = EnableWindow(state.hwnd_copy, true);
                    let _ = EnableWindow(state.hwnd_toggle_orig, true);
                    state.latest_result = Some(res);
                    let _ = SetFocus(state.hwnd_apply);
                }
            }
            LRESULT(0)
        }
        WM_CTLCOLORSTATIC => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const PreviewState;
            if !ptr.is_null() {
                let state = &*ptr;
                let hdc = windows::Win32::Graphics::Gdi::HDC(wparam.0 as *mut _);
                windows::Win32::Graphics::Gdi::SetBkMode(
                    hdc,
                    windows::Win32::Graphics::Gdi::TRANSPARENT,
                );
                if HWND(lparam.0 as *mut _) == state.hwnd_status {
                    windows::Win32::Graphics::Gdi::SetTextColor(hdc, COLORREF(0x006B5E4E));
                }
                return LRESULT(state.bg_brush.0 as isize);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_COMMAND => {
            let id = wparam.0 & 0xFFFF;
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PreviewState;
            if !ptr.is_null() {
                let state = &mut *ptr;
                match id {
                    ID_BTN_NEUTRO | ID_BTN_CASUAL | ID_BTN_TRABALHO | ID_BTN_FORMAL => {
                        state.current_style = match id {
                            ID_BTN_NEUTRO => RevisionStyle::Neutro,
                            ID_BTN_CASUAL => RevisionStyle::Casual,
                            ID_BTN_TRABALHO => RevisionStyle::Trabalho,
                            _ => RevisionStyle::Formal,
                        };
                        start_revision_worker(hwnd, state);
                    }
                    ID_BTN_TOGGLE_ORIG => {
                        if state.showing_original {
                            state.showing_original = false;
                            set_edit_readonly(state.hwnd_edit, false);
                            set_text(state.hwnd_edit, &state.edited_revised_text);
                            set_text(state.hwnd_toggle_orig, "Ver original");
                        } else {
                            state.edited_revised_text = get_edit_text(state.hwnd_edit);
                            state.showing_original = true;
                            set_edit_readonly(state.hwnd_edit, true);
                            set_text(state.hwnd_edit, &to_crlf(&state.original_text));
                            set_text(state.hwnd_toggle_orig, "Ver revisado");
                        }
                    }
                    ID_BTN_APPLY => {
                        let text = current_revised_text(state);
                        let target_raw = state.target_hwnd.0 as usize;
                        let _ = DestroyWindow(hwnd);
                        if !text.is_empty() {
                            thread::spawn(move || {
                                clipboard::paste_into_window(HWND(target_raw as *mut _), &text);
                            });
                        }
                    }
                    ID_BTN_COPY => {
                        let text = current_revised_text(state);
                        if !text.is_empty() {
                            clipboard::set_clipboard_text(&text);
                        }
                        let _ = DestroyWindow(hwnd);
                    }
                    ID_BTN_CANCEL => {
                        let target = state.target_hwnd;
                        let _ = DestroyWindow(hwnd);
                        if !target.0.is_null() {
                            let _ = SetForegroundWindow(target);
                        }
                    }
                    _ => {}
                }
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if wparam.0 == 0x1B {
                let _ = PostMessageW(hwnd, WM_COMMAND, WPARAM(ID_BTN_CANCEL), LPARAM(0));
                return LRESULT(0);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_CLOSE => {
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            if let Ok(mut guard) = ACTIVE_PREVIEW.lock() {
                if *guard == hwnd.0 as usize {
                    *guard = 0;
                }
            }
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PreviewState;
            if !ptr.is_null() {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                let state = Box::from_raw(ptr);
                let _ = DeleteObject(state.font_normal);
                let _ = DeleteObject(state.font_bold);
                let _ = DeleteObject(state.font_editor);
                let _ = DeleteObject(state.bg_brush);
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
