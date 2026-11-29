use crate::crypto;
use crate::hotkey::{HotkeySpec, MouseTrigger};
use crate::styles::RevisionStyle;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs;
use std::path::PathBuf;

pub const DEFAULT_GEMINI_MODEL: &str = "gemini-3.5-flash-lite";
pub const AVAILABLE_GEMINI_MODELS: &[&str] = &[
    "gemini-3.5-flash-lite",
    "gemini-4-hydrogen",
];

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    /// Google Gemini API Key (em memória em texto puro; salva em disco criptografada via Windows DPAPI).
    pub gemini_api_key: String,
    /// Modelo Gemini na Interactions API (v1)
    pub gemini_model: String,
    /// Estilo pré-selecionado usado na aplicação direta e como padrão nas revisões rápidas
    pub default_style: RevisionStyle,
    /// Se true, aplica a revisão diretamente ao chamar o programa (sem menu nem janela de prévia)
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

/// Implementação manual de `Debug` para nunca vazar `gemini_api_key` em logs ou panics.
impl fmt::Debug for AppConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppConfig")
            .field(
                "gemini_api_key",
                &if self.gemini_api_key.is_empty() {
                    "(vazio)"
                } else {
                    "[REDACTED]"
                },
            )
            .field("gemini_model", &self.gemini_model)
            .field("default_style", &self.default_style)
            .field("auto_replace", &self.auto_replace)
            .field("start_with_windows", &self.start_with_windows)
            .field("offline_only", &self.offline_only)
            .field("mouse_trigger", &self.mouse_trigger)
            .field("hotkey_menu", &self.hotkey_menu)
            .field("languagetool_url", &self.languagetool_url)
            .field("api_timeout_secs", &self.api_timeout_secs)
            .finish()
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            gemini_api_key: String::new(),
            gemini_model: DEFAULT_GEMINI_MODEL.to_string(),
            default_style: RevisionStyle::Neutro,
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
                let mut needs_resave = false;

                // Descriptografa a API Key protegida com DPAPI (e migra chaves antigas em texto puro)
                let (plain_key, was_legacy_plain) = crypto::unprotect_secret(&cfg.gemini_api_key);
                cfg.gemini_api_key = plain_key;
                if was_legacy_plain {
                    needs_resave = true;
                }

                // Migra caso um config.json antigo apontasse para o modelo removido gemini-4-argon
                if cfg.gemini_model.trim().eq_ignore_ascii_case("gemini-4-argon") {
                    cfg.gemini_model = DEFAULT_GEMINI_MODEL.to_string();
                    needs_resave = true;
                }

                if needs_resave {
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

        // Clona para proteger a API Key com Windows DPAPI antes de gravar no disco
        let mut to_store = self.clone();
        to_store.gemini_api_key = crypto::protect_secret(&self.gemini_api_key)
            .unwrap_or_else(|_| String::new());

        let json = serde_json::to_string_pretty(&to_store)
            .map_err(|e| format!("Falha ao serializar configuração: {e}"))?;

        // Escrita atômica via arquivo temporário na mesma pasta para evitar corrupção
        let tmp_path = path.with_extension("json.tmp");
        fs::write(&tmp_path, json)
            .map_err(|e| format!("Falha ao gravar arquivo temporário: {e}"))?;
        if let Err(_) = fs::rename(&tmp_path, &path) {
            let _ = fs::copy(&tmp_path, &path)
                .map_err(|e| format!("Falha ao atualizar config.json: {e}"))?;
            let _ = fs::remove_file(&tmp_path);
        }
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

    #[test]
    fn debug_redacts_api_key() {
        let mut cfg = AppConfig::default();
        cfg.gemini_api_key = "AIzaSecretValueShouldNeverAppear".to_string();
        let dbg = format!("{cfg:?}");
        assert!(!dbg.contains("AIzaSecretValueShouldNeverAppear"));
        assert!(dbg.contains("[REDACTED]"));
    }

    #[test]
    fn legacy_config_defaults_style_to_neutro_and_roundtrips() {
        let parsed: AppConfig = serde_json::from_str(r#"{"auto_replace":true}"#).unwrap();
        assert!(parsed.auto_replace);
        assert_eq!(parsed.default_style, RevisionStyle::Neutro);

        let mut custom = AppConfig::default();
        custom.default_style = RevisionStyle::Formal;
        custom.auto_replace = true;
        let json = serde_json::to_string(&custom).unwrap();
        let back: AppConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(back.default_style, RevisionStyle::Formal);
        assert!(back.auto_replace);
    }
}
