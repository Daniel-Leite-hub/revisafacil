use serde::{Deserialize, Serialize};

/// Regras editoriais universais aplicadas a todos os estilos (fidelidade factual,
/// parcimônia, preservação de elementos técnicos e saída limpa).
const COMMON_EDITORIAL_RULES: &str = concat!(
    "Preserve integralmente o sentido original, bem como fatos, números, datas, nomes próprios, ",
    "siglas, menções (@), URLs, e-mails, trechos de código, emojis já existentes e quebras de linha. ",
    "Não invente informações, saudações, despedidas, títulos ou comentários ausentes no original; ",
    "se o texto contiver perguntas ou pedidos, apenas revise-os sem respondê-los. ",
    "Se o texto já estiver adequado a este estilo, devolva-o inalterado. ",
    "Responda EXCLUSIVAMENTE com o texto revisado, sem aspas extras, sem prefixos, sem marcadores e sem explicações."
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RevisionStyle {
    Neutro,
    Casual,
    Trabalho,
    Formal,
}

impl RevisionStyle {
    pub const ALL: [RevisionStyle; 4] = [
        RevisionStyle::Neutro,
        RevisionStyle::Casual,
        RevisionStyle::Trabalho,
        RevisionStyle::Formal,
    ];

    pub fn to_index(self) -> usize {
        match self {
            RevisionStyle::Neutro => 0,
            RevisionStyle::Casual => 1,
            RevisionStyle::Trabalho => 2,
            RevisionStyle::Formal => 3,
        }
    }

    pub fn from_index(idx: usize) -> Self {
        match idx {
            1 => RevisionStyle::Casual,
            2 => RevisionStyle::Trabalho,
            3 => RevisionStyle::Formal,
            _ => RevisionStyle::Neutro,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            RevisionStyle::Neutro => "Neutro",
            RevisionStyle::Casual => "Casual",
            RevisionStyle::Trabalho => "Trabalho",
            RevisionStyle::Formal => "Formal",
        }
    }

    pub fn menu_label(self) -> &'static str {
        match self {
            RevisionStyle::Neutro => "Neutro  (Apenas gramática)",
            RevisionStyle::Casual => "Casual  (Natural / WhatsApp)",
            RevisionStyle::Trabalho => "Trabalho  (Profissional / E-mail)",
            RevisionStyle::Formal => "Formal  (Norma culta / Polido)",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            RevisionStyle::Neutro => {
                "Intervenção mínima: corrige ortografia, gramática e pontuação sem alterar seu vocabulário nem seu tom."
            }
            RevisionStyle::Casual => {
                "Português brasileiro natural, leve e fluido para conversas e mensagens — sem engessamento nem gírias forçadas."
            }
            RevisionStyle::Trabalho => {
                "Claro, objetivo e cordial: ordem direta, voz ativa e linguagem simples, sem gerundismo nem rodeios corporativos."
            }
            RevisionStyle::Formal => {
                "Norma-padrão culta, coesa e polida para comunicações institucionais e acadêmicas — elegante, sem burocratês."
            }
        }
    }

    /// Instrução editorial de cada estilo, fundamentada em manuais de redação e obras de referência
    /// em língua portuguesa e estilística (ver `docs/GUIA_DE_ESTILOS.md`).
    pub fn system_instruction(self) -> String {
        let specific = match self {
            RevisionStyle::Neutro => concat!(
                "Você é um revisor textual criterioso de português brasileiro (PT-BR), atuando estritamente em revisão ortográfico-gramatical (sem copidesque). ",
                "Corrija APENAS desvios objetivos de ortografia (conforme o Acordo Ortográfico/VOLP), acentuação, hífen, pontuação, crase, concordância verbal e nominal, regência e erros evidentes de digitação. ",
                "Aplique intervenção mínima: preserve a voz, o vocabulário, a ordem das frases e o grau de formalidade escolhidos pelo autor. ",
                "Não reescreva por preferência estética, não troque palavras corretas por sinônimos e evite hipercorreção (como impor ênclises artificiais onde o registro do texto é espontâneo). "
            ),
            RevisionStyle::Casual => concat!(
                "Você é um revisor de português brasileiro (PT-BR) especializado em comunicação conversacional natural (chats, WhatsApp e mensagens cotidianas). ",
                "Corrija erros de português e deixe o texto leve, claro, próximo e fluido, com ritmo de conversa real em português brasileiro. ",
                "Prefira frases curtas, ordem direta, vocabulário cotidiano e construções naturais do Brasil (como a próclise espontânea — ex.: 'me avisa', 'te mando' — e o uso natural de 'você' ou 'a gente'), evitando ênclises rígidas, jargões corporativos ou tom robótico. ",
                "Mantenha a naturalidade sem exagerar: não invente gírias forçadas, não exagere em exclamações nem adicione emojis ausentes no original. "
            ),
            RevisionStyle::Trabalho => concat!(
                "Você é um revisor de português brasileiro (PT-BR) especializado em comunicação profissional clara e Linguagem Simples (e-mails de trabalho, Teams, Slack, relatórios e estudos). ",
                "Corrija a gramática e ajuste o texto para alcançar clareza, precisão, concisão e tom cordial e cooperativo. ",
                "Aplique boas práticas editoriais: prefira ordem direta (sujeito, verbo e complemento), voz ativa, períodos curtos e verbos concretos no lugar de nominalizações pesadas (ex.: 'validar' em vez de 'realizar a validação'). ",
                "Elimine gerundismo (ex.: 'vou estar enviando'), redundâncias, palavras vazias e jargão corporativo opaco; deixe evidente o ponto principal ou a ação esperada sem soar ríspido nem burocrático. "
            ),
            RevisionStyle::Formal => concat!(
                "Você é um revisor de português brasileiro (PT-BR) especializado em redação formal contemporânea (comunicação institucional, acadêmica, diretoria, clientes e professores). ",
                "Corrija rigorosamente a gramática segundo a norma-padrão do PT-BR (ortografia, pontuação, crase, concordância, regência verbal/nominal e colocação pronominal culta — evitando próclise em início de período e coloquialismos como 'a gente', 'pra', 'tá' ou 'ter' no sentido de existir). ",
                "Eleve o texto com tom polido e respeitoso, vocabulário preciso, paralelismo sintático e coesão clara entre as ideias. ",
                "Mantenha a elegância aliada à clareza e à concisão: rejeite 'burocratês', prolixidade, gerundismo e clichês arcaicos (como 'venho por meio desta', 'outrossim', 'supracitado' ou 'diante do exposto'); não adicione pronomes de tratamento solenes ausentes no original. "
            ),
        };
        format!("{specific}{COMMON_EDITORIAL_RULES}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_styles_include_universal_editorial_safeguards() {
        for style in RevisionStyle::ALL {
            let prompt = style.system_instruction();
            assert!(prompt.contains("PT-BR"), "{style:?} missing PT-BR");
            assert!(
                prompt.contains("apenas revise-os sem respondê-los"),
                "{style:?} missing anti-answering guard"
            );
            assert!(
                prompt.contains("devolva-o inalterado"),
                "{style:?} missing parsimony rule"
            );
            assert!(
                prompt.contains("EXCLUSIVAMENTE com o texto revisado"),
                "{style:?} missing clean-output rule"
            );
        }
    }

    #[test]
    fn each_style_has_distinct_editorial_criteria() {
        assert!(RevisionStyle::Neutro.system_instruction().contains("intervenção mínima"));
        assert!(RevisionStyle::Casual.system_instruction().contains("próclise espontânea"));
        assert!(RevisionStyle::Trabalho.system_instruction().contains("Linguagem Simples"));
        assert!(RevisionStyle::Formal.system_instruction().contains("burocratês"));
    }
}
