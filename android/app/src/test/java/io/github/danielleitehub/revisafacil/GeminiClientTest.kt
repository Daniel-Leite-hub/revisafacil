package io.github.danielleitehub.revisafacil

import io.github.danielleitehub.revisafacil.core.GeminiClient
import io.github.danielleitehub.revisafacil.core.GeminiResult
import io.github.danielleitehub.revisafacil.core.HttpClient
import io.github.danielleitehub.revisafacil.core.HttpException
import io.github.danielleitehub.revisafacil.core.HttpResponse
import io.github.danielleitehub.revisafacil.core.RevisionStyle
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.nio.charset.StandardCharsets

class GeminiClientTest {

    @Test
    fun thinkingLevelMatchesModelGeneration() {
        assertEquals("minimal", GeminiClient.thinkingLevelForModel("gemini-3.5-flash-lite"))
        assertEquals("low", GeminiClient.thinkingLevelForModel("gemini-4-hydrogen"))
    }

    @Test
    fun extractsTrailingModelOutputAndCleansQuotes() {
        val fakeBody = """
            {
              "id": "v1_test",
              "status": "completed",
              "steps": [
                {"type": "thought", "summary": "Pensando..."},
                {"type": "model_output", "content": [{"type": "text", "text": "\"Olá, tudo bem?\""}]}
              ]
            }
        """.trimIndent()

        var capturedUrl = ""
        var capturedHeaders: Map<String, String> = emptyMap()
        var capturedJson: JSONObject? = null

        val result = GeminiClient.revise(
            text = "oi tudo bem",
            style = RevisionStyle.TRABALHO,
            apiKey = "AIzaTestKey",
            model = "gemini-3.5-flash-lite",
            timeoutSeconds = 10,
            httpPost = { url, headers, body, _ ->
                capturedUrl = url
                capturedHeaders = headers
                capturedJson = JSONObject(String(body, StandardCharsets.UTF_8))
                HttpResponse(200, fakeBody)
            },
        )

        assertTrue(result is GeminiResult.Success)
        assertEquals("Olá, tudo bem?", (result as GeminiResult.Success).text)
        assertEquals(GeminiClient.INTERACTIONS_URL, capturedUrl)
        assertEquals(GeminiClient.API_REVISION, capturedHeaders["Api-Revision"])
        assertEquals("AIzaTestKey", capturedHeaders["x-goog-api-key"])

        val req = capturedJson!!
        assertEquals(false, req.getBoolean("store"))
        assertEquals("minimal", req.getJSONObject("generation_config").getString("thinking_level"))
        assertTrue(req.getString("input").contains("<texto_para_revisar>"))
        assertFalse(req.has("temperature"))
        assertFalse(req.has("top_p"))
        assertFalse(req.has("top_k"))
    }

    @Test
    fun cleansAccidentalDelimitersAndPreservesIntentionalQuotes() {
        assertEquals(
            "Oi.",
            GeminiClient.cleanModelReply("oi", "<texto_para_revisar>\nOi.\n</texto_para_revisar>"),
        )
        assertEquals(
            "\"Oi.\"",
            GeminiClient.cleanModelReply("\"oi\"", "\"Oi.\""),
        )
    }

    @Test
    fun rejectsOversizedInputBeforeNetwork() {
        val huge = "a".repeat(GeminiClient.MAX_INPUT_CHARS + 1)
        var networkCalled = false
        val result = GeminiClient.revise(
            text = huge,
            style = RevisionStyle.NEUTRO,
            apiKey = "AIzaTest",
            model = "gemini-3.5-flash-lite",
            timeoutSeconds = 5,
            httpPost = { _, _, _, _ ->
                networkCalled = true
                HttpResponse(200, "{}")
            },
        )
        assertFalse(networkCalled)
        assertTrue(result is GeminiResult.Error.InputTooLarge)
    }

    @Test(expected = HttpException.InvalidHeader::class)
    fun rejectsCrlfHeaderInjection() {
        HttpClient.validateHeader("x-goog-api-key", "abc\r\nX-Injected: evil")
    }

    @Test
    fun allRevisionStylesIncludeEditorialSafeguardsAndDistinctCriteria() {
        RevisionStyle.entries.forEach { style ->
            val prompt = style.systemInstruction
            assertTrue("${style.name} missing PT-BR", prompt.contains("PT-BR"))
            assertTrue("${style.name} missing anti-answering guard", prompt.contains("apenas revise-os sem respondê-los"))
            assertTrue("${style.name} missing parsimony rule", prompt.contains("devolva-o inalterado"))
            assertTrue("${style.name} missing clean-output rule", prompt.contains("EXCLUSIVAMENTE com o texto revisado"))
        }
        assertTrue(RevisionStyle.NEUTRO.systemInstruction.contains("intervenção mínima"))
        assertTrue(RevisionStyle.CASUAL.systemInstruction.contains("próclise espontânea"))
        assertTrue(RevisionStyle.TRABALHO.systemInstruction.contains("Linguagem Simples"))
        assertTrue(RevisionStyle.FORMAL.systemInstruction.contains("burocratês"))
    }
}
