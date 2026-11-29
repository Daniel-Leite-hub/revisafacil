use crate::icon;
use crate::{WM_RELOAD_HOTKEYS, WM_SUSPEND_HOTKEYS};
use revisafacil::config::{AppConfig, AVAILABLE_GEMINI_MODELS};
use revisafacil::hotkey::{HotkeySpec, MouseTrigger};
use revisafacil::reviser;
use revisafacil::startup;
use revisafacil::styles::RevisionStyle;
use std::sync::{Arc, Mutex};
use std::thread;
use windows::core::{PCWSTR, PWSTR, w};
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateFontW, CreateSolidBrush, DeleteObject, InvalidateRect, CLEARTYPE_QUALITY,
    CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, FF_SWISS, FW_NORMAL, FW_SEMIBOLD, HBRUSH,
    HFONT, OUT_DEFAULT_PRECIS,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{
    NMHDR, TCIF_TEXT, TCITEMW, TCM_GETCURSEL, TCM_INSERTITEMW, TCN_SELCHANGE, WC_TABCONTROLW,
};
use windows::Win32::UI::HiDpi::GetDpiForSystem;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, SetFocus, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetAncestor, GetSystemMetrics,
    GetWindowLongPtrW, GetWindowTextLengthW, GetWindowTextW, LoadCursorW, MessageBoxW,
    PostMessageW, RegisterClassW, SendMessageW, SetForegroundWindow, SetWindowLongPtrW,
    SetWindowTextW, ShowWindow, BM_GETCHECK, BM_SETCHECK, BS_AUTOCHECKBOX, BS_DEFPUSHBUTTON,
    BS_PUSHBUTTON, CBS_DROPDOWN, CBS_DROPDOWNLIST, CB_ADDSTRING, CB_GETCURSEL, CB_SETCURSEL,
    CS_HREDRAW, CS_VREDRAW, ES_AUTOHSCROLL, ES_PASSWORD, ES_READONLY, GA_ROOT, GWLP_USERDATA,
    HMENU, IDC_ARROW, IDYES, MB_ICONINFORMATION, MB_ICONWARNING, MB_OK, MB_YESNO, SM_CXSCREEN,
    SM_CYSCREEN, SW_HIDE, SW_SHOW, SW_SHOWNORMAL, WM_CLOSE, WM_COMMAND, WM_CREATE,
    WM_CTLCOLORSTATIC, WM_DESTROY, WM_KEYDOWN, WM_NOTIFY, WM_SETFONT, WM_SYSKEYDOWN, WNDCLASSW,
    WS_CAPTION, WS_CHILD, WS_CLIPSIBLINGS, WS_EX_CLIENTEDGE, WS_OVERLAPPED, WS_SYSMENU,
    WS_TABSTOP, WS_VISIBLE,
};

const SETTINGS_CLASS: PCWSTR = w!("RevisaFacilSettingsWnd");
const BST_CHECKED_VAL: usize = 1;
const EM_SETPASSWORDCHAR: u32 = 0x00CC;

const ID_TAB: usize = 3000;
const ID_EDIT_API_KEY: usize = 3001;
const ID_BTN_TOGGLE_KEY: usize = 3002;
const ID_COMBO_MODEL: usize = 3003;
const ID_CHK_AUTOSTART: usize = 3004;
const ID_CHK_AUTO_REPLACE: usize = 3005;
const ID_CHK_OFFLINE_ONLY: usize = 3006;
const ID_COMBO_MOUSE: usize = 3007;
const ID_EDIT_LT_URL: usize = 3008;
const ID_COMBO_DEFAULT_STYLE: usize = 3009;

const ID_BTN_TEST: usize = 3010;
const ID_BTN_RESET_KEYS: usize = 3011;
const ID_BTN_SAVE: usize = 3012;
const ID_BTN_CANCEL: usize = 3013;
const ID_BTN_API_HELP: usize = 3014;

const ID_HK_EDIT_BASE: usize = 3100;
const ID_HK_REC_BASE: usize = 3110;
const ID_HK_CLR_BASE: usize = 3120;

const SLOT_LABELS: [&str; 5] = [
    "Menu:",
    "Neutro:",
    "Casual:",
    "Trabalho:",
    "Formal:",
];

struct SettingsState {
    main_hwnd: HWND,
    config: Arc<Mutex<AppConfig>>,
    hwnd_tab: HWND,
    tab_controls: [Vec<HWND>; 3],
    hwnd_api_key: HWND,
    hwnd_toggle_key: HWND,
    hwnd_model: HWND,
    hwnd_default_style: HWND,
    hwnd_autostart: HWND,
    hwnd_auto_replace: HWND,
    hwnd_offline_only: HWND,
    hwnd_mouse_combo: HWND,
    hwnd_lt_url: HWND,
    hwnd_hk_edits: [HWND; 5],
    hwnd_hk_rec_btns: [HWND; 5],
    hotkeys: [HotkeySpec; 5],
    recording_slot: Option<usize>,
    key_visible: bool,
    font_normal: HFONT,
    font_bold: HFONT,
    bg_brush: HBRUSH,
    tab_page_brush: HBRUSH,
}

static ACTIVE_SETTINGS: Mutex<usize> = Mutex::new(0);
static CLASS_REGISTERED: std::sync::Once = std::sync::Once::new();

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn dpi_scale(val: i32, dpi: u32) -> i32 {
    (val * dpi as i32 + 48) / 96
}

fn get_text(hwnd: HWND) -> String {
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

fn set_text(hwnd: HWND, text: &str) {
    let w = to_wide(text);
    unsafe {
        let _ = SetWindowTextW(hwnd, PCWSTR(w.as_ptr()));
    }
}

fn is_checked(hwnd: HWND) -> bool {
    unsafe { SendMessageW(hwnd, BM_GETCHECK, WPARAM(0), LPARAM(0)).0 as usize == BST_CHECKED_VAL }
}

fn set_checked(hwnd: HWND, checked: bool) {
    unsafe {
        SendMessageW(
            hwnd,
            BM_SETCHECK,
            WPARAM(if checked { BST_CHECKED_VAL } else { 0 }),
            LPARAM(0),
        );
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

fn switch_tab(state: &mut SettingsState, active: usize) {
    if active != 1 {
        stop_recording(state);
    }
    for (tab_idx, ctrls) in state.tab_controls.iter().enumerate() {
        let cmd = if tab_idx == active { SW_SHOW } else { SW_HIDE };
        for &h in ctrls {
            unsafe {
                let _ = ShowWindow(h, cmd);
            }
        }
    }
}

fn refresh_hotkey_fields(state: &SettingsState) {
    for i in 0..5 {
        if state.recording_slot == Some(i) {
            set_text(state.hwnd_hk_edits[i], "Pressione o atalho... (Esc cancela)");
            set_text(state.hwnd_hk_rec_btns[i], "Parar");
        } else {
            set_text(state.hwnd_hk_edits[i], &state.hotkeys[i].format_display());
            set_text(state.hwnd_hk_rec_btns[i], "Gravar");
        }
    }
}

fn stop_recording(state: &mut SettingsState) {
    if state.recording_slot.take().is_some() {
        refresh_hotkey_fields(state);
        unsafe {
            let _ = PostMessageW(state.main_hwnd, WM_RELOAD_HOTKEYS, WPARAM(0), LPARAM(0));
        }
    }
}

pub fn handle_settings_key(msg_hwnd: HWND, msg_type: u32, vk: u32) -> bool {
    if msg_type != WM_KEYDOWN && msg_type != WM_SYSKEYDOWN {
        return false;
    }
    let active = ACTIVE_SETTINGS.lock().map(|g| *g).unwrap_or(0);
    if active == 0 {
        return false;
    }
    let settings_hwnd = HWND(active as *mut _);
    if msg_hwnd != settings_hwnd && unsafe { GetAncestor(msg_hwnd, GA_ROOT) } != settings_hwnd {
        return false;
    }

    let ptr = unsafe { GetWindowLongPtrW(settings_hwnd, GWLP_USERDATA) } as *mut SettingsState;
    if ptr.is_null() {
        return false;
    }
    let state = unsafe { &mut *ptr };
    let slot = match state.recording_slot {
        Some(s) => s,
        None => return false,
    };

    if HotkeySpec::is_modifier_vk(vk) {
        return true;
    }

    let ctrl = unsafe { (GetKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0 };
    let alt = unsafe { (GetKeyState(VK_MENU.0 as i32) as u16 & 0x8000) != 0 };
    let shift = unsafe { (GetKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0 };
    let win = unsafe {
        ((GetKeyState(VK_LWIN.0 as i32) as u16 & 0x8000) != 0)
            || ((GetKeyState(VK_RWIN.0 as i32) as u16 & 0x8000) != 0)
    };

    if vk == 0x1B && !ctrl && !alt && !shift && !win {
        stop_recording(state);
        return true;
    }

    let candidate = HotkeySpec::new(ctrl, alt, shift, win, vk);
    if !candidate.is_valid() {
        set_text(
            state.hwnd_hk_edits[slot],
            "Use Ctrl/Alt/Shift + tecla (ou F1–F12)",
        );
        return true;
    }

    for i in 0..5 {
        if i != slot && state.hotkeys[i] == candidate {
            state.hotkeys[i] = HotkeySpec::disabled();
        }
    }
    state.hotkeys[slot] = candidate;
    stop_recording(state);
    true
}

pub fn show_settings(main_hwnd: HWND, config: Arc<Mutex<AppConfig>>) {
    if let Ok(guard) = ACTIVE_SETTINGS.lock() {
        if *guard != 0 {
            let existing = HWND(*guard as *mut _);
            unsafe {
                let _ = ShowWindow(existing, SW_SHOW);
                let _ = SetForegroundWindow(existing);
            }
            return;
        }
    }

    let hinst: HINSTANCE = unsafe { GetModuleHandleW(None).unwrap_or_default().into() };

    CLASS_REGISTERED.call_once(|| unsafe {
        let bg = CreateSolidBrush(COLORREF(0x00F3F3F3));
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(settings_wnd_proc),
            hInstance: hinst,
            hIcon: icon::load_window_icon().unwrap_or_default(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: bg,
            lpszClassName: SETTINGS_CLASS,
            ..Default::default()
        };
        let _ = RegisterClassW(&wc);
    });

    let dpi = unsafe { GetDpiForSystem().max(96) };
    let win_w = dpi_scale(462, dpi);
    let win_h = dpi_scale(418, dpi);
    let sx = unsafe { GetSystemMetrics(SM_CXSCREEN) };
    let sy = unsafe { GetSystemMetrics(SM_CYSCREEN) };
    let x = ((sx - win_w) / 2).max(20);
    let y = ((sy - win_h) / 2).max(20);

    let cfg_snap = config.lock().map(|g| g.clone()).unwrap_or_default();
    let initial_hotkeys = [
        cfg_snap.hotkey_menu,
        cfg_snap.hotkey_neutro,
        cfg_snap.hotkey_casual,
        cfg_snap.hotkey_trabalho,
        cfg_snap.hotkey_formal,
    ];

    let state = Box::new(SettingsState {
        main_hwnd,
        config,
        hwnd_tab: HWND::default(),
        tab_controls: [Vec::new(), Vec::new(), Vec::new()],
        hwnd_api_key: HWND::default(),
        hwnd_toggle_key: HWND::default(),
        hwnd_model: HWND::default(),
        hwnd_default_style: HWND::default(),
        hwnd_autostart: HWND::default(),
        hwnd_auto_replace: HWND::default(),
        hwnd_offline_only: HWND::default(),
        hwnd_mouse_combo: HWND::default(),
        hwnd_lt_url: HWND::default(),
        hwnd_hk_edits: [HWND::default(); 5],
        hwnd_hk_rec_btns: [HWND::default(); 5],
        hotkeys: initial_hotkeys,
        recording_slot: None,
        key_visible: false,
        font_normal: create_font(dpi, 9, false),
        font_bold: create_font(dpi, 9, true),
        bg_brush: unsafe { CreateSolidBrush(COLORREF(0x00F3F3F3)) },
        tab_page_brush: unsafe { CreateSolidBrush(COLORREF(0x00FFFFFF)) },
    });
    let state_ptr = Box::into_raw(state);
    let mut payload = SettingsCreatePayload {
        ptr: state_ptr,
        taken: false,
    };

    let title = to_wide("RevisaFácil — Configurações");
    let hwnd = unsafe {
        CreateWindowExW(
            Default::default(),
            SETTINGS_CLASS,
            PCWSTR(title.as_ptr()),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU,
            x,
            y,
            win_w,
            win_h,
            None,
            None,
            hinst,
            Some((&mut payload as *mut SettingsCreatePayload) as *const _),
        )
    };

    if let Ok(hwnd) = hwnd {
        if let Ok(mut guard) = ACTIVE_SETTINGS.lock() {
            *guard = hwnd.0 as usize;
        }
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = SetForegroundWindow(hwnd);
        }
    } else if !payload.taken {
        unsafe {
            drop(Box::from_raw(state_ptr));
        }
    }
}

struct SettingsCreatePayload {
    ptr: *mut SettingsState,
    taken: bool,
}

fn read_form_into_config(state: &SettingsState, base: &AppConfig) -> AppConfig {
    let mut cfg = base.clone();
    cfg.gemini_api_key = get_text(state.hwnd_api_key).trim().to_string();
    let m = get_text(state.hwnd_model).trim().to_string();
    if !m.is_empty() && !m.eq_ignore_ascii_case("gemini-4-argon") {
        cfg.gemini_model = m;
    }
    let style_idx = unsafe {
        SendMessageW(state.hwnd_default_style, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0
    };
    cfg.default_style = if style_idx >= 0 {
        RevisionStyle::from_index(style_idx as usize)
    } else {
        RevisionStyle::Neutro
    };
    cfg.start_with_windows = is_checked(state.hwnd_autostart);
    cfg.auto_replace = is_checked(state.hwnd_auto_replace);
    cfg.offline_only = is_checked(state.hwnd_offline_only);

    let sel_idx =
        unsafe { SendMessageW(state.hwnd_mouse_combo, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 };
    cfg.mouse_trigger = if sel_idx >= 0 {
        MouseTrigger::from_index(sel_idx as usize)
    } else {
        MouseTrigger::AltRightClick
    };

    cfg.hotkey_menu = state.hotkeys[0].clone();
    cfg.hotkey_neutro = state.hotkeys[1].clone();
    cfg.hotkey_casual = state.hotkeys[2].clone();
    cfg.hotkey_trabalho = state.hotkeys[3].clone();
    cfg.hotkey_formal = state.hotkeys[4].clone();
    cfg.languagetool_url = get_text(state.hwnd_lt_url).trim().to_string();
    cfg
}

unsafe extern "system" fn settings_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CREATE => {
            let cs = &*(lparam.0 as *const windows::Win32::UI::WindowsAndMessaging::CREATESTRUCTW);
            let payload = &mut *(cs.lpCreateParams as *mut SettingsCreatePayload);
            payload.taken = true;
            let state_ptr = payload.ptr;
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
            let state = &mut *state_ptr;

            let cfg = state.config.lock().map(|g| g.clone()).unwrap_or_default();
            let autostart_live = startup::is_autostart_enabled();
            let hinst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
            let dpi = GetDpiForSystem().max(96);
            let s = |v: i32| dpi_scale(v, dpi);

            let pad = s(14);
            let tab_w = s(418);
            let tab_h = s(312);

            // Controle de Abas nativo (Geral | Atalhos | Avançado)
            let hwnd_tab = CreateWindowExW(
                Default::default(),
                WC_TABCONTROLW,
                w!(""),
                WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS | WS_TABSTOP,
                pad,
                s(12),
                tab_w,
                tab_h,
                hwnd,
                HMENU(ID_TAB as *mut _),
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(hwnd_tab, state.font_normal);

            for (idx, name) in ["Geral", "Atalhos", "Avançado"].iter().enumerate() {
                let mut wide = to_wide(name);
                let item = TCITEMW {
                    mask: TCIF_TEXT,
                    pszText: PWSTR(wide.as_mut_ptr()),
                    ..Default::default()
                };
                SendMessageW(
                    hwnd_tab,
                    TCM_INSERTITEMW,
                    WPARAM(idx),
                    LPARAM(&item as *const _ as isize),
                );
            }
            state.hwnd_tab = hwnd_tab;

            let px = pad + s(16);
            let inner_w = tab_w - s(32);

            // ==================== ABA 0: GERAL ====================
            let lbl1 = CreateWindowExW(
                Default::default(),
                w!("STATIC"),
                w!("Chave API Gemini (criptografada no Windows):"),
                WS_CHILD | WS_VISIBLE,
                px,
                s(52),
                inner_w - s(96),
                s(18),
                hwnd,
                None,
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(lbl1, state.font_bold);
            state.tab_controls[0].push(lbl1);

            let btn_help = CreateWindowExW(
                Default::default(),
                w!("BUTTON"),
                w!("Como obter?"),
                WS_CHILD
                    | WS_VISIBLE
                    | WS_TABSTOP
                    | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(BS_PUSHBUTTON as u32),
                px + inner_w - s(92),
                s(48),
                s(92),
                s(22),
                hwnd,
                HMENU(ID_BTN_API_HELP as *mut _),
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(btn_help, state.font_normal);
            state.tab_controls[0].push(btn_help);

            let edit_key = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                w!("EDIT"),
                w!(""),
                WS_CHILD
                    | WS_VISIBLE
                    | WS_TABSTOP
                    | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(
                        (ES_AUTOHSCROLL | ES_PASSWORD) as u32,
                    ),
                px,
                s(72),
                inner_w - s(80),
                s(25),
                hwnd,
                HMENU(ID_EDIT_API_KEY as *mut _),
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(edit_key, state.font_normal);
            set_text(edit_key, &cfg.gemini_api_key);
            state.hwnd_api_key = edit_key;
            state.tab_controls[0].push(edit_key);

            let btn_eye = CreateWindowExW(
                Default::default(),
                w!("BUTTON"),
                w!("Mostrar"),
                WS_CHILD
                    | WS_VISIBLE
                    | WS_TABSTOP
                    | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(BS_PUSHBUTTON as u32),
                px + inner_w - s(74),
                s(71),
                s(74),
                s(27),
                hwnd,
                HMENU(ID_BTN_TOGGLE_KEY as *mut _),
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(btn_eye, state.font_normal);
            state.hwnd_toggle_key = btn_eye;
            state.tab_controls[0].push(btn_eye);

            let lbl2 = CreateWindowExW(
                Default::default(),
                w!("STATIC"),
                w!("Modelo Gemini:"),
                WS_CHILD | WS_VISIBLE,
                px,
                s(108),
                inner_w,
                s(18),
                hwnd,
                None,
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(lbl2, state.font_bold);
            state.tab_controls[0].push(lbl2);

            let combo = CreateWindowExW(
                Default::default(),
                w!("COMBOBOX"),
                w!(""),
                WS_CHILD
                    | WS_VISIBLE
                    | WS_TABSTOP
                    | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(CBS_DROPDOWN as u32),
                px,
                s(128),
                inner_w,
                s(110),
                hwnd,
                HMENU(ID_COMBO_MODEL as *mut _),
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(combo, state.font_normal);
            for m in AVAILABLE_GEMINI_MODELS {
                let w_m = to_wide(m);
                SendMessageW(combo, CB_ADDSTRING, WPARAM(0), LPARAM(w_m.as_ptr() as isize));
            }
            set_text(combo, cfg.effective_model());
            state.hwnd_model = combo;
            state.tab_controls[0].push(combo);

            let lbl_style = CreateWindowExW(
                Default::default(),
                w!("STATIC"),
                w!("Estilo pré-selecionado (padrão):"),
                WS_CHILD | WS_VISIBLE,
                px,
                s(160),
                inner_w,
                s(18),
                hwnd,
                None,
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(lbl_style, state.font_bold);
            state.tab_controls[0].push(lbl_style);

            let combo_style = CreateWindowExW(
                Default::default(),
                w!("COMBOBOX"),
                w!(""),
                WS_CHILD
                    | WS_VISIBLE
                    | WS_TABSTOP
                    | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(
                        CBS_DROPDOWNLIST as u32,
                    ),
                px,
                s(180),
                inner_w,
                s(140),
                hwnd,
                HMENU(ID_COMBO_DEFAULT_STYLE as *mut _),
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(combo_style, state.font_normal);
            for st in RevisionStyle::ALL {
                let w_s = to_wide(st.menu_label());
                SendMessageW(
                    combo_style,
                    CB_ADDSTRING,
                    WPARAM(0),
                    LPARAM(w_s.as_ptr() as isize),
                );
            }
            SendMessageW(
                combo_style,
                CB_SETCURSEL,
                WPARAM(cfg.default_style.to_index()),
                LPARAM(0),
            );
            state.hwnd_default_style = combo_style;
            state.tab_controls[0].push(combo_style);

            let make_chk = |text: PCWSTR, y: i32, id: usize, checked: bool| {
                let c = CreateWindowExW(
                    Default::default(),
                    w!("BUTTON"),
                    text,
                    WS_CHILD
                        | WS_VISIBLE
                        | WS_TABSTOP
                        | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(
                            BS_AUTOCHECKBOX as u32,
                        ),
                    px,
                    s(y),
                    inner_w,
                    s(22),
                    hwnd,
                    HMENU(id as *mut _),
                    hinst,
                    None,
                )
                .unwrap_or_default();
                apply_font(c, state.font_normal);
                set_checked(c, checked);
                c
            };

            state.hwnd_auto_replace = make_chk(
                w!("Aplicar revisão diretamente ao chamar (usa o estilo acima)"),
                218,
                ID_CHK_AUTO_REPLACE,
                cfg.auto_replace,
            );
            state.tab_controls[0].push(state.hwnd_auto_replace);

            state.hwnd_autostart = make_chk(
                w!("Iniciar junto com o Windows"),
                246,
                ID_CHK_AUTOSTART,
                autostart_live,
            );
            state.tab_controls[0].push(state.hwnd_autostart);

            state.hwnd_offline_only = make_chk(
                w!("Modo somente offline (sem chamadas de IA)"),
                274,
                ID_CHK_OFFLINE_ONLY,
                cfg.offline_only,
            );
            state.tab_controls[0].push(state.hwnd_offline_only);

            // ==================== ABA 1: ATALHOS ====================
            let lbl_mouse = CreateWindowExW(
                Default::default(),
                w!("STATIC"),
                w!("Mouse:"),
                WS_CHILD,
                px,
                s(54),
                s(52),
                s(18),
                hwnd,
                None,
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(lbl_mouse, state.font_bold);
            state.tab_controls[1].push(lbl_mouse);

            let mouse_combo = CreateWindowExW(
                Default::default(),
                w!("COMBOBOX"),
                w!(""),
                WS_CHILD
                    | WS_TABSTOP
                    | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(
                        CBS_DROPDOWNLIST as u32,
                    ),
                px + s(56),
                s(50),
                inner_w - s(142),
                s(150),
                hwnd,
                HMENU(ID_COMBO_MOUSE as *mut _),
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(mouse_combo, state.font_normal);
            for mt in MouseTrigger::ALL {
                let w_mt = to_wide(mt.label());
                SendMessageW(
                    mouse_combo,
                    CB_ADDSTRING,
                    WPARAM(0),
                    LPARAM(w_mt.as_ptr() as isize),
                );
            }
            SendMessageW(
                mouse_combo,
                CB_SETCURSEL,
                WPARAM(cfg.mouse_trigger.to_index()),
                LPARAM(0),
            );
            state.hwnd_mouse_combo = mouse_combo;
            state.tab_controls[1].push(mouse_combo);

            let btn_reset = CreateWindowExW(
                Default::default(),
                w!("BUTTON"),
                w!("Padrão"),
                WS_CHILD
                    | WS_TABSTOP
                    | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(BS_PUSHBUTTON as u32),
                px + inner_w - s(78),
                s(49),
                s(78),
                s(25),
                hwnd,
                HMENU(ID_BTN_RESET_KEYS as *mut _),
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(btn_reset, state.font_normal);
            state.tab_controls[1].push(btn_reset);

            let lbl_hk = CreateWindowExW(
                Default::default(),
                w!("STATIC"),
                w!("Teclado (clique em Gravar e pressione a combinação):"),
                WS_CHILD,
                px,
                s(86),
                inner_w,
                s(18),
                hwnd,
                None,
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(lbl_hk, state.font_bold);
            state.tab_controls[1].push(lbl_hk);

            let lbl_w = s(68);
            let rec_w = s(66);
            let clr_w = s(28);
            let edit_w = inner_w - lbl_w - rec_w - clr_w - s(14);

            for i in 0..5 {
                let row_y = s(108 + (i as i32) * 30);
                let w_lbl = to_wide(SLOT_LABELS[i]);
                let lbl = CreateWindowExW(
                    Default::default(),
                    w!("STATIC"),
                    PCWSTR(w_lbl.as_ptr()),
                    WS_CHILD,
                    px,
                    row_y + s(4),
                    lbl_w,
                    s(18),
                    hwnd,
                    None,
                    hinst,
                    None,
                )
                .unwrap_or_default();
                apply_font(lbl, state.font_normal);
                state.tab_controls[1].push(lbl);

                let edit = CreateWindowExW(
                    WS_EX_CLIENTEDGE,
                    w!("EDIT"),
                    w!(""),
                    WS_CHILD
                        | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(
                            (ES_READONLY | ES_AUTOHSCROLL) as u32,
                        ),
                    px + lbl_w + s(4),
                    row_y,
                    edit_w,
                    s(24),
                    hwnd,
                    HMENU((ID_HK_EDIT_BASE + i) as *mut _),
                    hinst,
                    None,
                )
                .unwrap_or_default();
                apply_font(edit, state.font_normal);
                state.hwnd_hk_edits[i] = edit;
                state.tab_controls[1].push(edit);

                let btn_rec = CreateWindowExW(
                    Default::default(),
                    w!("BUTTON"),
                    w!("Gravar"),
                    WS_CHILD
                        | WS_TABSTOP
                        | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(
                            BS_PUSHBUTTON as u32,
                        ),
                    px + lbl_w + edit_w + s(9),
                    row_y - s(1),
                    rec_w,
                    s(26),
                    hwnd,
                    HMENU((ID_HK_REC_BASE + i) as *mut _),
                    hinst,
                    None,
                )
                .unwrap_or_default();
                apply_font(btn_rec, state.font_normal);
                state.hwnd_hk_rec_btns[i] = btn_rec;
                state.tab_controls[1].push(btn_rec);

                let btn_clr = CreateWindowExW(
                    Default::default(),
                    w!("BUTTON"),
                    w!("×"),
                    WS_CHILD
                        | WS_TABSTOP
                        | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(
                            BS_PUSHBUTTON as u32,
                        ),
                    px + lbl_w + edit_w + rec_w + s(14),
                    row_y - s(1),
                    clr_w,
                    s(26),
                    hwnd,
                    HMENU((ID_HK_CLR_BASE + i) as *mut _),
                    hinst,
                    None,
                )
                .unwrap_or_default();
                apply_font(btn_clr, state.font_normal);
                state.tab_controls[1].push(btn_clr);
            }
            refresh_hotkey_fields(state);

            // ==================== ABA 2: AVANÇADO ====================
            let lbl_lt = CreateWindowExW(
                Default::default(),
                w!("STATIC"),
                w!("LanguageTool local opcional (URL /v2/check):"),
                WS_CHILD,
                px,
                s(54),
                inner_w,
                s(18),
                hwnd,
                None,
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(lbl_lt, state.font_bold);
            state.tab_controls[2].push(lbl_lt);

            let edit_lt = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                w!("EDIT"),
                w!(""),
                WS_CHILD
                    | WS_TABSTOP
                    | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(ES_AUTOHSCROLL as u32),
                px,
                s(76),
                inner_w,
                s(25),
                hwnd,
                HMENU(ID_EDIT_LT_URL as *mut _),
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(edit_lt, state.font_normal);
            set_text(edit_lt, &cfg.languagetool_url);
            state.hwnd_lt_url = edit_lt;
            state.tab_controls[2].push(edit_lt);

            let lbl_lt_hint = CreateWindowExW(
                Default::default(),
                w!("STATIC"),
                w!("Deixe vazio para usar o Motor Offline PT-BR embutido (regras gramaticais + corretor nativo do Windows, sem depender de Java)."),
                WS_CHILD,
                px,
                s(110),
                inner_w,
                s(38),
                hwnd,
                None,
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(lbl_lt_hint, state.font_normal);
            state.tab_controls[2].push(lbl_lt_hint);

            let lbl_cfg = CreateWindowExW(
                Default::default(),
                w!("STATIC"),
                w!("Arquivo de configuração:"),
                WS_CHILD,
                px,
                s(164),
                inner_w,
                s(18),
                hwnd,
                None,
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(lbl_cfg, state.font_bold);
            state.tab_controls[2].push(lbl_cfg);

            let edit_cfg_path = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                w!("EDIT"),
                w!(""),
                WS_CHILD
                    | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(
                        (ES_READONLY | ES_AUTOHSCROLL) as u32,
                    ),
                px,
                s(186),
                inner_w,
                s(24),
                hwnd,
                None,
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(edit_cfg_path, state.font_normal);
            set_text(edit_cfg_path, &AppConfig::config_path().display().to_string());
            state.tab_controls[2].push(edit_cfg_path);

            // ==================== RODAPÉ FIXO ====================
            let btn_y = s(336);
            let btn_h = s(30);

            let btn_test = CreateWindowExW(
                Default::default(),
                w!("BUTTON"),
                w!("Testar Revisão"),
                WS_CHILD
                    | WS_VISIBLE
                    | WS_TABSTOP
                    | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(BS_PUSHBUTTON as u32),
                pad,
                btn_y,
                s(118),
                btn_h,
                hwnd,
                HMENU(ID_BTN_TEST as *mut _),
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(btn_test, state.font_normal);

            let btn_save = CreateWindowExW(
                Default::default(),
                w!("BUTTON"),
                w!("Salvar"),
                WS_CHILD
                    | WS_VISIBLE
                    | WS_TABSTOP
                    | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(
                        BS_DEFPUSHBUTTON as u32,
                    ),
                pad + tab_w - s(194),
                btn_y,
                s(94),
                btn_h,
                hwnd,
                HMENU(ID_BTN_SAVE as *mut _),
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(btn_save, state.font_bold);

            let btn_cancel = CreateWindowExW(
                Default::default(),
                w!("BUTTON"),
                w!("Fechar"),
                WS_CHILD
                    | WS_VISIBLE
                    | WS_TABSTOP
                    | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(BS_PUSHBUTTON as u32),
                pad + tab_w - s(94),
                btn_y,
                s(94),
                btn_h,
                hwnd,
                HMENU(ID_BTN_CANCEL as *mut _),
                hinst,
                None,
            )
            .unwrap_or_default();
            apply_font(btn_cancel, state.font_normal);

            switch_tab(state, 0);
            LRESULT(0)
        }
        WM_NOTIFY => {
            let hdr = &*(lparam.0 as *const NMHDR);
            if hdr.idFrom == ID_TAB && hdr.code == TCN_SELCHANGE {
                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SettingsState;
                if !ptr.is_null() {
                    let state = &mut *ptr;
                    let sel = SendMessageW(state.hwnd_tab, TCM_GETCURSEL, WPARAM(0), LPARAM(0)).0;
                    if (0..3).contains(&sel) {
                        switch_tab(state, sel as usize);
                    }
                }
            }
            LRESULT(0)
        }
        WM_CTLCOLORSTATIC => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const SettingsState;
            if !ptr.is_null() {
                let state = &*ptr;
                let hdc = windows::Win32::Graphics::Gdi::HDC(wparam.0 as *mut _);
                windows::Win32::Graphics::Gdi::SetBkMode(
                    hdc,
                    windows::Win32::Graphics::Gdi::TRANSPARENT,
                );
                return LRESULT(state.tab_page_brush.0 as isize);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_COMMAND => {
            let id = wparam.0 & 0xFFFF;
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SettingsState;
            if !ptr.is_null() {
                let state = &mut *ptr;
                if (ID_HK_REC_BASE..ID_HK_REC_BASE + 5).contains(&id) {
                    let slot = id - ID_HK_REC_BASE;
                    if state.recording_slot == Some(slot) {
                        stop_recording(state);
                    } else {
                        state.recording_slot = Some(slot);
                        let _ = PostMessageW(
                            state.main_hwnd,
                            WM_SUSPEND_HOTKEYS,
                            WPARAM(0),
                            LPARAM(0),
                        );
                        refresh_hotkey_fields(state);
                        let _ = SetFocus(hwnd);
                    }
                    return LRESULT(0);
                } else if (ID_HK_CLR_BASE..ID_HK_CLR_BASE + 5).contains(&id) {
                    let slot = id - ID_HK_CLR_BASE;
                    if state.recording_slot == Some(slot) {
                        stop_recording(state);
                    }
                    state.hotkeys[slot] = HotkeySpec::disabled();
                    refresh_hotkey_fields(state);
                    return LRESULT(0);
                }

                match id {
                    ID_BTN_API_HELP => {
                        let guide = to_wide(concat!(
                            "Como obter sua chave gratuita da API Gemini (2 minutos):\n\n",
                            "1. Acesse: https://aistudio.google.com/apikey\n",
                            "2. Entre com sua conta Google\n",
                            "3. Clique em \"Create API key\" (Criar chave de API)\n",
                            "4. Copie a chave (começa com AIza...) e cole aqui\n\n",
                            "Sua chave é salva criptografada com Windows DPAPI.\n\n",
                            "Deseja abrir a página do Google AI Studio no navegador agora?"
                        ));
                        let title = to_wide("RevisaFácil — Tutorial da Chave API");
                        let choice = MessageBoxW(
                            hwnd,
                            PCWSTR(guide.as_ptr()),
                            PCWSTR(title.as_ptr()),
                            MB_YESNO | MB_ICONINFORMATION,
                        );
                        if choice == IDYES {
                            let _ = ShellExecuteW(
                                hwnd,
                                w!("open"),
                                w!("https://aistudio.google.com/apikey"),
                                PCWSTR::null(),
                                PCWSTR::null(),
                                SW_SHOWNORMAL,
                            );
                        }
                    }
                    ID_BTN_TOGGLE_KEY => {
                        state.key_visible = !state.key_visible;
                        let ch = if state.key_visible { 0usize } else { '*' as usize };
                        SendMessageW(
                            state.hwnd_api_key,
                            EM_SETPASSWORDCHAR,
                            WPARAM(ch),
                            LPARAM(0),
                        );
                        let _ = InvalidateRect(state.hwnd_api_key, None, true);
                        set_text(
                            state.hwnd_toggle_key,
                            if state.key_visible { "Ocultar" } else { "Mostrar" },
                        );
                    }
                    ID_BTN_RESET_KEYS => {
                        stop_recording(state);
                        SendMessageW(
                            state.hwnd_mouse_combo,
                            CB_SETCURSEL,
                            WPARAM(MouseTrigger::AltRightClick.to_index()),
                            LPARAM(0),
                        );
                        state.hotkeys = [
                            HotkeySpec::default_menu(),
                            HotkeySpec::disabled(),
                            HotkeySpec::disabled(),
                            HotkeySpec::disabled(),
                            HotkeySpec::disabled(),
                        ];
                        refresh_hotkey_fields(state);
                    }
                    ID_BTN_TEST => {
                        stop_recording(state);
                        let base = state.config.lock().map(|g| g.clone()).unwrap_or_default();
                        let test_cfg = read_form_into_config(state, &base);
                        let owner_raw = hwnd.0 as usize;
                        thread::spawn(move || {
                            let sample = "oi prof a gente vamos mandar o trabalho no classrom pra mim ver se nao tem erro";
                            let style = test_cfg.default_style;
                            let res = reviser::revise(sample, style, &test_cfg, false);
                            let mut msg_txt = format!(
                                "Motor: {}\nTempo: {} ms\n\nOriginal:\n{}\n\nRevisado ({}):\n{}",
                                res.engine.display_label(),
                                res.elapsed_ms,
                                sample,
                                style.label(),
                                res.revised
                            );
                            if let Some(notice) = res.fallback_notice {
                                msg_txt.push_str(&format!("\n\nObservação:\n{notice}"));
                            }
                            let w_msg = to_wide(&msg_txt);
                            let w_title = to_wide("RevisaFácil — Teste de Revisão");
                            let owner = HWND(owner_raw as *mut _);
                            let _ = MessageBoxW(
                                owner,
                                PCWSTR(w_msg.as_ptr()),
                                PCWSTR(w_title.as_ptr()),
                                MB_OK | MB_ICONINFORMATION,
                            );
                        });
                    }
                    ID_BTN_SAVE => {
                        stop_recording(state);
                        let mut updated = {
                            let base = state.config.lock().map(|g| g.clone()).unwrap_or_default();
                            read_form_into_config(state, &base)
                        };

                        if !updated.languagetool_url.is_empty()
                            && !revisafacil::offline::is_safe_languagetool_url(
                                &updated.languagetool_url,
                            )
                        {
                            let w_warn = to_wide(
                                "Por segurança, a URL do LanguageTool aceita apenas http://localhost (127.0.0.1 / [::1]) ou https://.\n\nCorrija a URL na aba Avançado ou deixe em branco.",
                            );
                            let w_title = to_wide("RevisaFácil — URL não permitida");
                            let _ = MessageBoxW(
                                hwnd,
                                PCWSTR(w_warn.as_ptr()),
                                PCWSTR(w_title.as_ptr()),
                                MB_OK | MB_ICONWARNING,
                            );
                            return LRESULT(0);
                        }

                        if let Err(err) = startup::set_autostart(updated.start_with_windows) {
                            let w_err = to_wide(&format!(
                                "Não foi possível alterar a inicialização com o Windows:\n{err}"
                            ));
                            let w_title = to_wide("RevisaFácil — Aviso");
                            let _ = MessageBoxW(
                                hwnd,
                                PCWSTR(w_err.as_ptr()),
                                PCWSTR(w_title.as_ptr()),
                                MB_OK | MB_ICONWARNING,
                            );
                            updated.start_with_windows = startup::is_autostart_enabled();
                        }

                        if let Ok(mut guard) = state.config.lock() {
                            *guard = updated.clone();
                            let _ = updated.save();
                        }
                        let _ = PostMessageW(
                            state.main_hwnd,
                            WM_RELOAD_HOTKEYS,
                            WPARAM(0),
                            LPARAM(0),
                        );
                        let _ = DestroyWindow(hwnd);
                    }
                    ID_BTN_CANCEL => {
                        stop_recording(state);
                        let _ = DestroyWindow(hwnd);
                    }
                    _ => {}
                }
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            if let Ok(mut guard) = ACTIVE_SETTINGS.lock() {
                if *guard == hwnd.0 as usize {
                    *guard = 0;
                }
            }
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SettingsState;
            if !ptr.is_null() {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                let state = Box::from_raw(ptr);
                let _ = PostMessageW(state.main_hwnd, WM_RELOAD_HOTKEYS, WPARAM(0), LPARAM(0));
                let _ = DeleteObject(state.font_normal);
                let _ = DeleteObject(state.font_bold);
                let _ = DeleteObject(state.bg_brush);
                let _ = DeleteObject(state.tab_page_brush);
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
