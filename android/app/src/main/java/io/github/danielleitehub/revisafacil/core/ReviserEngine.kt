package io.github.danielleitehub.revisafacil.core

sealed class EngineUsed {
    data class Gemini(val model: String) : EngineUsed()
    data class Offline(val engineName: String, val corrections: Int) : EngineUsed()

    val isOffline: Boolean get() = this is Offline

    fun displayLabel(): String = when (this) {
        is Gemini -> "IA Online ($model)"
        is Offline -> when (corrections) {
            0 -> "$engineName • sem alterações"
            1 -> "$engineName • 1 ajuste"
            else -> "$engineName • $corrections ajustes"
        }
    }
}

data class RevisionResult(
    val original: String,
    val revised: String,
    val style: RevisionStyle,
    val engine: EngineUsed,
    val fallbackNotice: String?,
    val elapsedMs: Long,
)

/**
 * Orquestra a revisão híbrida:
 * - Tenta Gemini Interactions API quando online, `offlineOnly == false` e há API key.
 * - Cai automaticamente para o Motor Gramatical Offline PT-BR quando não há internet,
 *   chave configurada ou ocorre erro temporário na API.
 */
object ReviserEngine {
    fun revise(
        text: String,
        style: RevisionStyle,
        settings: AppSettings,
        forceOffline: Boolean = false,
        dictionary: PtBrDictionary? = null,
        httpPost: HttpPostFn = HttpClient::post,
        nowMs: () -> Long = { System.currentTimeMillis() },
    ): RevisionResult {
        val started = nowMs()

        if (forceOffline || settings.offlineOnly) {
            val off = OfflineReviser.revise(text, settings.languageToolUrl, dictionary, httpPost)
            val notice = if (style != RevisionStyle.NEUTRO) {
                "Modo Offline ativo: correção gramatical neutra aplicada (mudança de tom requer IA online)."
            } else {
                null
            }
            return RevisionResult(
                original = text,
                revised = off.text,
                style = style,
                engine = EngineUsed.Offline(off.engineName, off.corrections),
                fallbackNotice = notice,
                elapsedMs = (nowMs() - started).coerceAtLeast(0),
            )
        }

        val apiKey = settings.effectiveApiKey()
        if (apiKey == null) {
            val off = OfflineReviser.revise(text, settings.languageToolUrl, dictionary, httpPost)
            return RevisionResult(
                original = text,
                revised = off.text,
                style = style,
                engine = EngineUsed.Offline(off.engineName, off.corrections),
                fallbackNotice = "Sem chave Gemini configurada — usando Motor Offline. Adicione sua chave na aba Ajustes para habilitar IA e estilos.",
                elapsedMs = (nowMs() - started).coerceAtLeast(0),
            )
        }

        val model = settings.effectiveModel()
        return when (val gem = GeminiClient.revise(text, style, apiKey, model, settings.apiTimeoutSeconds, httpPost)) {
            is GeminiResult.Success -> RevisionResult(
                original = text,
                revised = gem.text,
                style = style,
                engine = EngineUsed.Gemini(model),
                fallbackNotice = null,
                elapsedMs = (nowMs() - started).coerceAtLeast(0),
            )
            is GeminiResult.Error -> {
                val off = OfflineReviser.revise(text, settings.languageToolUrl, dictionary, httpPost)
                val reason = when (gem) {
                    is GeminiResult.Error.Network ->
                        "Sem acesso à internet — fallback automático para o Motor Offline."
                    is GeminiResult.Error.Api -> when (gem.status) {
                        401, 403 -> "Chave Gemini inválida ou sem permissão — usando Motor Offline."
                        429 -> "Limite da API Gemini atingido — usando Motor Offline."
                        else -> "Falha na IA (${gem.userMessage}) — usando Motor Offline."
                    }
                    else -> "Falha na IA (${gem.userMessage}) — usando Motor Offline."
                }
                RevisionResult(
                    original = text,
                    revised = off.text,
                    style = style,
                    engine = EngineUsed.Offline(off.engineName, off.corrections),
                    fallbackNotice = reason,
                    elapsedMs = (nowMs() - started).coerceAtLeast(0),
                )
            }
        }
    }
}
