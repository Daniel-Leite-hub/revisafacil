package io.github.danielleitehub.revisafacil.core

data class AppSettings(
    val geminiApiKey: String = "",
    val geminiModel: String = DEFAULT_GEMINI_MODEL,
    val defaultStyle: RevisionStyle = RevisionStyle.NEUTRO,
    val autoReplace: Boolean = false,
    val offlineOnly: Boolean = false,
    val languageToolUrl: String = "",
    val apiTimeoutSeconds: Int = 15,
) {
    fun effectiveModel(): String {
        val trimmed = geminiModel.trim()
        return if (trimmed in AVAILABLE_GEMINI_MODELS) trimmed else DEFAULT_GEMINI_MODEL
    }

    fun effectiveApiKey(): String? {
        return geminiApiKey.trim().takeIf { it.isNotEmpty() }
    }

    /** Nunca expõe a chave API em logs ou dumps de depuração. */
    override fun toString(): String {
        val redactedKey = if (geminiApiKey.isBlank()) "<empty>" else "[REDACTED]"
        return "AppSettings(geminiApiKey=$redactedKey, geminiModel=$geminiModel, " +
            "defaultStyle=$defaultStyle, autoReplace=$autoReplace, offlineOnly=$offlineOnly, " +
            "languageToolUrl=$languageToolUrl, apiTimeoutSeconds=$apiTimeoutSeconds)"
    }

    companion object {
        const val DEFAULT_GEMINI_MODEL = "gemini-3.5-flash-lite"
        val AVAILABLE_GEMINI_MODELS: List<String> = listOf(
            "gemini-3.5-flash-lite",
            "gemini-4-hydrogen",
        )
        const val AI_STUDIO_KEY_URL = "https://aistudio.google.com/apikey"
    }
}
