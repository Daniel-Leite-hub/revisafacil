use crate::hotkey::{HotkeySpec, MouseTrigger};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub const DEFAULT_GEMINI_MODEL: &str = "gemini-3.5-flash-lite";
pub const AVAILABLE_GEMINI_MODELS: &[&str] = &[
    "gemini-3.5-flash-lite",
    "gemini-4-hydrogen",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    /// Google Gemini API Key (se vazio, também tenta a variável de ambiente GEMINI_API_KEY)
    pub gemini_api_key: String,
    /// Modelo Gemini na Interactions API (v1)
    pub gemini_model: String,
    /// Se true, substitui o texto direto sem abrir a janela de prévia
    pub auto_replace: bool,
    /// Se true, inicia automaticamente junto com o Windows (HKCU\...\Run)
    pub start_with_windows: bool,
    /// Se true, nunca faz chamadas externas (usa sempre o motor gramatical offline)
    pub offline_only: bool,
    /// Gatilho de mouse global configurável
    pub mouse_trigger: MouseTrigger,
    /// Atalho de teclado para abrir o menu flutuante de revisão
    pub hotkey_menu: HotkeySpec,
    /// Atalhos diretos opcionais para revisar imediatamente em cada estilo
    pub hotkey_neutro: HotkeySpec,
    pub hotkey_casual: HotkeySpec,
    pub hotkey_trabalho: HotkeySpec,
    pub hotkey_formal: HotkeySpec,
    /// URL opcional de um servidor LanguageTool local (ex: http://localhost:8081/v2/check)
    pub languagetool_url: String,
    /// Timeout da chamada de IA em segundos antes de cair para o motor offline
    pub api_timeout_secs: u32,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            gemini_api_key: String::new(),
            gemini_model: DEFAULT_GEMINI_MODEL.to_string(),
            auto_replace: false,
            start_with_windows: false,
            offline_only: false,
            mouse_trigger: MouseTrigger::AltRightClick,
            hotkey_menu: HotkeySpec::default_menu(),
            hotkey_neutro: HotkeySpec::disabled(),
            hotkey_casual: HotkeySpec::disabled(),
            hotkey_trabalho: HotkeySpec::disabled(),
            hotkey_formal: HotkeySpec::disabled(),
            languagetool_url: String::new(),
            api_timeout_secs: 15,
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        if let Ok(appdata) = std::env::var("APPDATA") {
            let mut dir = PathBuf::from(appdata);
            dir.push("RevisaFacil");
            dir.push("config.json");
            return dir;
        }
        PathBuf::from("revisafacil_config.json")
    }

    pub fn load() -> (Self, bool) {
        let path = Self::config_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&raw) {
                // Migra caso um config.json antigo apontasse para o modelo removido gemini-4-argon
                if cfg.gemini_model.trim().eq_ignore_ascii_case("gemini-4-argon") {
                    cfg.gemini_model = DEFAULT_GEMINI_MODEL.to_string();
                    let _ = cfg.save();
                }
                return (cfg, false);
            }
        }
        let cfg = Self::default();
        let _ = cfg.save();
        (cfg, true)
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Falha ao criar pasta de configuração: {e}"))?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Falha ao serializar configuração: {e}"))?;
        fs::write(&path, json)
            .map_err(|e| format!("Falha ao salvar configuração: {e}"))?;
        Ok(())
    }

    pub fn effective_api_key(&self) -> Option<String> {
        let trimmed = self.gemini_api_key.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
        if let Ok(env_key) = std::env::var("GEMINI_API_KEY") {
            let trimmed_env = env_key.trim();
            if !trimmed_env.is_empty() {
                return Some(trimmed_env.to_string());
            }
        }
        None
    }

    pub fn effective_model(&self) -> &str {
        let m = self.gemini_model.trim();
        if m.is_empty() || m.eq_ignore_ascii_case("gemini-4-argon") {
            DEFAULT_GEMINI_MODEL
        } else {
            m
        }
    }

    pub fn trigger_summary(&self) -> String {
        let mut parts = Vec::new();
        if self.mouse_trigger != MouseTrigger::Disabled {
            parts.push(self.mouse_trigger.label().to_string());
        }
        if self.hotkey_menu.is_enabled() {
            parts.push(self.hotkey_menu.format_display());
        }
        if parts.is_empty() {
            "Use os atalhos configurados ou o ícone na bandeja".to_string()
        } else {
            parts.join(" ou ")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_argon_model_and_falls_back_cleanly() {
        assert!(!AVAILABLE_GEMINI_MODELS.contains(&"gemini-4-argon"));
        let mut cfg = AppConfig::default();
        cfg.gemini_model = "gemini-4-argon".to_string();
        assert_eq!(cfg.effective_model(), DEFAULT_GEMINI_MODEL);
    }
}
