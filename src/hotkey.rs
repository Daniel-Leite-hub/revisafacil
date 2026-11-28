use serde::{Deserialize, Serialize};

/// Especificação de um atalho de teclado global do Windows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct HotkeySpec {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
    /// Virtual-Key code Win32 (0 = desativado).
    pub vk: u32,
}

impl HotkeySpec {
    pub const fn new(ctrl: bool, alt: bool, shift: bool, win: bool, vk: u32) -> Self {
        Self {
            ctrl,
            alt,
            shift,
            win,
            vk,
        }
    }

    pub const fn disabled() -> Self {
        Self::new(false, false, false, false, 0)
    }

    pub const fn default_menu() -> Self {
        Self::new(true, false, true, false, b'R' as u32)
    }

    pub fn is_enabled(&self) -> bool {
        self.vk != 0
    }

    pub fn has_modifier(&self) -> bool {
        self.ctrl || self.alt || self.shift || self.win
    }

    pub fn is_modifier_vk(vk: u32) -> bool {
        matches!(
            vk,
            0x10 | 0x11 | 0x12 | 0xA0 | 0xA1 | 0xA2 | 0xA3 | 0xA4 | 0xA5 | 0x5B | 0x5C
        )
    }

    pub fn is_function_vk(vk: u32) -> bool {
        (0x70..=0x7B).contains(&vk) // F1..F12
    }

    /// Exige pelo menos um modificador (Ctrl/Alt/Shift/Win), exceto para teclas F1–F12.
    pub fn is_valid(&self) -> bool {
        if self.vk == 0 || Self::is_modifier_vk(self.vk) {
            return false;
        }
        if vk_display_name(self.vk).is_none() {
            return false;
        }
        self.has_modifier() || Self::is_function_vk(self.vk)
    }

    /// Flags `MOD_*` compatíveis com `RegisterHotKey` (incluindo `MOD_NOREPEAT`).
    pub fn win32_modifiers(&self) -> u32 {
        const MOD_ALT_VAL: u32 = 0x0001;
        const MOD_CONTROL_VAL: u32 = 0x0002;
        const MOD_SHIFT_VAL: u32 = 0x0004;
        const MOD_WIN_VAL: u32 = 0x0008;
        const MOD_NOREPEAT_VAL: u32 = 0x4000;

        let mut flags = MOD_NOREPEAT_VAL;
        if self.alt {
            flags |= MOD_ALT_VAL;
        }
        if self.ctrl {
            flags |= MOD_CONTROL_VAL;
        }
        if self.shift {
            flags |= MOD_SHIFT_VAL;
        }
        if self.win {
            flags |= MOD_WIN_VAL;
        }
        flags
    }

    pub fn format_display(&self) -> String {
        if !self.is_enabled() {
            return "(Desativado)".to_string();
        }
        let mut parts: Vec<String> = Vec::new();
        if self.ctrl {
            parts.push("Ctrl".to_string());
        }
        if self.alt {
            parts.push("Alt".to_string());
        }
        if self.shift {
            parts.push("Shift".to_string());
        }
        if self.win {
            parts.push("Win".to_string());
        }
        if let Some(key) = vk_display_name(self.vk) {
            parts.push(key);
        } else {
            parts.push(format!("VK_{:02X}", self.vk));
        }
        parts.join(" + ")
    }
}

pub fn vk_display_name(vk: u32) -> Option<String> {
    match vk {
        0x30..=0x39 => Some((vk as u8 as char).to_string()),
        0x41..=0x5A => Some((vk as u8 as char).to_string()),
        0x70..=0x7B => Some(format!("F{}", vk - 0x6F)),
        0x60..=0x69 => Some(format!("Num {}", vk - 0x60)),
        0x20 => Some("Espaço".to_string()),
        0x09 => Some("Tab".to_string()),
        0x2D => Some("Insert".to_string()),
        0x2E => Some("Delete".to_string()),
        0x24 => Some("Home".to_string()),
        0x23 => Some("End".to_string()),
        0x21 => Some("PageUp".to_string()),
        0x22 => Some("PageDown".to_string()),
        0x25 => Some("Esquerda".to_string()),
        0x26 => Some("Cima".to_string()),
        0x27 => Some("Direita".to_string()),
        0x28 => Some("Baixo".to_string()),
        0xBA => Some("Ç".to_string()),
        0xBB => Some("=".to_string()),
        0xBC => Some(",".to_string()),
        0xBD => Some("-".to_string()),
        0xBE => Some(".".to_string()),
        0xBF => Some(";".to_string()),
        0xC0 => Some("'".to_string()),
        0xDB => Some("´".to_string()),
        0xDC => Some("]".to_string()),
        0xDD => Some("[".to_string()),
        0xDE => Some("~".to_string()),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MouseTrigger {
    AltRightClick,
    CtrlRightClick,
    ShiftRightClick,
    MiddleClick,
    Disabled,
}

impl Default for MouseTrigger {
    fn default() -> Self {
        MouseTrigger::AltRightClick
    }
}

impl MouseTrigger {
    pub const ALL: [MouseTrigger; 5] = [
        MouseTrigger::AltRightClick,
        MouseTrigger::CtrlRightClick,
        MouseTrigger::ShiftRightClick,
        MouseTrigger::MiddleClick,
        MouseTrigger::Disabled,
    ];

    pub fn label(self) -> &'static str {
        match self {
            MouseTrigger::AltRightClick => "Alt + Botão Direito",
            MouseTrigger::CtrlRightClick => "Ctrl + Botão Direito",
            MouseTrigger::ShiftRightClick => "Shift + Botão Direito",
            MouseTrigger::MiddleClick => "Botão do Meio do mouse",
            MouseTrigger::Disabled => "Desativado (somente teclado)",
        }
    }

    pub fn to_code(self) -> u8 {
        match self {
            MouseTrigger::AltRightClick => 0,
            MouseTrigger::CtrlRightClick => 1,
            MouseTrigger::ShiftRightClick => 2,
            MouseTrigger::MiddleClick => 3,
            MouseTrigger::Disabled => 4,
        }
    }

    pub fn from_code(code: u8) -> Self {
        match code {
            0 => MouseTrigger::AltRightClick,
            1 => MouseTrigger::CtrlRightClick,
            2 => MouseTrigger::ShiftRightClick,
            3 => MouseTrigger::MiddleClick,
            _ => MouseTrigger::Disabled,
        }
    }

    pub fn from_index(idx: usize) -> Self {
        Self::ALL.get(idx).copied().unwrap_or(MouseTrigger::AltRightClick)
    }

    pub fn to_index(self) -> usize {
        Self::ALL.iter().position(|t| *t == self).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_and_validates_hotkeys() {
        let def = HotkeySpec::default_menu();
        assert!(def.is_valid());
        assert_eq!(def.format_display(), "Ctrl + Shift + R");

        let bare_a = HotkeySpec::new(false, false, false, false, b'A' as u32);
        assert!(!bare_a.is_valid());

        let f9 = HotkeySpec::new(false, false, false, false, 0x78);
        assert!(f9.is_valid());
        assert_eq!(f9.format_display(), "F9");

        assert_eq!(HotkeySpec::disabled().format_display(), "(Desativado)");
    }

    #[test]
    fn mouse_trigger_roundtrips() {
        for (i, t) in MouseTrigger::ALL.iter().enumerate() {
            assert_eq!(MouseTrigger::from_code(t.to_code()), *t);
            assert_eq!(MouseTrigger::from_index(i), *t);
            assert_eq!(t.to_index(), i);
        }
    }
}
