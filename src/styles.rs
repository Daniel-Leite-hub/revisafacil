use serde::{Deserialize, Serialize};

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
            RevisionStyle::Casual => "Casual  (Leve / WhatsApp)",
            RevisionStyle::Trabalho => "Trabalho  (Profissional / E-mail)",
            RevisionStyle::Formal => "Formal  (Culto / Cerimonioso)",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            RevisionStyle::Neutro => "Corrige apenas gramática, ortografia e pontuação, mantendo seu texto original.",
            RevisionStyle::Casual => "Tom natural, leve e amigável para conversas informais.",
            RevisionStyle::Trabalho => "Tom profissional, claro, objetivo e cordial para ambiente de trabalho ou estudo.",
            RevisionStyle::Formal => "Tom culto, polido e bem estruturado para comunicações formais.",
        }
    }

    pub fn system_instruction(self) -> &'static str {
        match self {
            RevisionStyle::Neutro => concat!(
                "Você é um revisor rigoroso de português brasileiro (PT-BR). ",
                "Corrija APENAS ortografia, acentuação, pontuação, crase e concordância verbal/nominal. ",
                "Preserve ao máximo as palavras originais, o tom e a estrutura do autor, sem reescrever o estilo. ",
                "Preserve nomes próprios, URLs, códigos, emojis e quebras de linha. ",
                "Responda EXCLUSIVAMENTE com o texto revisado, sem aspas extras, sem introdução e sem explicações."
            ),
            RevisionStyle::Casual => concat!(
                "Você é um revisor de português brasileiro (PT-BR) especializado em mensagens naturais. ",
                "Corrija erros de português e deixe o texto leve, amigável e fluido (ideal para chat/WhatsApp), ",
                "sem soar robótico nem formal demais. ",
                "Mantenha o sentido exato da mensagem, nomes próprios, URLs e quebras de linha. ",
                "Responda EXCLUSIVAMENTE com o texto revisado, sem aspas extras, sem introdução e sem explicações."
            ),
            RevisionStyle::Trabalho => concat!(
                "Você é um revisor de português brasileiro (PT-BR) para comunicação profissional. ",
                "Corrija a gramática e ajuste o texto para um tom profissional, claro, objetivo e cordial ",
                "(ideal para e-mails de trabalho, Teams, Slack ou Google Classroom). ",
                "Mantenha o sentido exato da mensagem, nomes próprios, URLs e quebras de linha. ",
                "Responda EXCLUSIVAMENTE com o texto revisado, sem aspas extras, sem introdução e sem explicações."
            ),
            RevisionStyle::Formal => concat!(
                "Você é um revisor de português brasileiro (PT-BR) para comunicação formal. ",
                "Corrija a gramática e reescreva o texto em norma culta, com tom polido, respeitoso e bem estruturado ",
                "(ideal para professores, clientes, diretoria ou e-mails institucionais). ",
                "Mantenha o sentido exato da mensagem, nomes próprios, URLs e quebras de linha. ",
                "Responda EXCLUSIVAMENTE com o texto revisado, sem aspas extras, sem introdução e sem explicações."
            ),
        }
    }
}
