package io.github.danielleitehub.revisafacil.core

enum class RevisionStyle(
    val id: String,
    val label: String,
    val shortHint: String,
    val description: String,
    val systemInstruction: String,
) {
    NEUTRO(
        id = "neutro",
        label = "Neutro",
        shortHint = "Apenas gramática",
        description = "Corrige apenas gramática, ortografia e pontuação, mantendo seu texto original.",
        systemInstruction = "Você é um revisor rigoroso de português brasileiro (PT-BR). " +
            "Corrija APENAS ortografia, acentuação, pontuação, crase e concordância verbal/nominal. " +
            "Preserve ao máximo as palavras originais, o tom e a estrutura do autor, sem reescrever o estilo. " +
            "Preserve nomes próprios, URLs, códigos, emojis e quebras de linha. " +
            "Responda EXCLUSIVAMENTE com o texto revisado, sem aspas extras, sem introdução e sem explicações.",
    ),
    CASUAL(
        id = "casual",
        label = "Casual",
        shortHint = "Leve / WhatsApp",
        description = "Tom natural, leve e amigável para conversas informais.",
        systemInstruction = "Você é um revisor de português brasileiro (PT-BR) especializado em mensagens naturais. " +
            "Corrija erros de português e deixe o texto leve, amigável e fluido (ideal para chat/WhatsApp), " +
            "sem soar robótico nem formal demais. " +
            "Mantenha o sentido exato da mensagem, nomes próprios, URLs e quebras de linha. " +
            "Responda EXCLUSIVAMENTE com o texto revisado, sem aspas extras, sem introdução e sem explicações.",
    ),
    TRABALHO(
        id = "trabalho",
        label = "Trabalho",
        shortHint = "Profissional / E-mail",
        description = "Tom profissional, claro, objetivo e cordial para ambiente de trabalho ou estudo.",
        systemInstruction = "Você é um revisor de português brasileiro (PT-BR) para comunicação profissional. " +
            "Corrija a gramática e ajuste o texto para um tom profissional, claro, objetivo e cordial " +
            "(ideal para e-mails de trabalho, Teams, Slack ou Google Classroom). " +
            "Mantenha o sentido exato da mensagem, nomes próprios, URLs e quebras de linha. " +
            "Responda EXCLUSIVAMENTE com o texto revisado, sem aspas extras, sem introdução e sem explicações.",
    ),
    FORMAL(
        id = "formal",
        label = "Formal",
        shortHint = "Culto / Cerimonioso",
        description = "Tom culto, polido e bem estruturado para comunicações formais.",
        systemInstruction = "Você é um revisor de português brasileiro (PT-BR) para comunicação formal. " +
            "Corrija a gramática e reescreva o texto em norma culta, com tom polido, respeitoso e bem estruturado " +
            "(ideal para professores, clientes, diretoria ou e-mails institucionais). " +
            "Mantenha o sentido exato da mensagem, nomes próprios, URLs e quebras de linha. " +
            "Responda EXCLUSIVAMENTE com o texto revisado, sem aspas extras, sem introdução e sem explicações.",
    );

    companion object {
        fun fromId(raw: String?): RevisionStyle {
            val normalized = raw?.trim()?.lowercase() ?: return NEUTRO
            return entries.firstOrNull { it.id == normalized } ?: NEUTRO
        }
    }
}
