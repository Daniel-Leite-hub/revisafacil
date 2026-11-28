use crate::http_win;
use regex::{Captures, Regex};
use serde::Deserialize;
use std::sync::OnceLock;
use windows::core::{HSTRING, PWSTR, w};
use windows::Win32::Foundation::RPC_E_CHANGED_MODE;
use windows::Win32::Globalization::{
    ISpellChecker, ISpellCheckerFactory, SpellCheckerFactory, CORRECTIVE_ACTION_DELETE,
    CORRECTIVE_ACTION_GET_SUGGESTIONS, CORRECTIVE_ACTION_REPLACE,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};

#[derive(Debug, Clone)]
pub struct OfflineResult {
    pub text: String,
    pub engine_name: String,
    pub corrections: usize,
    pub windows_spellcheck_used: bool,
}

/// Motor gramatical clássico 100% offline:
/// 1) Opcional: LanguageTool local (se configurado e ativo em localhost)
/// 2) Regras gramaticais clássicas PT-BR + ortografia de gafes comuns
/// 3) Windows Spell Checking API nativa (pt-BR) — zero dependências extras
/// 4) Tipografia e capitalização de frases
pub fn revise_offline(text: &str, languagetool_url: &str) -> OfflineResult {
    let lt_url = languagetool_url.trim();
    if !lt_url.is_empty() {
        if let Ok((revised, count)) = try_languagetool_local(text, lt_url) {
            return OfflineResult {
                text: revised,
                engine_name: "LanguageTool Local (Offline)".to_string(),
                corrections: count,
                windows_spellcheck_used: false,
            };
        }
    }

    let (after_rules, rule_fixes) = apply_ptbr_rules(text);
    let (after_spell, spell_fixes, win_used) = apply_windows_spellcheck_ptbr(&after_rules);
    let (final_text, typo_fixes) = apply_typography_and_caps(&after_spell);

    let engine_name = if win_used {
        "Motor Offline PT-BR (Regras + Windows Spell)".to_string()
    } else {
        "Motor Offline PT-BR (Regras Gramaticais)".to_string()
    };

    OfflineResult {
        text: final_text,
        engine_name,
        corrections: rule_fixes + spell_fixes + typo_fixes,
        windows_spellcheck_used: win_used,
    }
}

struct CompiledRule {
    regex: Regex,
    replacement: &'static str,
    preserve_case: bool,
}

fn ptbr_rules() -> &'static Vec<CompiledRule> {
    static RULES: OnceLock<Vec<CompiledRule>> = OnceLock::new();
    RULES.get_or_init(|| {
        let defs: &[(&str, &str, bool)] = &[
            // Concordâncias clássicas com "a gente"
            (r"(?i)\ba gente vamos\b", "a gente vai", true),
            (r"(?i)\ba gente fomos\b", "a gente foi", true),
            (r"(?i)\ba gente estamos\b", "a gente está", true),
            (r"(?i)\ba gente somos\b", "a gente é", true),
            (r"(?i)\ba gente temos\b", "a gente tem", true),
            (r"(?i)\ba gente podemos\b", "a gente pode", true),
            (r"(?i)\ba gente fizemos\b", "a gente fez", true),
            (r"(?i)\ba gente queremos\b", "a gente quer", true),
            (r"(?i)\ba gente precisamos\b", "a gente precisa", true),
            (r"(?i)\ba gente sabiamos\b", "a gente sabia", true),
            (r"(?i)\ba gente sabíamos\b", "a gente sabia", true),
            (r"(?i)\ba gente conseguimos\b", "a gente consegue", true),
            // "agente" usado como sujeito no lugar de "a gente"
            (r"(?i)\bagente (vai|pode|precisa|tem|está|esta|consegue|fez|quer|fica|combinou|conversa|fala)\b", "a gente $1", true),
            // "pra mim / para mim" + verbo no infinitivo -> "para eu"
            (
                r"(?i)\b(para|pra) mim (fazer|ver|ir|dizer|falar|mandar|enviar|saber|entender|ajudar|conseguir|ter|dar|ficar|resolver|olhar|confirmar|verificar|entregar|responder|revisar|ler|escrever|participar|entrar|sair|voltar|começar|comecar|terminar|usar|testar)\b",
                "para eu $2",
                true,
            ),
            // Verbo impessoal "fazer" indicando tempo decorrido
            (
                r"(?i)\bfazem (\d+|dois|duas|três|tres|quatro|cinco|seis|sete|oito|nove|dez|vários|varios|muitos|muitas|alguns|algumas|poucos|poucas) (anos|meses|dias|horas|semanas|minutos)\b",
                "faz $1 $2",
                true,
            ),
            (r"(?i)\bfazem (anos|meses|dias|horas|semanas)\b", "faz $1", true),
            // Verbo impessoal "haver" no sentido de existir
            (
                r"(?i)\bhaviam (\d+|muitas|muitos|várias|varias|vários|varios|algumas|alguns|poucas|poucos|dois|duas|três|tres|pessoas|problemas|erros|dúvidas|duvidas|questões|questoes)\b",
                "havia $1",
                true,
            ),
            (
                r"(?i)\bhouveram (problemas|erros|mudanças|mudancas|atrasos|alterações|alteracoes|dúvidas|duvidas|imprevistos|casos|situações|situacoes)\b",
                "houve $1",
                true,
            ),
            // Locuções e expressões clássicas
            (r"(?i)\bnada haver\b", "nada a ver", true),
            (r"(?i)\btudo haver\b", "tudo a ver", true),
            (r"(?i)\btem haver\b", "tem a ver", true),
            (r"(?i)\btêm haver\b", "têm a ver", true),
            (r"(?i)\bconcerteza\b", "com certeza", true),
            (r"(?i)\bderrepente\b", "de repente", true),
            (r"(?i)\bapartir\b", "a partir", true),
            (r"(?i)\bporisso\b", "por isso", true),
            (r"(?i)\bporfavor\b", "por favor", true),
            (r"(?i)\bcomigo mesmo\b", "comigo mesmo", false),
            (r"(?i)\bbem vindo\b", "bem-vindo", true),
            (r"(?i)\bbem vinda\b", "bem-vinda", true),
            (r"(?i)\bbem vindos\b", "bem-vindos", true),
            (r"(?i)\bbem vindas\b", "bem-vindas", true),
            (r"(?i)\bdia-a-dia\b", "dia a dia", true),
            (r"(?i)\bmeia (cansada|difícil|dificil|confusa|estranha|ocupada|corrida|atrasada|complicada)\b", "meio $1", true),
            // Erros lexicais muito comuns em PT-BR
            (r"(?i)\bmenas\b", "menos", true),
            (r"(?i)\bseje\b", "seja", true),
            (r"(?i)\besteje\b", "esteja", true),
            (r"(?i)\bsejem\b", "sejam", true),
            (r"(?i)\bestejem\b", "estejam", true),
            (r"(?i)\bprevilégio\b", "privilégio", true),
            (r"(?i)\bprevilegio\b", "privilégio", true),
            (r"(?i)\bbenificente\b", "beneficente", true),
            (r"(?i)\bprobrema\b", "problema", true),
            (r"(?i)\bpobrema\b", "problema", true),
            (r"(?i)\badivogado\b", "advogado", true),
            (r"(?i)\benvio em anexo\b", "envio em anexo", false),
            (r"(?i)\bimprimir\b", "imprimir", false),
            // Gafes comuns em chat/tech/trabalho
            (r"(?i)\bmause\b", "mouse", true),
            (r"(?i)\bclassrom\b", "Classroom", false),
            (r"(?i)\bclasroom\b", "Classroom", false),
            (r"(?i)\bwhatsap\b", "WhatsApp", false),
            (r"(?i)\bwatsapp\b", "WhatsApp", false),
            (r"(?i)\bwatzap\b", "WhatsApp", false),
            (r"(?i)\becolho\b", "escolho", true),
            (r"(?i)\becolha\b", "escolha", true),
            // Palavras frequentemente escritas sem acento (sem ambiguidade)
            (r"(?i)\bnao\b", "não", true),
            (r"(?i)\bvoce\b", "você", true),
            (r"(?i)\bvoces\b", "vocês", true),
            (r"(?i)\btambem\b", "também", true),
            (r"(?i)\bentao\b", "então", true),
            (r"(?i)\bporem\b", "porém", true),
            (r"(?i)\balem\b", "além", true),
            (r"(?i)\batraves\b", "através", true),
            (r"(?i)\bdisponivel\b", "disponível", true),
            (r"(?i)\bdisponiveis\b", "disponíveis", true),
            (r"(?i)\bpossivel\b", "possível", true),
            (r"(?i)\bimpossivel\b", "impossível", true),
            (r"(?i)\bhorario\b", "horário", true),
            (r"(?i)\bhorarios\b", "horários", true),
            (r"(?i)\breuniao\b", "reunião", true),
            (r"(?i)\breunioes\b", "reuniões", true),
            (r"(?i)\binformacao\b", "informação", true),
            (r"(?i)\binformacoes\b", "informações", true),
            (r"(?i)\batencao\b", "atenção", true),
            (r"(?i)\bduvida\b", "dúvida", true),
            (r"(?i)\bduvidas\b", "dúvidas", true),
            (r"(?i)\bproximo\b", "próximo", true),
            (r"(?i)\bproxima\b", "próxima", true),
            (r"(?i)\bproximos\b", "próximos", true),
            (r"(?i)\bproximas\b", "próximas", true),
            (r"(?i)\brevisao\b", "revisão", true),
            (r"(?i)\bcorrecao\b", "correção", true),
            (r"(?i)\bcorrecoes\b", "correções", true),
            (r"(?i)\bquestao\b", "questão", true),
            (r"(?i)\bquestoes\b", "questões", true),
            (r"(?i)\bsituacao\b", "situação", true),
            (r"(?i)\bsituacoes\b", "situações", true),
            (r"(?i)\bsolucao\b", "solução", true),
            (r"(?i)\bsolucoes\b", "soluções", true),
            (r"(?i)\batualizacao\b", "atualização", true),
            (r"(?i)\batualizacoes\b", "atualizações", true),
            (r"(?i)\bconfirmacao\b", "confirmação", true),
            (r"(?i)\bavaliacao\b", "avaliação", true),
            (r"(?i)\bcomunicacao\b", "comunicação", true),
            (r"(?i)\bapresentacao\b", "apresentação", true),
            (r"(?i)\bexplicacao\b", "explicação", true),
            (r"(?i)\bobservacao\b", "observação", true),
            (r"(?i)\bobservacoes\b", "observações", true),
            (r"(?i)\brelatorio\b", "relatório", true),
            (r"(?i)\brelatorios\b", "relatórios", true),
            (r"(?i)\bnecessario\b", "necessário", true),
            (r"(?i)\bnecessaria\b", "necessária", true),
            (r"(?i)\bnecessarios\b", "necessários", true),
            (r"(?i)\bnecessarias\b", "necessárias", true),
            (r"(?i)\bfacil\b", "fácil", true),
            (r"(?i)\bdificil\b", "difícil", true),
            (r"(?i)\brapido\b", "rápido", true),
            (r"(?i)\brapida\b", "rápida", true),
            (r"(?i)\butil\b", "útil", true),
            (r"(?i)\bultimo\b", "último", true),
            (r"(?i)\bultima\b", "última", true),
            (r"(?i)\bnumero\b", "número", true),
            (r"(?i)\bnumeros\b", "números", true),
            (r"(?i)\bcodigo\b", "código", true),
            (r"(?i)\bcodigos\b", "códigos", true),
            (r"(?i)\bpagina\b", "página", true),
            (r"(?i)\bpaginas\b", "páginas", true),
            (r"(?i)\bperiodo\b", "período", true),
            (r"(?i)\bconteudo\b", "conteúdo", true),
            (r"(?i)\bconteudos\b", "conteúdos", true),
            (r"(?i)\bvoce\b", "você", true),
            (r"(?i)\balguem\b", "alguém", true),
            (r"(?i)\bninguem\b", "ninguém", true),
            (r"(?i)\bja\b", "já", true),
            (r"(?i)\bate\b", "até", true),
            (r"(?i)\bso\b", "só", true),
            // Abreviações de chat em textos formais
            (r"(?i)\bvc\b", "você", true),
            (r"(?i)\bvcs\b", "vocês", true),
            (r"(?i)\btbm\b", "também", true),
            (r"(?i)\btb\b", "também", true),
            (r"(?i)\bobg\b", "obrigado", true),
            (r"(?i)\bpfv\b", "por favor", true),
            (r"(?i)\bpfvr\b", "por favor", true),
            (r"(?i)\bqnd\b", "quando", true),
            (r"(?i)\bqdo\b", "quando", true),
            (r"(?i)\bmsg\b", "mensagem", true),
            (r"(?i)\bmsgs\b", "mensagens", true),
            // "por que?" no final de frase -> "por quê?"
            (r"(?i)\bpor que([?!])", "por quê$1", true),
        ];

        defs.iter()
            .filter_map(|(pat, rep, keep_case)| {
                Regex::new(pat).ok().map(|regex| CompiledRule {
                    regex,
                    replacement: rep,
                    preserve_case: *keep_case,
                })
            })
            .collect()
    })
}

fn match_case(original: &str, replacement: &str) -> String {
    let letters: Vec<char> = original.chars().filter(|c| c.is_alphabetic()).collect();
    if !letters.is_empty() && letters.iter().all(|c| c.is_uppercase()) && letters.len() > 1 {
        return replacement.to_uppercase();
    }
    if let Some(first) = original.chars().next() {
        if first.is_uppercase() {
            let mut chars = replacement.chars();
            if let Some(rc) = chars.next() {
                return format!("{}{}", rc.to_uppercase(), chars.as_str());
            }
        }
    }
    replacement.to_string()
}

fn apply_ptbr_rules(input: &str) -> (String, usize) {
    let mut current = input.to_string();
    let mut changes = 0usize;

    for rule in ptbr_rules() {
        let mut rule_changed = false;
        let next = rule.regex.replace_all(&current, |caps: &Captures| {
            let full = caps.get(0).map(|m| m.as_str()).unwrap_or("");
            let mut expanded = String::new();
            caps.expand(rule.replacement, &mut expanded);
            let final_rep = if rule.preserve_case {
                match_case(full, &expanded)
            } else {
                expanded
            };
            if final_rep != full {
                rule_changed = true;
                changes += 1;
            }
            final_rep
        });
        if rule_changed {
            current = next.into_owned();
        }
    }

    (current, changes)
}

const PROTECTED_WORDS: &[&str] = &[
    "classroom", "whatsapp", "gmail", "outlook", "teams", "slack", "discord", "zoom", "meet",
    "drive", "docs", "sheets", "slides", "linkedin", "github", "gitlab", "jira", "trello",
    "notion", "figma", "canva", "telegram", "instagram", "youtube", "google", "microsoft",
    "windows", "macos", "linux", "android", "iphone", "ipad", "excel", "powerpoint", "word",
    "onedrive", "sharepoint", "chatgpt", "gemini", "claude", "mouse", "email", "link", "links",
    "login", "logout", "upload", "download", "feedback", "sprint", "deploy", "backup", "deadline",
    "briefing", "checklist", "dashboard", "design", "designer", "dev", "devs", "frontend",
    "backend", "fullstack", "online", "offline", "site", "sites", "software", "hardware",
    "startup", "status", "streaming", "template", "ticket", "tickets", "update", "webinar",
    "wifi", "workshop", "zap", "print", "prints", "bug", "bugs", "app", "apps", "chat", "chats",
    "call", "calls", "meeting", "ok", "prof", "profa", "revisafacil",
];

fn strip_pt_accents(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'a',
            'É' | 'È' | 'Ê' | 'Ë' => 'e',
            'Í' | 'Ì' | 'Î' | 'Ï' => 'i',
            'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'o',
            'Ú' | 'Ù' | 'Û' | 'Ü' => 'u',
            'Ç' => 'c',
            other => other.to_ascii_lowercase(),
        })
        .collect()
}

fn levenshtein(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let m = a_chars.len();
    let n = b_chars.len();
    let mut prev: Vec<usize> = (0..=n).collect();
    let mut curr = vec![0usize; n + 1];
    for i in 1..=m {
        curr[0] = i;
        for j in 1..=n {
            let cost = if a_chars[i - 1] == b_chars[j - 1] { 0 } else { 1 };
            curr[j] = (prev[j] + 1)
                .min(curr[j - 1] + 1)
                .min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[n]
}

/// Evita substituições absurdas do corretor ortográfico em nomes próprios ou estrangeirismos.
fn is_safe_spell_suggestion(original: &str, suggestion: &str, is_mid_sentence_capitalized: bool) -> bool {
    if suggestion.contains(' ') && !original.contains(' ') {
        return false;
    }
    let a = strip_pt_accents(original);
    let b = strip_pt_accents(suggestion);
    let dist = levenshtein(&a, &b);
    let len = a.chars().count();

    // Diferença apenas de acentuação (ex: "informacao" -> "informação") é sempre segura
    if dist == 0 {
        return true;
    }
    // Se for nome próprio capitalizado no meio da frase, não arriscar trocas lexicais
    if is_mid_sentence_capitalized {
        return false;
    }
    if len <= 4 {
        dist <= 1
    } else if len <= 8 {
        dist <= 2
    } else {
        dist <= 2
    }
}

fn is_skippable_token(word: &str, full_utf16: &[u16], start: usize, len: usize) -> bool {
    if word.is_empty() || word.chars().count() <= 1 {
        return true;
    }
    let lower = word.to_lowercase();
    if PROTECTED_WORDS.contains(&lower.as_str()) {
        return true;
    }
    // Ignora siglas curtas em maiúsculas (API, PDF, CPF, SQL, HTML, etc.)
    if word.chars().all(|c| c.is_uppercase() || c.is_ascii_digit()) && word.chars().count() <= 6 {
        return true;
    }
    // Ignora palavras com números ou símbolos típicos de código/URL/e-mail
    if word
        .chars()
        .any(|c| c.is_ascii_digit() || matches!(c, '@' | '/' | '\\' | '_' | ':'))
    {
        return true;
    }
    // Verifica contexto imediato para não alterar URLs, e-mails, @menções ou #hashtags
    if start > 0 {
        if let Some(prev) = char::from_u32(full_utf16[start - 1] as u32) {
            if matches!(prev, '@' | '#' | '/' | '.' | '_') {
                return true;
            }
        }
    }
    let end = start + len;
    if end < full_utf16.len() {
        if let Some(next) = char::from_u32(full_utf16[end] as u32) {
            if matches!(next, '@' | '/' | '_') {
                return true;
            }
        }
    }
    false
}

fn is_mid_sentence_capitalized(word: &str, full_utf16: &[u16], start: usize) -> bool {
    let starts_upper = word.chars().next().map(|c| c.is_uppercase()).unwrap_or(false);
    if !starts_upper || start == 0 {
        return false;
    }
    let mut i = start;
    while i > 0 {
        i -= 1;
        if let Some(ch) = char::from_u32(full_utf16[i] as u32) {
            if !ch.is_whitespace() {
                return !matches!(ch, '.' | '!' | '?' | '\n' | '\r' | ':' | ';');
            }
        }
    }
    false
}

/// Usa a Windows Spell Checking API nativa (`ISpellCheckerFactory`, pt-BR) via COM.
/// Zero arquivos externos, zero JVM, execução em poucos milissegundos.
fn apply_windows_spellcheck_ptbr(input: &str) -> (String, usize, bool) {
    if input.trim().is_empty() {
        return (input.to_string(), 0, false);
    }

    unsafe {
        let init_hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let should_uninit = init_hr.is_ok();
        if init_hr.is_err() && init_hr != RPC_E_CHANGED_MODE {
            return (input.to_string(), 0, false);
        }

        let result = run_com_spellcheck(input);

        if should_uninit {
            CoUninitialize();
        }

        result.unwrap_or_else(|| (input.to_string(), 0, false))
    }
}

unsafe fn run_com_spellcheck(input: &str) -> Option<(String, usize, bool)> {
    let factory: ISpellCheckerFactory =
        CoCreateInstance(&SpellCheckerFactory, None, CLSCTX_INPROC_SERVER).ok()?;

    let lang = w!("pt-BR");
    let supported = factory.IsSupported(lang).ok()?;
    if !supported.as_bool() {
        return None;
    }

    let checker: ISpellChecker = factory.CreateSpellChecker(lang).ok()?;
    let htext = HSTRING::from(input);
    let enum_errors = checker.Check(&htext).ok()?;

    let mut utf16: Vec<u16> = input.encode_utf16().collect();
    let mut edits: Vec<(usize, usize, Vec<u16>)> = Vec::new();

    loop {
        let mut maybe_err = None;
        let hr = enum_errors.Next(&mut maybe_err);
        if hr.is_err() || maybe_err.is_none() {
            break;
        }
        let err = maybe_err.unwrap();
        let start = err.StartIndex().unwrap_or(0) as usize;
        let len = err.Length().unwrap_or(0) as usize;
        if len == 0 || start + len > utf16.len() {
            continue;
        }

        let word = String::from_utf16_lossy(&utf16[start..start + len]);
        if is_skippable_token(&word, &utf16, start, len) {
            continue;
        }

        let action = match err.CorrectiveAction() {
            Ok(a) => a,
            Err(_) => continue,
        };

        let suggestion_opt: Option<String> = if action == CORRECTIVE_ACTION_REPLACE {
            err.Replacement().ok().and_then(|pwstr| {
                let s = pwstr_to_string_and_free(pwstr);
                if s.is_empty() { None } else { Some(s) }
            })
        } else if action == CORRECTIVE_ACTION_GET_SUGGESTIONS {
            let hword = HSTRING::from(word.as_str());
            checker.Suggest(&hword).ok().and_then(|enum_sugg| {
                let mut raw = [PWSTR::null(); 1];
                let mut fetched = 0u32;
                let hr = enum_sugg.Next(&mut raw, Some(&mut fetched));
                if hr.is_ok() && fetched > 0 && !raw[0].is_null() {
                    let s = pwstr_to_string_and_free(raw[0]);
                    if s.is_empty() { None } else { Some(s) }
                } else {
                    None
                }
            })
        } else if action == CORRECTIVE_ACTION_DELETE {
            // Palavra duplicada consecutiva (ex: "o o")
            Some(String::new())
        } else {
            None
        };

        if let Some(sugg) = suggestion_opt {
            if sugg.is_empty() && action == CORRECTIVE_ACTION_DELETE {
                edits.push((start, len, Vec::new()));
            } else {
                let mid_cap = is_mid_sentence_capitalized(&word, &utf16, start);
                if is_safe_spell_suggestion(&word, &sugg, mid_cap) {
                    let cased = match_case(&word, &sugg);
                    if cased != word {
                        edits.push((start, len, cased.encode_utf16().collect()));
                    }
                }
            }
        }
    }

    if edits.is_empty() {
        return Some((input.to_string(), 0, true));
    }

    // Ordena do fim para o começo para não invalidar índices UTF-16
    edits.sort_by(|a, b| b.0.cmp(&a.0));
    let mut applied = 0usize;
    let mut last_start = usize::MAX;
    for (start, len, rep) in edits {
        if start + len <= last_start && start + len <= utf16.len() {
            utf16.splice(start..start + len, rep);
            last_start = start;
            applied += 1;
        }
    }

    Some((String::from_utf16_lossy(&utf16), applied, true))
}

unsafe fn pwstr_to_string_and_free(ptr: PWSTR) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let s = ptr.to_string().unwrap_or_default();
    CoTaskMemFree(Some(ptr.0 as *const std::ffi::c_void));
    s
}

fn apply_typography_and_caps(input: &str) -> (String, usize) {
    static MULTI_SPACE: OnceLock<Regex> = OnceLock::new();
    static SPACE_BEFORE_PUNCT: OnceLock<Regex> = OnceLock::new();
    static MISSING_SPACE_AFTER_PUNCT: OnceLock<Regex> = OnceLock::new();

    let re_multi = MULTI_SPACE.get_or_init(|| Regex::new(r"[ \t]{2,}").unwrap());
    let re_before = SPACE_BEFORE_PUNCT.get_or_init(|| Regex::new(r"[ \t]+([,.;:!?])").unwrap());
    let re_after = MISSING_SPACE_AFTER_PUNCT
        .get_or_init(|| Regex::new(r"([,;!?])([A-Za-zÀ-ÿ])").unwrap());

    let mut fixes = 0usize;
    let mut s = input.to_string();

    let s1 = re_multi.replace_all(&s, " ");
    if s1 != s {
        fixes += 1;
        s = s1.into_owned();
    }

    let s2 = re_before.replace_all(&s, "$1");
    if s2 != s {
        fixes += 1;
        s = s2.into_owned();
    }

    let s3 = re_after.replace_all(&s, "$1 $2");
    if s3 != s {
        fixes += 1;
        s = s3.into_owned();
    }

    // Capitaliza início de cada linha/parágrafo e após . ! ? + espaço
    let mut out = String::with_capacity(s.len());
    let mut cap_next = true;
    let mut prev_was_sentence_end = false;

    for ch in s.chars() {
        if cap_next && ch.is_alphabetic() {
            if ch.is_lowercase() {
                for uc in ch.to_uppercase() {
                    out.push(uc);
                }
                fixes += 1;
            } else {
                out.push(ch);
            }
            cap_next = false;
            prev_was_sentence_end = false;
        } else {
            out.push(ch);
            if ch == '\n' {
                cap_next = true;
                prev_was_sentence_end = false;
            } else if matches!(ch, '.' | '!' | '?') {
                prev_was_sentence_end = true;
            } else if prev_was_sentence_end && ch.is_whitespace() {
                cap_next = true;
                prev_was_sentence_end = false;
            } else if !ch.is_whitespace() {
                prev_was_sentence_end = false;
                if ch.is_alphanumeric() {
                    cap_next = false;
                }
            }
        }
    }

    (out, fixes)
}

#[derive(Deserialize)]
struct LtResponse {
    #[serde(default)]
    matches: Vec<LtMatch>,
}

#[derive(Deserialize)]
struct LtMatch {
    offset: usize,
    length: usize,
    #[serde(default)]
    replacements: Vec<LtReplacement>,
}

#[derive(Deserialize)]
struct LtReplacement {
    value: String,
}

fn form_urlencode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn try_languagetool_local(text: &str, url: &str) -> Result<(String, usize), String> {
    let body = format!("language=pt-BR&text={}", form_urlencode(text));
    let headers = [("Content-Type", "application/x-www-form-urlencoded")];
    let resp = http_win::post(url, &headers, body.as_bytes(), 1200)
        .map_err(|e| format!("{e}"))?;
    if resp.status < 200 || resp.status >= 300 {
        return Err(format!("HTTP {}", resp.status));
    }
    let parsed: LtResponse =
        serde_json::from_str(&resp.body).map_err(|e| format!("JSON LT inválido: {e}"))?;

    // LanguageTool usa offsets em caracteres Unicode
    let mut chars: Vec<char> = text.chars().collect();
    let mut edits: Vec<(usize, usize, Vec<char>)> = parsed
        .matches
        .into_iter()
        .filter_map(|m| {
            let rep = m.replacements.first()?.value.clone();
            Some((m.offset, m.length, rep.chars().collect()))
        })
        .collect();

    edits.sort_by(|a, b| b.0.cmp(&a.0));
    let mut applied = 0usize;
    let mut last_start = usize::MAX;
    for (offset, length, rep) in edits {
        if offset + length <= last_start && offset + length <= chars.len() {
            chars.splice(offset..offset + length, rep);
            last_start = offset;
            applied += 1;
        }
    }
    Ok((chars.into_iter().collect(), applied))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_fixes_classic_ptbr_gafes_and_typos() {
        let raw = "a gente vamos enviar no classrom pra mim ver se nao tem duvida ,porfavor";
        let res = revise_offline(raw, "");
        assert!(res.text.contains("A gente vai"), "got: {}", res.text);
        assert!(res.text.contains("Classroom"), "got: {}", res.text);
        assert!(res.text.contains("para eu ver"), "got: {}", res.text);
        assert!(res.text.contains("não"), "got: {}", res.text);
        assert!(res.text.contains("dúvida, por favor"), "got: {}", res.text);
        assert!(res.corrections > 0);
    }

    #[test]
    fn offline_preserves_urls_and_acronyms() {
        let raw = "acesse https://exemplo.com/api e verifique o PDF da API";
        let res = revise_offline(raw, "");
        assert!(res.text.contains("https://exemplo.com/api"), "got: {}", res.text);
        assert!(res.text.contains("PDF"), "got: {}", res.text);
        assert!(res.text.contains("API"), "got: {}", res.text);
    }

    #[test]
    fn windows_native_ptbr_spellchecker_catches_general_typos() {
        let raw = "essa converssa esta exelente e muito importate";
        let res = revise_offline(raw, "");
        println!(
            "[offline] engine='{}' win_spell={} text='{}'",
            res.engine_name, res.windows_spellcheck_used, res.text
        );
        assert!(res.text.starts_with("Essa"), "got: {}", res.text);
        if res.windows_spellcheck_used {
            assert!(res.text.contains("conversa"), "got: {}", res.text);
            assert!(res.text.contains("excelente"), "got: {}", res.text);
            assert!(res.text.contains("importante"), "got: {}", res.text);
        }
    }

    #[test]
    fn offline_never_mangles_proper_nouns_or_brands() {
        let raw = "falei com o Daniel sobre o Classroom e o WhatsApp no Antigravity";
        let res = revise_offline(raw, "");
        assert!(res.text.contains("Daniel"), "got: {}", res.text);
        assert!(res.text.contains("Classroom"), "got: {}", res.text);
        assert!(res.text.contains("WhatsApp"), "got: {}", res.text);
        assert!(res.text.contains("Antigravity"), "got: {}", res.text);
    }
}
