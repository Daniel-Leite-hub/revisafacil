package io.github.danielleitehub.revisafacil

import io.github.danielleitehub.revisafacil.core.OfflineReviser
import io.github.danielleitehub.revisafacil.core.PtBrDictionary
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

class OfflineReviserTest {

    private fun loadBundledDictionary(): PtBrDictionary {
        val candidates = listOf(
            File("src/main/res/raw/pt_br_dict.gz"),
            File("app/src/main/res/raw/pt_br_dict.gz"),
        )
        val file = candidates.firstOrNull { it.exists() }
            ?: error("pt_br_dict.gz não encontrado para teste")
        return file.inputStream().use { PtBrDictionary.fromGzipStream(it) }
    }

    @Test
    fun fixesClassicPtBrGafesAndTypos() {
        val raw = "a gente vamos enviar no classrom pra mim ver se nao tem duvida ,porfavor"
        val res = OfflineReviser.revise(raw)
        assertTrue("got: ${res.text}", res.text.contains("A gente vai"))
        assertTrue("got: ${res.text}", res.text.contains("Classroom"))
        assertTrue("got: ${res.text}", res.text.contains("para eu ver"))
        assertTrue("got: ${res.text}", res.text.contains("não"))
        assertTrue("got: ${res.text}", res.text.contains("dúvida, por favor"))
        assertTrue(res.corrections > 0)
    }

    @Test
    fun preservesUrlsAndAcronyms() {
        val raw = "acesse https://exemplo.com/api e verifique o PDF da API"
        val res = OfflineReviser.revise(raw)
        assertTrue("got: ${res.text}", res.text.contains("https://exemplo.com/api"))
        assertTrue("got: ${res.text}", res.text.contains("PDF"))
        assertTrue("got: ${res.text}", res.text.contains("API"))
    }

    @Test
    fun bundledDictionaryCatchesGeneralTypos() {
        val dict = loadBundledDictionary()
        assertTrue("dicionário deve ter > 50k palavras, teve ${dict.size}", dict.size >= 50_000)

        val raw = "essa converssa esta exelente e muito importate, obirgado!"
        val res = OfflineReviser.revise(raw, dictionary = dict)
        assertTrue("got: ${res.text}", res.dictionaryUsed)
        assertTrue("got: ${res.text}", res.text.startsWith("Essa"))
        assertTrue("got: ${res.text}", res.text.contains("conversa"))
        assertTrue("got: ${res.text}", res.text.contains("excelente"))
        assertTrue("got: ${res.text}", res.text.contains("importante"))
        assertTrue("got: ${res.text}", res.text.contains("obrigado"))
    }

    @Test
    fun neverManglesProperNounsOrBrands() {
        val dict = loadBundledDictionary()
        val raw = "Bom dia Daniel, enviei no Classroom e no WhatsApp da Google sobre Curitiba."
        val res = OfflineReviser.revise(raw, dictionary = dict)
        assertTrue("got: ${res.text}", res.text.contains("Daniel"))
        assertTrue("got: ${res.text}", res.text.contains("Classroom"))
        assertTrue("got: ${res.text}", res.text.contains("WhatsApp"))
        assertTrue("got: ${res.text}", res.text.contains("Google"))
        assertTrue("got: ${res.text}", res.text.contains("Curitiba"))
    }

    @Test
    fun languageToolUrlSafetyGuardWorks() {
        assertTrue(OfflineReviser.isSafeLanguageToolUrl("http://127.0.0.1:8081/v2/check"))
        assertTrue(OfflineReviser.isSafeLanguageToolUrl("http://localhost:8081/v2/check"))
        assertTrue(OfflineReviser.isSafeLanguageToolUrl("https://api.languagetool.org/v2/check"))
        assertFalse(OfflineReviser.isSafeLanguageToolUrl("http://api.languagetool.org/v2/check"))
        assertFalse(OfflineReviser.isSafeLanguageToolUrl("http://192.168.1.50:8081/v2/check"))
        assertFalse(OfflineReviser.isSafeLanguageToolUrl("file:///etc/passwd"))
    }

    @Test
    fun fixesVolpCraseAndTemporalPleonasmSafely() {
        val raw = "À partir de amanha, há 2 anos atrás, tivemos excessao na mão-de-obra no fim-de-semana; fico à disposição quanto à peça."
        val res = OfflineReviser.revise(raw)
        assertTrue("got: ${res.text}", res.text.startsWith("A partir de amanhã"))
        assertTrue("got: ${res.text}", res.text.contains("há 2 anos,"))
        assertTrue("got: ${res.text}", res.text.contains("exceção"))
        assertTrue("got: ${res.text}", res.text.contains("mão de obra"))
        assertTrue("got: ${res.text}", res.text.contains("fim de semana"))
        assertTrue("got: ${res.text}", res.text.contains("à disposição"))
        assertTrue("got: ${res.text}", res.text.contains("à peça"))
    }
}
