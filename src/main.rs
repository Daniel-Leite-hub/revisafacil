#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod clipboard;
mod icon;
mod ui_preview;
mod ui_settings;

use revisafacil::config::AppConfig;
use revisafacil::hotkey::{HotkeySpec, MouseTrigger};
use revisafacil::reviser;
use revisafacil::startup;
use revisafacil::styles::RevisionStyle;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use windows::core::{PCWSTR, w};
use windows::Win32::Foundation::{
    ERROR_ALREADY_EXISTS, GetLastError, HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Controls::{
    InitCommonControlsEx, ICC_STANDARD_CLASSES, ICC_TAB_CLASSES, INITCOMMONCONTROLSEX,
};
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, VK_CONTROL, VK_MENU,
    VK_SHIFT,
};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIIF_WARNING, NIM_ADD,
    NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CallNextHookEx, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyIcon,
    DestroyMenu, DestroyWindow, DispatchMessageW, GetCursorPos, GetForegroundWindow, GetMessageW,
    MessageBoxW, PostMessageW, PostQuitMessage, RegisterClassW, SetForegroundWindow,
    SetWindowsHookExW, TrackPopupMenuEx, TranslateMessage, UnhookWindowsHookEx, HHOOK, HICON,
    MB_ICONINFORMATION, MB_OK, MF_CHECKED, MF_POPUP, MF_SEPARATOR, MF_STRING, MSG, TPM_LEFTALIGN,
    TPM_RETURNCMD, TPM_TOPALIGN, WH_MOUSE_LL, WM_DESTROY, WM_HOTKEY, WM_KEYDOWN, WM_LBUTTONDBLCLK,
    WM_MBUTTONDOWN, WM_MBUTTONUP, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_SYSKEYDOWN, WM_USER, WNDCLASSW,
};

const APP_CLASS: PCWSTR = w!("RevisaFacilHiddenTrayWnd");
const TRAY_UID: u32 = 1001;

const HOTKEY_ID_MENU: i32 = 1;
const HOTKEY_ID_NEUTRO: i32 = 2;
const HOTKEY_ID_CASUAL: i32 = 3;
const HOTKEY_ID_TRABALHO: i32 = 4;
const HOTKEY_ID_FORMAL: i32 = 5;

const WM_TRAY_ICON: u32 = WM_USER + 10;
const WM_TRIGGER_MENU: u32 = WM_USER + 11;
const WM_BALLOON_MSG: u32 = WM_USER + 12;
pub const WM_SUSPEND_HOTKEYS: u32 = WM_USER + 13;
pub const WM_RELOAD_HOTKEYS: u32 = WM_USER + 14;

// IDs do menu flutuante de revisão (no cursor)
const CMD_REV_NEUTRO: u32 = 101;
const CMD_REV_CASUAL: u32 = 102;
const CMD_REV_TRABALHO: u32 = 103;
const CMD_REV_FORMAL: u32 = 104;
const CMD_REV_OFFLINE: u32 = 105;
const CMD_OPEN_SETTINGS: u32 = 107;

// IDs do menu da bandeja do sistema
const TRAY_REVISE_CLIPBOARD: u32 = 201;
const TRAY_TOGGLE_AUTO: u32 = 202;
const TRAY_TOGGLE_OFFLINE: u32 = 203;
const TRAY_TOGGLE_AUTOSTART: u32 = 204;
const TRAY_SETTINGS: u32 = 205;
const TRAY_ABOUT: u32 = 206;
const TRAY_EXIT: u32 = 207;
const TRAY_STYLE_NEUTRO: u32 = 210;
const TRAY_STYLE_CASUAL: u32 = 211;
const TRAY_STYLE_TRABALHO: u32 = 212;
const TRAY_STYLE_FORMAL: u32 = 213;

static MAIN_HWND: AtomicUsize = AtomicUsize::new(0);
static MOUSE_TRIGGER_CODE: AtomicU8 = AtomicU8::new(0);
static HOOKS_SUSPENDED: AtomicBool = AtomicBool::new(false);
static SUPPRESS_NEXT_RBUTTONUP: AtomicBool = AtomicBool::new(false);
static SUPPRESS_NEXT_MBUTTONUP: AtomicBool = AtomicBool::new(false);
static MENU_OPEN: AtomicBool = AtomicBool::new(false);

struct AppState {
    config: Arc<Mutex<AppConfig>>,
    tray_icon_raw: usize,
    mouse_hook_raw: usize,
}

static APP_STATE: Mutex<Option<AppState>> = Mutex::new(None);

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn copy_wide_fixed<const N: usize>(dst: &mut [u16; N], text: &str) {
    dst.fill(0);
    for (i, ch) in text.encode_utf16().take(N - 1).enumerate() {
        dst[i] = ch;
    }
}

fn update_tray_tooltip(hwnd: HWND, cfg: &AppConfig) {
    let tip = format!("RevisaFácil — {}", cfg.trigger_summary());
    let mut nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_UID,
        uFlags: NIF_TIP,
        ..Default::default()
    };
    copy_wide_fixed(&mut nid.szTip, &tip);
    unsafe {
        let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
    }
}

fn show_tray_balloon(hwnd: HWND, title: &str, body: &str, warning: bool) {
    let mut nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_UID,
        uFlags: NIF_INFO,
        dwInfoFlags: if warning { NIIF_WARNING } else { NIIF_INFO },
        ..Default::default()
    };
    copy_wide_fixed(&mut nid.szInfoTitle, title);
    copy_wide_fixed(&mut nid.szInfo, body);
    unsafe {
        let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
    }
}

fn post_balloon(hwnd_raw: usize, title: String, body: String, warning: bool) {
    let payload = Box::into_raw(Box::new((title, body, warning)));
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);
        if PostMessageW(hwnd, WM_BALLOON_MSG, WPARAM(0), LPARAM(payload as isize)).is_err() {
            drop(Box::from_raw(payload));
        }
    }
}

fn unregister_all_hotkeys(hwnd: HWND) {
    unsafe {
        for id in HOTKEY_ID_MENU..=HOTKEY_ID_FORMAL {
            let _ = UnregisterHotKey(hwnd, id);
        }
    }
}

fn register_all_hotkeys(hwnd: HWND, cfg: &AppConfig, notify_conflicts: bool) {
    unregister_all_hotkeys(hwnd);
    MOUSE_TRIGGER_CODE.store(cfg.mouse_trigger.to_code(), Ordering::Relaxed);
    HOOKS_SUSPENDED.store(false, Ordering::SeqCst);

    let bindings: [(i32, &str, &HotkeySpec); 5] = [
        (HOTKEY_ID_MENU, "Menu de revisão", &cfg.hotkey_menu),
        (HOTKEY_ID_NEUTRO, "Neutro", &cfg.hotkey_neutro),
        (HOTKEY_ID_CASUAL, "Casual", &cfg.hotkey_casual),
        (HOTKEY_ID_TRABALHO, "Trabalho", &cfg.hotkey_trabalho),
        (HOTKEY_ID_FORMAL, "Formal", &cfg.hotkey_formal),
    ];

    let mut failed = Vec::new();
    for (id, label, spec) in bindings {
        if spec.is_valid() {
            let ok = unsafe {
                RegisterHotKey(
                    hwnd,
                    id,
                    HOT_KEY_MODIFIERS(spec.win32_modifiers()),
                    spec.vk,
                )
                .is_ok()
            };
            if !ok {
                failed.push(format!("{} ({})", label, spec.format_display()));
            }
        }
    }

    update_tray_tooltip(hwnd, cfg);

    if notify_conflicts && !failed.is_empty() {
        show_tray_balloon(
            hwnd,
            "Conflito de atalho",
            &format!(
                "Não foi possível registrar: {} (já em uso por outro programa).",
                failed.join(", ")
            ),
            true,
        );
    }
}

unsafe extern "system" fn low_level_mouse_proc(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code >= 0
        && !MENU_OPEN.load(Ordering::Relaxed)
        && !HOOKS_SUSPENDED.load(Ordering::Relaxed)
    {
        let msg = wparam.0 as u32;
        let trigger = MouseTrigger::from_code(MOUSE_TRIGGER_CODE.load(Ordering::Relaxed));

        let right_mod_matched = match trigger {
            MouseTrigger::AltRightClick => (GetAsyncKeyState(VK_MENU.0 as i32) as u16 & 0x8000) != 0,
            MouseTrigger::CtrlRightClick => {
                (GetAsyncKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0
            }
            MouseTrigger::ShiftRightClick => {
                (GetAsyncKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0
            }
            _ => false,
        };

        if msg == WM_RBUTTONDOWN && right_mod_matched {
            SUPPRESS_NEXT_RBUTTONUP.store(true, Ordering::SeqCst);
            let hwnd_raw = MAIN_HWND.load(Ordering::Relaxed);
            if hwnd_raw != 0 {
                let _ = PostMessageW(
                    HWND(hwnd_raw as *mut _),
                    WM_TRIGGER_MENU,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
            return LRESULT(1);
        } else if msg == WM_RBUTTONUP && SUPPRESS_NEXT_RBUTTONUP.swap(false, Ordering::SeqCst) {
            return LRESULT(1);
        } else if msg == WM_MBUTTONDOWN && trigger == MouseTrigger::MiddleClick {
            SUPPRESS_NEXT_MBUTTONUP.store(true, Ordering::SeqCst);
            let hwnd_raw = MAIN_HWND.load(Ordering::Relaxed);
            if hwnd_raw != 0 {
                let _ = PostMessageW(
                    HWND(hwnd_raw as *mut _),
                    WM_TRIGGER_MENU,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
            return LRESULT(1);
        } else if msg == WM_MBUTTONUP && SUPPRESS_NEXT_MBUTTONUP.swap(false, Ordering::SeqCst) {
            return LRESULT(1);
        }
    }
    CallNextHookEx(HHOOK::default(), code, wparam, lparam)
}

fn trigger_main_action(main_hwnd: HWND) {
    let config_arc = match APP_STATE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.config.clone()))
    {
        Some(c) => c,
        None => return,
    };
    let cfg = config_arc.lock().map(|g| g.clone()).unwrap_or_default();
    if cfg.auto_replace {
        let target_hwnd = unsafe { GetForegroundWindow() };
        let mut pt = POINT::default();
        unsafe {
            let _ = GetCursorPos(&mut pt);
        }
        run_revision_flow(
            main_hwnd,
            target_hwnd,
            pt,
            cfg.default_style,
            false,
            config_arc,
        );
    } else {
        show_quick_revision_menu(main_hwnd);
    }
}

fn show_quick_revision_menu(main_hwnd: HWND) {
    if MENU_OPEN.swap(true, Ordering::SeqCst) {
        return;
    }

    let target_hwnd = unsafe { GetForegroundWindow() };
    let mut pt = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut pt);
    }

    let config_arc = match APP_STATE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.config.clone()))
    {
        Some(c) => c,
        None => {
            MENU_OPEN.store(false, Ordering::SeqCst);
            return;
        }
    };

    let cfg_snap = config_arc.lock().map(|g| g.clone()).unwrap_or_default();

    let cmd = unsafe {
        let hmenu = match CreatePopupMenu() {
            Ok(m) => m,
            Err(_) => {
                MENU_OPEN.store(false, Ordering::SeqCst);
                return;
            }
        };

        let append = |id: u32, text: &str, checked: bool| {
            let w = to_wide(text);
            let flags = if checked {
                MF_STRING | MF_CHECKED
            } else {
                MF_STRING
            };
            let _ = AppendMenuW(hmenu, flags, id as usize, PCWSTR(w.as_ptr()));
        };

        let fmt_style = |style: RevisionStyle, hk: &HotkeySpec| {
            if hk.is_enabled() {
                format!("{}\t{}", style.menu_label(), hk.format_display())
            } else {
                style.menu_label().to_string()
            }
        };

        append(
            CMD_REV_NEUTRO,
            &fmt_style(RevisionStyle::Neutro, &cfg_snap.hotkey_neutro),
            cfg_snap.default_style == RevisionStyle::Neutro,
        );
        append(
            CMD_REV_CASUAL,
            &fmt_style(RevisionStyle::Casual, &cfg_snap.hotkey_casual),
            cfg_snap.default_style == RevisionStyle::Casual,
        );
        append(
            CMD_REV_TRABALHO,
            &fmt_style(RevisionStyle::Trabalho, &cfg_snap.hotkey_trabalho),
            cfg_snap.default_style == RevisionStyle::Trabalho,
        );
        append(
            CMD_REV_FORMAL,
            &fmt_style(RevisionStyle::Formal, &cfg_snap.hotkey_formal),
            cfg_snap.default_style == RevisionStyle::Formal,
        );
        let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());
        append(CMD_REV_OFFLINE, "Revisar Offline", false);
        append(CMD_OPEN_SETTINGS, "Configurações...", false);

        let _ = SetForegroundWindow(main_hwnd);
        let selected = TrackPopupMenuEx(
            hmenu,
            (TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD).0,
            pt.x,
            pt.y,
            main_hwnd,
            None,
        );
        let _ = DestroyMenu(hmenu);
        selected.0 as u32
    };

    MENU_OPEN.store(false, Ordering::SeqCst);

    match cmd {
        CMD_REV_NEUTRO | CMD_REV_CASUAL | CMD_REV_TRABALHO | CMD_REV_FORMAL | CMD_REV_OFFLINE => {
            let (style, force_offline) = match cmd {
                CMD_REV_NEUTRO => (RevisionStyle::Neutro, false),
                CMD_REV_CASUAL => (RevisionStyle::Casual, false),
                CMD_REV_TRABALHO => (RevisionStyle::Trabalho, false),
                CMD_REV_FORMAL => (RevisionStyle::Formal, false),
                _ => (RevisionStyle::Neutro, true),
            };
            run_revision_flow(main_hwnd, target_hwnd, pt, style, force_offline, config_arc);
        }
        CMD_OPEN_SETTINGS => {
            ui_settings::show_settings(main_hwnd, config_arc);
        }
        _ => {
            if !target_hwnd.0.is_null() {
                unsafe {
                    let _ = SetForegroundWindow(target_hwnd);
                }
            }
        }
    }
}

fn run_direct_style_hotkey(main_hwnd: HWND, style: RevisionStyle) {
    let target_hwnd = unsafe { GetForegroundWindow() };
    let mut pt = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut pt);
    }
    if let Some(config_arc) = APP_STATE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.config.clone()))
    {
        run_revision_flow(main_hwnd, target_hwnd, pt, style, false, config_arc);
    }
}

fn run_revision_flow(
    main_hwnd: HWND,
    target_hwnd: HWND,
    cursor_pt: POINT,
    style: RevisionStyle,
    force_offline: bool,
    config_arc: Arc<Mutex<AppConfig>>,
) {
    let cfg = config_arc.lock().map(|g| g.clone()).unwrap_or_default();
    let selected = match clipboard::capture_selection_from(target_hwnd) {
        Some(t) => t,
        None => {
            show_tray_balloon(
                main_hwnd,
                "Nenhum texto selecionado",
                &format!("Selecione um texto primeiro e use {}.", cfg.trigger_summary()),
                true,
            );
            return;
        }
    };

    if cfg.auto_replace {
        let main_raw = main_hwnd.0 as usize;
        let target_raw = target_hwnd.0 as usize;
        thread::spawn(move || {
            let res = reviser::revise(&selected, style, &cfg, force_offline);
            clipboard::paste_into_window(HWND(target_raw as *mut _), &res.revised);
            if let Some(notice) = res.fallback_notice {
                post_balloon(
                    main_raw,
                    format!("RevisaFácil ({})", res.engine.display_label()),
                    notice,
                    true,
                );
            }
        });
    } else {
        ui_preview::show_preview(
            target_hwnd,
            cursor_pt,
            selected,
            style,
            force_offline,
            config_arc,
        );
    }
}

fn show_tray_context_menu(main_hwnd: HWND) {
    let config_arc = match APP_STATE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.config.clone()))
    {
        Some(c) => c,
        None => return,
    };
    let cfg = config_arc.lock().map(|g| g.clone()).unwrap_or_default();
    let autostart_on = startup::is_autostart_enabled();

    let mut pt = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut pt);
    }

    let cmd = unsafe {
        let hmenu = match CreatePopupMenu() {
            Ok(m) => m,
            Err(_) => return,
        };
        let append = |id: u32, text: &str, checked: bool| {
            let w = to_wide(text);
            let flags = if checked {
                MF_STRING | MF_CHECKED
            } else {
                MF_STRING
            };
            let _ = AppendMenuW(hmenu, flags, id as usize, PCWSTR(w.as_ptr()));
        };

        append(
            TRAY_REVISE_CLIPBOARD,
            "Revisar texto da área de transferência...",
            false,
        );
        let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());
        let direct_label = format!(
            "Aplicar revisão diretamente ao chamar ({})",
            cfg.default_style.label()
        );
        append(TRAY_TOGGLE_AUTO, &direct_label, cfg.auto_replace);

        if let Ok(hsub) = CreatePopupMenu() {
            let style_items = [
                (TRAY_STYLE_NEUTRO, RevisionStyle::Neutro),
                (TRAY_STYLE_CASUAL, RevisionStyle::Casual),
                (TRAY_STYLE_TRABALHO, RevisionStyle::Trabalho),
                (TRAY_STYLE_FORMAL, RevisionStyle::Formal),
            ];
            for (sid, st) in style_items {
                let ws = to_wide(st.menu_label());
                let flags = if cfg.default_style == st {
                    MF_STRING | MF_CHECKED
                } else {
                    MF_STRING
                };
                let _ = AppendMenuW(hsub, flags, sid as usize, PCWSTR(ws.as_ptr()));
            }
            let w_sub_lbl = to_wide(&format!(
                "Estilo pré-selecionado ({})",
                cfg.default_style.label()
            ));
            let _ = AppendMenuW(
                hmenu,
                MF_POPUP,
                hsub.0 as usize,
                PCWSTR(w_sub_lbl.as_ptr()),
            );
        }

        append(
            TRAY_TOGGLE_OFFLINE,
            "Modo somente Offline (sem IA na nuvem)",
            cfg.offline_only,
        );
        append(
            TRAY_TOGGLE_AUTOSTART,
            "Iniciar junto com o Windows",
            autostart_on,
        );
        let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());
        append(TRAY_SETTINGS, "Configurações e Atalhos...", false);
        append(TRAY_ABOUT, "Sobre / Atalhos ativos", false);
        append(TRAY_EXIT, "Sair", false);

        let _ = SetForegroundWindow(main_hwnd);
        let selected = TrackPopupMenuEx(
            hmenu,
            (TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD).0,
            pt.x,
            pt.y,
            main_hwnd,
            None,
        );
        let _ = DestroyMenu(hmenu);
        selected.0 as u32
    };

    match cmd {
        TRAY_REVISE_CLIPBOARD => {
            if let Some(clip) = clipboard::get_clipboard_text().filter(|s| !s.trim().is_empty()) {
                ui_preview::show_preview(
                    HWND::default(),
                    pt,
                    clip,
                    cfg.default_style,
                    false,
                    config_arc,
                );
            } else {
                show_tray_balloon(
                    main_hwnd,
                    "Área de transferência vazia",
                    &format!(
                        "Copie algum texto (Ctrl+C) ou use {} sobre um texto selecionado.",
                        cfg.trigger_summary()
                    ),
                    true,
                );
            }
        }
        TRAY_TOGGLE_AUTO => {
            if let Ok(mut g) = config_arc.lock() {
                g.auto_replace = !g.auto_replace;
                let _ = g.save();
            }
        }
        TRAY_STYLE_NEUTRO | TRAY_STYLE_CASUAL | TRAY_STYLE_TRABALHO | TRAY_STYLE_FORMAL => {
            let new_style = match cmd {
                TRAY_STYLE_CASUAL => RevisionStyle::Casual,
                TRAY_STYLE_TRABALHO => RevisionStyle::Trabalho,
                TRAY_STYLE_FORMAL => RevisionStyle::Formal,
                _ => RevisionStyle::Neutro,
            };
            if let Ok(mut g) = config_arc.lock() {
                g.default_style = new_style;
                let _ = g.save();
            }
        }
        TRAY_TOGGLE_OFFLINE => {
            if let Ok(mut g) = config_arc.lock() {
                g.offline_only = !g.offline_only;
                let _ = g.save();
            }
        }
        TRAY_TOGGLE_AUTOSTART => {
            let target_state = !autostart_on;
            match startup::set_autostart(target_state) {
                Ok(()) => {
                    if let Ok(mut g) = config_arc.lock() {
                        g.start_with_windows = target_state;
                        let _ = g.save();
                    }
                    let msg = if target_state {
                        "RevisaFácil agora iniciará automaticamente com o Windows."
                    } else {
                        "Inicialização automática com o Windows desativada."
                    };
                    show_tray_balloon(main_hwnd, "RevisaFácil", msg, false);
                }
                Err(err) => {
                    show_tray_balloon(main_hwnd, "Erro na inicialização automática", &err, true);
                }
            }
        }
        TRAY_SETTINGS => {
            ui_settings::show_settings(main_hwnd, config_arc);
        }
        TRAY_ABOUT => {
            let about = format!(
                concat!(
                    "RevisaFácil v",
                    env!("CARGO_PKG_VERSION"),
                    " — Revisor Gramatical e de Estilo Ultra-Leve\n\n\
                     Comportamento ao chamar:\n\
                     • Aplicar diretamente: {}\n\
                     • Estilo pré-selecionado: {}\n\n\
                     Atalhos ativos:\n\
                     • Mouse: {}\n\
                     • Atalho principal: {}\n\
                     • Direto — Neutro: {}\n\
                     • Direto — Casual: {}\n\
                     • Direto — Trabalho: {}\n\
                     • Direto — Formal: {}\n\
                     • Iniciar com o Windows: {}\n\n\
                     Motor Híbrido:\n\
                     • Online: Google Gemini API ({}, sem armazenamento no servidor)\n\
                     • Offline automático: Regras PT-BR + Corretor Nativo do Windows\n\n\
                     Configuração: %APPDATA%\\RevisaFacil\\config.json"
                ),
                if cfg.auto_replace { "Ativado" } else { "Desativado (abre menu/prévia)" },
                cfg.default_style.label(),
                cfg.mouse_trigger.label(),
                cfg.hotkey_menu.format_display(),
                cfg.hotkey_neutro.format_display(),
                cfg.hotkey_casual.format_display(),
                cfg.hotkey_trabalho.format_display(),
                cfg.hotkey_formal.format_display(),
                if autostart_on { "Ativado" } else { "Desativado" },
                cfg.effective_model()
            );
            let msg = to_wide(&about);
            let title = to_wide("Sobre o RevisaFácil");
            unsafe {
                let _ = MessageBoxW(
                    main_hwnd,
                    PCWSTR(msg.as_ptr()),
                    PCWSTR(title.as_ptr()),
                    MB_OK | MB_ICONINFORMATION,
                );
            }
        }
        TRAY_EXIT => unsafe {
            let _ = DestroyWindow(main_hwnd);
        },
        _ => {}
    }
}

unsafe extern "system" fn main_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_HOTKEY => {
            match wparam.0 as i32 {
                HOTKEY_ID_MENU => trigger_main_action(hwnd),
                HOTKEY_ID_NEUTRO => run_direct_style_hotkey(hwnd, RevisionStyle::Neutro),
                HOTKEY_ID_CASUAL => run_direct_style_hotkey(hwnd, RevisionStyle::Casual),
                HOTKEY_ID_TRABALHO => run_direct_style_hotkey(hwnd, RevisionStyle::Trabalho),
                HOTKEY_ID_FORMAL => run_direct_style_hotkey(hwnd, RevisionStyle::Formal),
                _ => {}
            }
            LRESULT(0)
        }
        WM_TRIGGER_MENU => {
            trigger_main_action(hwnd);
            LRESULT(0)
        }
        WM_SUSPEND_HOTKEYS => {
            HOOKS_SUSPENDED.store(true, Ordering::SeqCst);
            unregister_all_hotkeys(hwnd);
            LRESULT(0)
        }
        WM_RELOAD_HOTKEYS => {
            if let Some(cfg) = APP_STATE
                .lock()
                .ok()
                .and_then(|g| g.as_ref().and_then(|s| s.config.lock().ok().map(|c| c.clone())))
            {
                register_all_hotkeys(hwnd, &cfg, true);
            }
            LRESULT(0)
        }
        WM_BALLOON_MSG => {
            let payload = Box::from_raw(lparam.0 as *mut (String, String, bool));
            let (title, body, warn) = *payload;
            show_tray_balloon(hwnd, &title, &body, warn);
            LRESULT(0)
        }
        WM_TRAY_ICON => {
            let ev = lparam.0 as u32;
            if ev == WM_RBUTTONUP {
                show_tray_context_menu(hwnd);
            } else if ev == WM_LBUTTONDBLCLK {
                if let Some(cfg) = APP_STATE
                    .lock()
                    .ok()
                    .and_then(|g| g.as_ref().map(|s| s.config.clone()))
                {
                    ui_settings::show_settings(hwnd, cfg);
                }
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            unregister_all_hotkeys(hwnd);
            let nid = NOTIFYICONDATAW {
                cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: hwnd,
                uID: TRAY_UID,
                ..Default::default()
            };
            let _ = Shell_NotifyIconW(NIM_DELETE, &nid);

            if let Ok(mut guard) = APP_STATE.lock() {
                if let Some(st) = guard.take() {
                    if st.mouse_hook_raw != 0 {
                        let _ = UnhookWindowsHookEx(HHOOK(st.mouse_hook_raw as *mut _));
                    }
                    if st.tray_icon_raw != 0 {
                        let _ = DestroyIcon(HICON(st.tray_icon_raw as *mut _));
                    }
                }
            }
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn main() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let icc = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_STANDARD_CLASSES | ICC_TAB_CLASSES,
        };
        let _ = InitCommonControlsEx(&icc);

        // Garante instância única
        let _mutex = CreateMutexW(None, true, w!("RevisaFacil_SingleInstance_v1"));
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let msg = to_wide(
                "O RevisaFácil já está em execução na bandeja do sistema (perto do relógio).",
            );
            let title = to_wide("RevisaFácil");
            let _ = MessageBoxW(
                HWND::default(),
                PCWSTR(msg.as_ptr()),
                PCWSTR(title.as_ptr()),
                MB_OK | MB_ICONINFORMATION,
            );
            return;
        }

        let (mut cfg, is_first_run) = AppConfig::load();
        // Sincroniza flag de autostart com o estado real do Registro do Windows
        cfg.start_with_windows = startup::is_autostart_enabled();
        let has_key = cfg.effective_api_key().is_some();
        let summary = cfg.trigger_summary();
        let config_arc = Arc::new(Mutex::new(cfg.clone()));

        let hinst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        let wc = WNDCLASSW {
            lpfnWndProc: Some(main_wnd_proc),
            hInstance: hinst,
            lpszClassName: APP_CLASS,
            ..Default::default()
        };
        let _ = RegisterClassW(&wc);

        let hwnd = match CreateWindowExW(
            Default::default(),
            APP_CLASS,
            w!("RevisaFácil"),
            Default::default(),
            0,
            0,
            0,
            0,
            None,
            None,
            hinst,
            None,
        ) {
            Ok(h) => h,
            Err(_) => return,
        };
        MAIN_HWND.store(hwnd.0 as usize, Ordering::SeqCst);

        let tray_icon = icon::load_tray_icon().unwrap_or_default();
        let mut nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: TRAY_UID,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: WM_TRAY_ICON,
            hIcon: tray_icon,
            ..Default::default()
        };
        copy_wide_fixed(&mut nid.szTip, &format!("RevisaFácil — {summary}"));
        let _ = Shell_NotifyIconW(NIM_ADD, &nid);

        // Registra hook global leve do mouse (configurável em tempo real)
        let mouse_hook = SetWindowsHookExW(WH_MOUSE_LL, Some(low_level_mouse_proc), hinst, 0)
            .unwrap_or_default();

        if let Ok(mut guard) = APP_STATE.lock() {
            *guard = Some(AppState {
                config: config_arc.clone(),
                tray_icon_raw: tray_icon.0 as usize,
                mouse_hook_raw: mouse_hook.0 as usize,
            });
        }

        // Registra todos os atalhos configurados pelo usuário
        register_all_hotkeys(hwnd, &cfg, true);

        show_tray_balloon(
            hwnd,
            "RevisaFácil ativo!",
            &format!("Selecione qualquer texto e use {summary} para revisar."),
            false,
        );

        if is_first_run && !has_key {
            ui_settings::show_settings(hwnd, config_arc);
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {
            if (msg.message == WM_KEYDOWN || msg.message == WM_SYSKEYDOWN)
                && ui_settings::handle_settings_key(msg.hwnd, msg.message, msg.wParam.0 as u32)
            {
                continue;
            }
            if msg.message == WM_KEYDOWN
                && ui_preview::handle_preview_shortcut(msg.hwnd, msg.wParam.0 as u32)
            {
                continue;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
