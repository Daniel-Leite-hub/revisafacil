package io.github.danielleitehub.revisafacil

import io.github.danielleitehub.revisafacil.core.AppSettings
import io.github.danielleitehub.revisafacil.core.EngineUsed
import io.github.danielleitehub.revisafacil.core.HttpException
import io.github.danielleitehub.revisafacil.core.HttpResponse
import io.github.danielleitehub.revisafacil.core.ReviserEngine
import io.github.danielleitehub.revisafacil.core.RevisionStyle
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ReviserEngineTest {

    @Test
    fun appSettingsRedactsApiKeyInToString() {
        val cfg = AppSettings(geminiApiKey = "AIzaSuperSecret12345")
        val debug = cfg.toString()
        assertFalse(debug.contains("AIzaSuperSecret12345"))
        assertTrue(debug.contains("[REDACTED]"))
    }

    @Test
    fun removedGemini4ArgonFallsBackToDefaultModel() {
        val cfg = AppSettings(geminiModel = "gemini-4-argon")
        assertEquals(AppSettings.DEFAULT_GEMINI_MODEL, cfg.effectiveModel())
        assertFalse(AppSettings.AVAILABLE_GEMINI_MODELS.contains("gemini-4-argon"))
    }

    @Test
    fun fallsBackToOfflineWhenOfflineOnlyOrMissingKey() {
        val cfg = AppSettings(offlineOnly = true)
        val res = ReviserEngine.revise(
            text = "a gente vamos enviar a informacao amanha",
            style = RevisionStyle.FORMAL,
            settings = cfg,
        )
        assertTrue(res.engine.isOffline)
        assertNotNull(res.fallbackNotice)
        assertTrue("got: ${res.revised}", res.revised.contains("A gente vai"))
        assertTrue("got: ${res.revised}", res.revised.contains("informação"))
        assertTrue("got: ${res.revised}", res.revised.contains("amanhã"))
    }

    @Test
    fun fallsBackAutomaticallyOnNetworkFailure() {
        val cfg = AppSettings(geminiApiKey = "AIzaTestKey", offlineOnly = false)
        val res = ReviserEngine.revise(
            text = "a gente vamos confirmar",
            style = RevisionStyle.TRABALHO,
            settings = cfg,
            httpPost = { _, _, _, _ -> throw HttpException.Network("Sem internet") },
        )
        assertTrue(res.engine.isOffline)
        assertTrue(res.fallbackNotice?.contains("Sem acesso à internet") == true)
        assertEquals("A gente vai confirmar", res.revised)
    }

    @Test
    fun returnsGeminiResultWhenOnlineSucceeds() {
        val cfg = AppSettings(geminiApiKey = "AIzaTestKey", geminiModel = "gemini-4-hydrogen")
        val okJson = """
            {
              "steps": [
                {"type": "model_output", "content": [{"type": "text", "text": "Prezados, enviarei o relatório amanhã."}]}
              ]
            }
        """.trimIndent()
        val res = ReviserEngine.revise(
            text = "oi vou mandar o relatorio amanha",
            style = RevisionStyle.FORMAL,
            settings = cfg,
            httpPost = { _, _, _, _ -> HttpResponse(200, okJson) },
        )
        assertFalse(res.engine.isOffline)
        assertNull(res.fallbackNotice)
        assertEquals(EngineUsed.Gemini("gemini-4-hydrogen"), res.engine)
        assertEquals("Prezados, enviarei o relatório amanhã.", res.revised)
    }
}
