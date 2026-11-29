use crate::http_win;
use regex::{Captures, Regex};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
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
/// 1) Opcional: LanguageTool local (somente loopback HTTP ou HTTPS)
/// 2) Regras gramaticais PT-BR (expressões multi-palavra) + dicionário O(1) em passagem única
/// 3) Windows Spell Checking API nativa (pt-BR) — zero dependências extras
/// 4) Tipografia e capitalização de frases
pub fn revise_offline(text: &str, languagetool_url: &str) -> OfflineResult {
    let lt_url = languagetool_url.trim();
    if !lt_url.is_empty() && is_safe_languagetool_url(lt_url) {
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

/// Permite apenas `http://` em loopback (`localhost`, `127.0.0.1`, `[::1]`) ou `https://`,
/// evitando envio acidental de mensagens privadas em texto puro pela internet.
pub fn is_safe_languagetool_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    if lower.starts_with("https://") {
        return lower.len() > "https://".len();
    }
    if let Some(rest) = lower.strip_prefix("http://") {
        let authority = rest.split('/').next().unwrap_or("");
        return authority == "localhost"
            || authority.starts_with("localhost:")
            || authority == "127.0.0.1"
            || authority.starts_with("127.0.0.1:")
            || authority == "[::1]"
            || authority.starts_with("[::1]:");
    }
    false
}

struct CompiledRule {
    regex: Regex,
    replacement: &'static str,
    preserve_case: bool,
}

/// Apenas regras multi-palavra/contextuais ficam como Regex (~23 DFAs enxutos).
fn ptbr_phrase_rules() -> &'static Vec<CompiledRule> {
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
            (r"(?i)\ba gente sab[ií]amos\b", "a gente sabia", true),
            (r"(?i)\ba gente conseguimos\b", "a gente consegue", true),
            // "agente" usado como sujeito no lugar de "a gente"
            (
                r"(?i)\bagente (vai|pode|precisa|tem|está|esta|consegue|fez|quer|fica|combinou|conversa|fala)\b",
                "a gente $1",
                true,
            ),
            // "pra mim / para mim" + verbo no infinitivo -> "para eu"
            (
                r"(?i)\b(?:para|pra) mim (fazer|ver|ir|dizer|falar|mandar|enviar|saber|entender|ajudar|conseguir|ter|dar|ficar|resolver|olhar|confirmar|verificar|entregar|responder|revisar|ler|escrever|participar|entrar|sair|voltar|começar|comecar|terminar|usar|testar)\b",
                "para eu $1",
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
            // Locuções e expressões clássicas (Acordo Ortográfico / VOLP)
            (r"(?i)\b(nada|tudo|tem|têm) haver\b", "$1 a ver", true),
            (r"(?i)\bbem (vind[oa]s?)\b", "bem-$1", true),
            (r"(?i)\bdia-a-dia\b", "dia a dia", true),
            (r"(?i)\bmão-de-obra\b", "mão de obra", true),
            (r"(?i)\bfim-de-semana\b", "fim de semana", true),
            (r"(?i)\bponto-de-vista\b", "ponto de vista", true),
            // Crase estritamente proibida (antes de verbo, masc. e pronomes pessoais/indefinidos)
            (
                r"(?i)\bà (partir|respeito|prazo|pé|bordo|ela|ele|você|voce|vocês|voces|mim|todos|todas|qualquer|cada|ninguém|ninguem|alguém|alguem)\b",
                "a $1",
                true,
            ),
            // Pleonasmo temporal clássico ("há ... atrás")
            (
                r"(?i)\bhá (\d+|dois|duas|três|tres|quatro|cinco|seis|sete|oito|nove|dez|vários|varios|muitos|muitas|alguns|algumas|poucos|poucas) (anos|meses|dias|horas|semanas|minutos) atr[áa]s\b",
                "há $1 $2",
                true,
            ),
            (
                r"(?i)\bhá (anos|meses|dias|semanas|tempos) atr[áa]s\b",
                "há $1",
                true,
            ),
            (
                r"(?i)\bmeia (cansada|difícil|dificil|confusa|estranha|ocupada|corrida|atrasada|complicada)\b",
                "meio $1",
                true,
            ),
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

/// Dicionário O(1) para substituições de palavra única em uma única passagem (economiza ~100 Regex DFAs).
fn single_word_fixes() -> &'static HashMap<&'static str, (&'static str, bool)> {
    static MAP: OnceLock<HashMap<&'static str, (&'static str, bool)>> = OnceLock::new();
    MAP.get_or_init(|| {
        let pairs: &[(&str, &str, bool)] = &[
            // Junções indevidas
            ("concerteza", "com certeza", true),
            ("derrepente", "de repente", true),
            ("apartir", "a partir", true),
            ("porisso", "por isso", true),
            ("porfavor", "por favor", true),
            // Erros lexicais muito comuns em PT-BR
            ("menas", "menos", true),
            ("seje", "seja", true),
            ("esteje", "esteja", true),
            ("sejem", "sejam", true),
            ("estejem", "estejam", true),
            ("previlégio", "privilégio", true),
            ("previlegio", "privilégio", true),
            ("benificente", "beneficente", true),
            ("beneficiente", "beneficente", true),
            ("probrema", "problema", true),
            ("pobrema", "problema", true),
            ("adivogado", "advogado", true),
            ("atravez", "através", true),
            ("excessao", "exceção", true),
            ("excessão", "exceção", true),
            ("excecao", "exceção", true),
            ("excessoes", "exceções", true),
            ("excessões", "exceções", true),
            ("excecoes", "exceções", true),
            ("paralisacao", "paralisação", true),
            ("paralização", "paralisação", true),
            ("paralizacão", "paralisação", true),
            ("impecilho", "empecilho", true),
            ("empecilio", "empecilho", true),
            ("reinvindicar", "reivindicar", true),
            ("reinvidicar", "reivindicar", true),
            ("encomodar", "incomodar", true),
            ("analizar", "analisar", true),
            ("pesquizar", "pesquisar", true),
            // Gafes comuns em chat/tech/trabalho
            ("mause", "mouse", true),
            ("classrom", "Classroom", false),
            ("clasroom", "Classroom", false),
            ("whatsap", "WhatsApp", false),
            ("watsapp", "WhatsApp", false),
            ("watzap", "WhatsApp", false),
            ("ecolho", "escolho", true),
            ("ecolha", "escolha", true),
            // Palavras frequentemente escritas sem acento (sem ambiguidade)
            ("nao", "não", true),
            ("voce", "você", true),
            ("voces", "vocês", true),
            ("tambem", "também", true),
            ("entao", "então", true),
            ("porem", "porém", true),
            ("alem", "além", true),
            ("atraves", "através", true),
            ("disponivel", "disponível", true),
            ("disponiveis", "disponíveis", true),
            ("possivel", "possível", true),
            ("impossivel", "impossível", true),
            ("horario", "horário", true),
            ("horarios", "horários", true),
            ("reuniao", "reunião", true),
            ("reunioes", "reuniões", true),
            ("informacao", "informação", true),
            ("informacoes", "informações", true),
            ("atencao", "atenção", true),
            ("duvida", "dúvida", true),
            ("duvidas", "dúvidas", true),
            ("proximo", "próximo", true),
            ("proxima", "próxima", true),
            ("proximos", "próximos", true),
            ("proximas", "próximas", true),
            ("revisao", "revisão", true),
            ("correcao", "correção", true),
            ("correcoes", "correções", true),
            ("questao", "questão", true),
            ("questoes", "questões", true),
            ("situacao", "situação", true),
            ("situacoes", "situações", true),
            ("solucao", "solução", true),
            ("solucoes", "soluções", true),
            ("atualizacao", "atualização", true),
            ("atualizacoes", "atualizações", true),
            ("confirmacao", "confirmação", true),
            ("avaliacao", "avaliação", true),
            ("comunicacao", "comunicação", true),
            ("apresentacao", "apresentação", true),
            ("explicacao", "explicação", true),
            ("observacao", "observação", true),
            ("observacoes", "observações", true),
            ("relatorio", "relatório", true),
            ("relatorios", "relatórios", true),
            ("necessario", "necessário", true),
            ("necessaria", "necessária", true),
            ("necessarios", "necessários", true),
            ("necessarias", "necessárias", true),
            ("facil", "fácil", true),
            ("dificil", "difícil", true),
            ("rapido", "rápido", true),
            ("rapida", "rápida", true),
            ("util", "útil", true),
            ("ultimo", "último", true),
            ("ultima", "última", true),
            ("numero", "número", true),
            ("numeros", "números", true),
            ("codigo", "código", true),
            ("codigos", "códigos", true),
            ("pagina", "página", true),
            ("paginas", "páginas", true),
            ("periodo", "período", true),
            ("conteudo", "conteúdo", true),
            ("conteudos", "conteúdos", true),
            ("alguem", "alguém", true),
            ("ninguem", "ninguém", true),
            ("amanha", "amanhã", true),
            ("otimo", "ótimo", true),
            ("otima", "ótima", true),
            ("pessimo", "péssimo", true),
            ("pessima", "péssima", true),
            ("ja", "já", true),
            ("ate", "até", true),
            ("so", "só", true),
            // Abreviações de chat em textos formais
            ("vc", "você", true),
            ("vcs", "vocês", true),
            ("tbm", "também", true),
            ("tb", "também", true),
            ("obg", "obrigado", true),
            ("pfv", "por favor", true),
            ("pfvr", "por favor", true),
            ("qnd", "quando", true),
            ("qdo", "quando", true),
            ("msg", "mensagem", true),
            ("msgs", "mensagens", true),
        ];
        pairs.iter().map(|&(k, v, c)| (k, (v, c))).collect()
    })
}

fn word_tokenizer() -> &'static Regex {
    static WORD_RE: OnceLock<Regex> = OnceLock::new();
    WORD_RE.get_or_init(|| Regex::new(r"\b[A-Za-zÀ-ÿ]+\b").unwrap())
}

fn match_case(original: &str, replacement: &str) -> String {
    let mut alpha_count = 0usize;
    let mut all_upper = true;
    for c in original.chars() {
        if c.is_alphabetic() {
            alpha_count += 1;
            if !c.is_uppercase() {
                all_upper = false;
                break;
            }
        }
    }
    if alpha_count > 1 && all_upper {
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

    // 1. Regras multi-palavra (concordância e locuções)
    for rule in ptbr_phrase_rules() {
        if !rule.regex.is_match(&current) {
            continue;
        }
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

    // 2. Substituições de palavra única em passagem única O(1) por token
    let map = single_word_fixes();
    let mut word_changed = false;
    let next = word_tokenizer().replace_all(&current, |caps: &Captures| {
        let word = caps.get(0).map(|m| m.as_str()).unwrap_or("");
        let lower = word.to_lowercase();
        if let Some(&(rep, keep_case)) = map.get(lower.as_str()) {
            let final_rep = if keep_case {
                match_case(word, rep)
            } else {
                rep.to_string()
            };
            if final_rep != word {
                word_changed = true;
                changes += 1;
            }
            final_rep
        } else {
            word.to_string()
        }
    });
    if word_changed {
        current = next.into_owned();
    }

    (current, changes)
}

fn protected_words() -> &'static HashSet<&'static str> {
    static SET: OnceLock<HashSet<&'static str>> = OnceLock::new();
    SET.get_or_init(|| {
        [
            "classroom", "whatsapp", "gmail", "outlook", "teams", "slack", "discord", "zoom",
            "meet", "drive", "docs", "sheets", "slides", "linkedin", "github", "gitlab", "jira",
            "trello", "notion", "figma", "canva", "telegram", "instagram", "youtube", "google",
            "microsoft", "windows", "macos", "linux", "android", "iphone", "ipad", "excel",
            "powerpoint", "word", "onedrive", "sharepoint", "chatgpt", "gemini", "claude",
            "mouse", "email", "link", "links", "login", "logout", "upload", "download",
            "feedback", "sprint", "deploy", "backup", "deadline", "briefing", "checklist",
            "dashboard", "design", "designer", "dev", "devs", "frontend", "backend", "fullstack",
            "online", "offline", "site", "sites", "software", "hardware", "startup", "status",
            "streaming", "template", "ticket", "tickets", "update", "webinar", "wifi",
            "workshop", "zap", "print", "prints", "bug", "bugs", "app", "apps", "chat", "chats",
            "call", "calls", "meeting", "ok", "prof", "profa", "revisafacil",
        ]
        .into_iter()
        .collect()
    })
}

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
fn is_safe_spell_suggestion(
    original: &str,
    suggestion: &str,
    is_mid_sentence_capitalized: bool,
) -> bool {
    if suggestion.contains(' ') && !original.contains(' ') {
        return false;
    }
    let a = strip_pt_accents(original);
    let b = strip_pt_accents(suggestion);
    let dist = levenshtein(&a, &b);
    let len = a.chars().count();

    if dist == 0 {
        return true;
    }
    if is_mid_sentence_capitalized {
        return false;
    }
    if len <= 4 {
        dist <= 1
    } else {
        dist <= 2
    }
}

fn is_skippable_token(word: &str, full_utf16: &[u16], start: usize, len: usize) -> bool {
    let char_count = word.chars().count();
    if word.is_empty() || char_count <= 1 {
        return true;
    }
    let lower = word.to_lowercase();
    if protected_words().contains(lower.as_str()) {
        return true;
    }
    if word.chars().all(|c| c.is_uppercase() || c.is_ascii_digit()) && char_count <= 6 {
        return true;
    }
    if word
        .chars()
        .any(|c| c.is_ascii_digit() || matches!(c, '@' | '/' | '\\' | '_' | ':'))
    {
        return true;
    }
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

    if re_multi.is_match(&s) {
        s = re_multi.replace_all(&s, " ").into_owned();
        fixes += 1;
    }
    if re_before.is_match(&s) {
        s = re_before.replace_all(&s, "$1").into_owned();
        fixes += 1;
    }
    if re_after.is_match(&s) {
        s = re_after.replace_all(&s, "$1 $2").into_owned();
        fixes += 1;
    }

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

    #[test]
    fn languagetool_url_blocks_unencrypted_remote_http() {
        assert!(is_safe_languagetool_url("http://localhost:8081/v2/check"));
        assert!(is_safe_languagetool_url("http://127.0.0.1:8081/v2/check"));
        assert!(is_safe_languagetool_url("http://[::1]:8081/v2/check"));
        assert!(is_safe_languagetool_url("https://meu-servidor.exemplo.com/v2/check"));
        assert!(!is_safe_languagetool_url("http://exemplo.com/v2/check"));
        assert!(!is_safe_languagetool_url("file:///C:/Windows/win.ini"));
    }

    #[test]
    fn offline_fixes_volp_crase_and_temporal_pleonasm_safely() {
        let raw = "À partir de amanha, há 2 anos atrás, tivemos excessao na mão-de-obra no fim-de-semana; fico à disposição quanto à peça.";
        let res = revise_offline(raw, "");
        assert!(res.text.starts_with("A partir de amanhã"), "got: {}", res.text);
        assert!(res.text.contains("há 2 anos,"), "got: {}", res.text);
        assert!(res.text.contains("exceção"), "got: {}", res.text);
        assert!(res.text.contains("mão de obra"), "got: {}", res.text);
        assert!(res.text.contains("fim de semana"), "got: {}", res.text);
        assert!(res.text.contains("à disposição"), "got: {}", res.text);
        assert!(res.text.contains("à peça"), "got: {}", res.text);
    }
}
