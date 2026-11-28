use crate::http_win::{self, HttpError};
use crate::styles::RevisionStyle;
use serde::{Deserialize, Serialize};

const GEMINI_INTERACTIONS_URL: &str = "https://generativelanguage.googleapis.com/v1/interactions";
const API_REVISION: &str = "2026-05-20";

#[derive(Debug)]
pub enum GeminiError {
    Network(String),
    Api { status: u16, message: String },
    Parse(String),
}

impl std::fmt::Display for GeminiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GeminiError::Network(msg) => write!(f, "{msg}"),
            GeminiError::Api { status, message } => {
                write!(f, "Gemini API HTTP {status}: {message}")
            }
            GeminiError::Parse(msg) => write!(f, "Resposta inesperada da API: {msg}"),
        }
    }
}

#[derive(Serialize)]
struct InteractionRequest<'a> {
    model: &'a str,
    input: &'a str,
    system_instruction: &'a str,
    store: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    generation_config: Option<GenerationConfig<'a>>,
}

#[derive(Serialize)]
struct GenerationConfig<'a> {
    thinking_level: &'a str,
}

#[derive(Deserialize)]
struct InteractionResponse {
    #[serde(default)]
    steps: Vec<InteractionStep>,
    #[serde(default)]
    error: Option<ApiErrorBody>,
}

#[derive(Deserialize)]
struct InteractionStep {
    #[serde(rename = "type", default)]
    step_type: String,
    #[serde(default)]
    content: Vec<ContentBlock>,
}

#[derive(Deserialize)]
struct ContentBlock {
    #[serde(rename = "type", default)]
    block_type: String,
    #[serde(default)]
    text: Option<String>,
}

#[derive(Deserialize)]
struct ApiErrorEnvelope {
    error: Option<ApiErrorBody>,
}

#[derive(Deserialize)]
struct ApiErrorBody {
    message: Option<String>,
}

fn thinking_level_for_model(model: &str) -> Option<&'static str> {
    let lower = model.to_ascii_lowercase();
    if lower.starts_with("gemini-3.5-flash-lite") || lower.starts_with("gemini-3.1-flash-lite") {
        Some("minimal")
    } else if lower.starts_with("gemini-4-") {
        Some("low")
    } else {
        None
    }
}

pub fn revise_with_gemini(
    text: &str,
    style: RevisionStyle,
    api_key: &str,
    model: &str,
    timeout_secs: u32,
) -> Result<String, GeminiError> {
    let gen_cfg = thinking_level_for_model(model).map(|lvl| GenerationConfig {
        thinking_level: lvl,
    });

    let payload = InteractionRequest {
        model,
        input: text,
        system_instruction: style.system_instruction(),
        store: false,
        generation_config: gen_cfg,
    };

    let body = serde_json::to_vec(&payload)
        .map_err(|e| GeminiError::Parse(format!("Erro ao montar JSON: {e}")))?;

    let headers = [
        ("Content-Type", "application/json"),
        ("x-goog-api-key", api_key),
        ("Api-Revision", API_REVISION),
    ];

    let timeout_ms = (timeout_secs.clamp(3, 60) * 1000) as i32;
    let resp = http_win::post(GEMINI_INTERACTIONS_URL, &headers, &body, timeout_ms).map_err(
        |err| match err {
            HttpError::Network(msg) | HttpError::InvalidUrl(msg) => GeminiError::Network(msg),
        },
    )?;

    if resp.status < 200 || resp.status >= 300 {
        let detail = serde_json::from_str::<ApiErrorEnvelope>(&resp.body)
            .ok()
            .and_then(|e| e.error)
            .and_then(|e| e.message)
            .unwrap_or_else(|| {
                let snippet: String = resp.body.chars().take(180).collect();
                if snippet.is_empty() {
                    "Sem detalhes".to_string()
                } else {
                    snippet
                }
            });
        return Err(GeminiError::Api {
            status: resp.status,
            message: detail,
        });
    }

    let parsed: InteractionResponse = serde_json::from_str(&resp.body)
        .map_err(|e| GeminiError::Parse(format!("JSON inválido: {e}")))?;

    if let Some(err) = parsed.error {
        return Err(GeminiError::Api {
            status: resp.status,
            message: err.message.unwrap_or_else(|| "Erro retornado pela API".into()),
        });
    }

    let output = extract_output_text(&parsed.steps)
        .ok_or_else(|| GeminiError::Parse("Nenhum texto em model_output".to_string()))?;

    Ok(clean_model_reply(text, &output))
}

/// Segue a semântica oficial do helper `output_text`: concatena os blocos de texto
/// da última sequência contígua de steps `model_output`.
fn extract_output_text(steps: &[InteractionStep]) -> Option<String> {
    let last_model_idx = steps.iter().rposition(|s| s.step_type == "model_output")?;
    let mut start_idx = last_model_idx;
    while start_idx > 0 && steps[start_idx - 1].step_type == "model_output" {
        start_idx -= 1;
    }

    let mut out = String::new();
    for step in &steps[start_idx..=last_model_idx] {
        for block in &step.content {
            if block.block_type == "text" {
                if let Some(t) = &block.text {
                    out.push_str(t);
                }
            }
        }
    }

    let trimmed = out.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Remove aspas acidentais envolvendo a resposta inteira caso o texto original não tivesse aspas.
fn clean_model_reply(original: &str, reply: &str) -> String {
    let orig = original.trim();
    let rep = reply.trim();
    if rep.len() >= 2
        && ((rep.starts_with('"') && rep.ends_with('"') && !orig.starts_with('"'))
            || (rep.starts_with('“') && rep.ends_with('”') && !orig.starts_with('“')))
    {
        let mut chars = rep.chars();
        chars.next();
        chars.next_back();
        return chars.as_str().trim().to_string();
    }
    rep.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_trailing_model_output() {
        let json = r#"{
            "id": "v1_test",
            "status": "completed",
            "steps": [
                {"type": "thought", "summary": "Pensando..."},
                {"type": "model_output", "content": [{"type": "text", "text": "Olá, tudo bem?"}]}
            ]
        }"#;
        let parsed: InteractionResponse = serde_json::from_str(json).unwrap();
        assert_eq!(
            extract_output_text(&parsed.steps).as_deref(),
            Some("Olá, tudo bem?")
        );
    }

    #[test]
    fn thinking_level_matches_model_generation() {
        assert_eq!(thinking_level_for_model("gemini-3.5-flash-lite"), Some("minimal"));
        assert_eq!(thinking_level_for_model("gemini-4-hydrogen"), Some("low"));
    }

    #[test]
    fn cleans_accidental_quotes() {
        assert_eq!(clean_model_reply("oi tudo bem", "\"Oi, tudo bem?\""), "Oi, tudo bem?");
        assert_eq!(clean_model_reply("\"oi\"", "\"Oi.\""), "\"Oi.\"");
    }
}
