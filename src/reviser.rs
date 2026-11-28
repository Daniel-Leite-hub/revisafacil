use crate::config::AppConfig;
use crate::gemini::{self, GeminiError};
use crate::offline;
use crate::styles::RevisionStyle;
use std::time::Instant;

#[derive(Debug, Clone)]
pub enum EngineUsed {
    Gemini { model: String },
    Offline { engine_name: String, corrections: usize },
}

impl EngineUsed {
    pub fn display_label(&self) -> String {
        match self {
            EngineUsed::Gemini { model } => format!("IA Online ({model})"),
            EngineUsed::Offline {
                engine_name,
                corrections,
            } => {
                if *corrections == 0 {
                    format!("{engine_name} • sem alterações")
                } else if *corrections == 1 {
                    format!("{engine_name} • 1 ajuste")
                } else {
                    format!("{engine_name} • {corrections} ajustes")
                }
            }
        }
    }

    pub fn is_offline(&self) -> bool {
        matches!(self, EngineUsed::Offline { .. })
    }
}

#[derive(Debug, Clone)]
pub struct RevisionResult {
    pub original: String,
    pub revised: String,
    pub style: RevisionStyle,
    pub engine: EngineUsed,
    pub fallback_notice: Option<String>,
    pub elapsed_ms: u64,
}

/// Orquestra a revisão híbrida:
/// - Tenta Gemini API quando online, `offline_only == false`, `force_offline == false` e há API key.
/// - Cai automaticamente para o Motor Gramatical Clássico Offline quando não houver internet,
///   chave configurada ou erro temporário na API.
pub fn revise(
    text: &str,
    style: RevisionStyle,
    cfg: &AppConfig,
    force_offline: bool,
) -> RevisionResult {
    let started = Instant::now();

    if force_offline || cfg.offline_only {
        let off = offline::revise_offline(text, &cfg.languagetool_url);
        let notice = if style != RevisionStyle::Neutro {
            Some(
                "Modo Offline ativo: correção gramatical neutra aplicada (mudança de tom requer IA online)."
                    .to_string(),
            )
        } else {
            None
        };
        return RevisionResult {
            original: text.to_string(),
            revised: off.text,
            style,
            engine: EngineUsed::Offline {
                engine_name: off.engine_name,
                corrections: off.corrections,
            },
            fallback_notice: notice,
            elapsed_ms: started.elapsed().as_millis() as u64,
        };
    }

    let api_key = match cfg.effective_api_key() {
        Some(k) => k,
        None => {
            let off = offline::revise_offline(text, &cfg.languagetool_url);
            return RevisionResult {
                original: text.to_string(),
                revised: off.text,
                style,
                engine: EngineUsed::Offline {
                    engine_name: off.engine_name,
                    corrections: off.corrections,
                },
                fallback_notice: Some(
                    "Sem API Key Gemini configurada — revisão feita pelo Motor Offline. Configure sua chave na bandeja para habilitar IA e estilos."
                        .to_string(),
                ),
                elapsed_ms: started.elapsed().as_millis() as u64,
            };
        }
    };

    let model = cfg.effective_model().to_string();
    match gemini::revise_with_gemini(text, style, &api_key, &model, cfg.api_timeout_secs) {
        Ok(revised) => RevisionResult {
            original: text.to_string(),
            revised,
            style,
            engine: EngineUsed::Gemini { model },
            fallback_notice: None,
            elapsed_ms: started.elapsed().as_millis() as u64,
        },
        Err(err) => {
            let off = offline::revise_offline(text, &cfg.languagetool_url);
            let reason = match err {
                GeminiError::Network(_) => {
                    "Sem acesso à internet — fallback automático para o Motor Gramatical Offline."
                        .to_string()
                }
                GeminiError::Api { status: 401 | 403, .. } => {
                    "Chave Gemini inválida/sem permissão — usando Motor Gramatical Offline."
                        .to_string()
                }
                GeminiError::Api { status: 429, .. } => {
                    "Limite da API Gemini atingido — usando Motor Gramatical Offline.".to_string()
                }
                other => format!("Falha na IA ({other}) — usando Motor Gramatical Offline."),
            };
            RevisionResult {
                original: text.to_string(),
                revised: off.text,
                style,
                engine: EngineUsed::Offline {
                    engine_name: off.engine_name,
                    corrections: off.corrections,
                },
                fallback_notice: Some(reason),
                elapsed_ms: started.elapsed().as_millis() as u64,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hybrid_falls_back_to_offline_when_forced_or_offline_only() {
        let mut cfg = AppConfig::default();
        cfg.offline_only = true;
        let res = revise(
            "a gente vamos enviar a informacao amanha",
            RevisionStyle::Formal,
            &cfg,
            false,
        );
        assert!(res.engine.is_offline());
        assert!(res.fallback_notice.is_some());
        assert!(res.revised.contains("A gente vai"), "got: {}", res.revised);
        assert!(res.revised.contains("informação"), "got: {}", res.revised);
    }
}
