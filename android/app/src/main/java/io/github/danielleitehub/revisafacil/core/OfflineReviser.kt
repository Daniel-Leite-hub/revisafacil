package io.github.danielleitehub.revisafacil.core

import org.json.JSONObject
import java.net.URLEncoder
import java.nio.charset.StandardCharsets

data class OfflineResult(
    val text: String,
    val engineName: String,
    val corrections: Int,
    val dictionaryUsed: Boolean,
)

/**
 * Motor gramatical clássico 100% offline para PT-BR (paridade com a versão Windows):
 * 0) Opcional: LanguageTool local/HTTPS (somente loopback HTTP ou HTTPS)
 * 1) Regras gramaticais multi-palavra PT-BR (~22 regras) + dicionário O(1) de correções rápidas (~100)
 * 2) Corretor ortográfico compacto PT-BR embutido no APK (~60.000 palavras) com proteção de nomes/marcas
 * 3) Tipografia e capitalização de início de frase
 */
object OfflineReviser {

    private data class PhraseRule(
        val regex: Regex,
        val replacement: String,
        val preserveCase: Boolean,
    )

    private val phraseRules: List<PhraseRule> by lazy {
        listOf(
            // Concordâncias clássicas com "a gente"
            PhraseRule(Regex("""(?iu)\ba gente vamos\b"""), "a gente vai", true),
            PhraseRule(Regex("""(?iu)\ba gente fomos\b"""), "a gente foi", true),
            PhraseRule(Regex("""(?iu)\ba gente estamos\b"""), "a gente está", true),
            PhraseRule(Regex("""(?iu)\ba gente somos\b"""), "a gente é", true),
            PhraseRule(Regex("""(?iu)\ba gente temos\b"""), "a gente tem", true),
            PhraseRule(Regex("""(?iu)\ba gente podemos\b"""), "a gente pode", true),
            PhraseRule(Regex("""(?iu)\ba gente fizemos\b"""), "a gente fez", true),
            PhraseRule(Regex("""(?iu)\ba gente queremos\b"""), "a gente quer", true),
            PhraseRule(Regex("""(?iu)\ba gente precisamos\b"""), "a gente precisa", true),
            PhraseRule(Regex("""(?iu)\ba gente sab[ií]amos\b"""), "a gente sabia", true),
            PhraseRule(Regex("""(?iu)\ba gente conseguimos\b"""), "a gente consegue", true),
            // "agente" usado como sujeito no lugar de "a gente"
            PhraseRule(
                Regex("""(?iu)\bagente (vai|pode|precisa|tem|está|esta|consegue|fez|quer|fica|combinou|conversa|fala)\b"""),
                "a gente $1",
                true,
            ),
            // "pra mim / para mim" + verbo no infinitivo -> "para eu"
            PhraseRule(
                Regex("""(?iu)\b(?:para|pra) mim (fazer|ver|ir|dizer|falar|mandar|enviar|saber|entender|ajudar|conseguir|ter|dar|ficar|resolver|olhar|confirmar|verificar|entregar|responder|revisar|ler|escrever|participar|entrar|sair|voltar|começar|comecar|terminar|usar|testar)\b"""),
                "para eu $1",
                true,
            ),
            // Verbo impessoal "fazer" indicando tempo decorrido
            PhraseRule(
                Regex("""(?iu)\bfazem (\d+|dois|duas|três|tres|quatro|cinco|seis|sete|oito|nove|dez|vários|varios|muitos|muitas|alguns|algumas|poucos|poucas) (anos|meses|dias|horas|semanas|minutos)\b"""),
                "faz $1 $2",
                true,
            ),
            PhraseRule(Regex("""(?iu)\bfazem (anos|meses|dias|horas|semanas)\b"""), "faz $1", true),
            // Verbo impessoal "haver" no sentido de existir
            PhraseRule(
                Regex("""(?iu)\bhaviam (\d+|muitas|muitos|várias|varias|vários|varios|algumas|alguns|poucas|poucos|dois|duas|três|tres|pessoas|problemas|erros|dúvidas|duvidas|questões|questoes)\b"""),
                "havia $1",
                true,
            ),
            PhraseRule(
                Regex("""(?iu)\bhouveram (problemas|erros|mudanças|mudancas|atrasos|alterações|alteracoes|dúvidas|duvidas|imprevistos|casos|situações|situacoes)\b"""),
                "houve $1",
                true,
            ),
            // Locuções e expressões clássicas (Acordo Ortográfico / VOLP)
            PhraseRule(Regex("""(?iu)\b(nada|tudo|tem|têm) haver\b"""), "$1 a ver", true),
            PhraseRule(Regex("""(?iu)\bbem (vind[oa]s?)\b"""), "bem-$1", true),
            PhraseRule(Regex("""(?iu)\bdia-a-dia\b"""), "dia a dia", true),
            PhraseRule(Regex("""(?iu)(?<![A-Za-zÀ-ÿ])mão-de-obra(?![A-Za-zÀ-ÿ])"""), "mão de obra", true),
            PhraseRule(Regex("""(?iu)\bfim-de-semana\b"""), "fim de semana", true),
            PhraseRule(Regex("""(?iu)\bponto-de-vista\b"""), "ponto de vista", true),
            // Crase estritamente proibida (antes de verbo, masc. e pronomes pessoais/indefinidos)
            PhraseRule(
                Regex("""(?iu)(?<![A-Za-zÀ-ÿ])à (partir|respeito|prazo|pé|bordo|ela|ele|você|voce|vocês|voces|mim|todos|todas|qualquer|cada|ninguém|ninguem|alguém|alguem)(?![A-Za-zÀ-ÿ])"""),
                "a $1",
                true,
            ),
            // Pleonasmo temporal clássico ("há ... atrás")
            PhraseRule(
                Regex("""(?iu)(?<![A-Za-zÀ-ÿ])há (\d+|dois|duas|três|tres|quatro|cinco|seis|sete|oito|nove|dez|vários|varios|muitos|muitas|alguns|algumas|poucos|poucas) (anos|meses|dias|horas|semanas|minutos) atr[áa]s(?![A-Za-zÀ-ÿ])"""),
                "há $1 $2",
                true,
            ),
            PhraseRule(
                Regex("""(?iu)(?<![A-Za-zÀ-ÿ])há (anos|meses|dias|semanas|tempos) atr[áa]s(?![A-Za-zÀ-ÿ])"""),
                "há $1",
                true,
            ),
            PhraseRule(
                Regex("""(?iu)\bmeia (cansada|difícil|dificil|confusa|estranha|ocupada|corrida|atrasada|complicada)\b"""),
                "meio $1",
                true,
            ),
            // "por que?" no final de frase -> "por quê?"
            PhraseRule(Regex("""(?iu)\bpor que([?!])"""), "por quê$1", true),
        )
    }

    private data class WordFix(val replacement: String, val preserveCase: Boolean)

    private val singleWordFixes: Map<String, WordFix> by lazy {
        mapOf(
            // Junções indevidas
            "concerteza" to WordFix("com certeza", true),
            "derrepente" to WordFix("de repente", true),
            "apartir" to WordFix("a partir", true),
            "porisso" to WordFix("por isso", true),
            "porfavor" to WordFix("por favor", true),
            // Erros lexicais muito comuns em PT-BR
            "menas" to WordFix("menos", true),
            "seje" to WordFix("seja", true),
            "esteje" to WordFix("esteja", true),
            "sejem" to WordFix("sejam", true),
            "estejem" to WordFix("estejam", true),
            "previlégio" to WordFix("privilégio", true),
            "previlegio" to WordFix("privilégio", true),
            "benificente" to WordFix("beneficente", true),
            "beneficiente" to WordFix("beneficente", true),
            "probrema" to WordFix("problema", true),
            "pobrema" to WordFix("problema", true),
            "adivogado" to WordFix("advogado", true),
            "atravez" to WordFix("através", true),
            "excessao" to WordFix("exceção", true),
            "excessão" to WordFix("exceção", true),
            "excecao" to WordFix("exceção", true),
            "excessoes" to WordFix("exceções", true),
            "excessões" to WordFix("exceções", true),
            "excecoes" to WordFix("exceções", true),
            "paralisacao" to WordFix("paralisação", true),
            "paralização" to WordFix("paralisação", true),
            "paralizacão" to WordFix("paralisação", true),
            "impecilho" to WordFix("empecilho", true),
            "empecilio" to WordFix("empecilho", true),
            "reinvindicar" to WordFix("reivindicar", true),
            "reinvidicar" to WordFix("reivindicar", true),
            "encomodar" to WordFix("incomodar", true),
            "analizar" to WordFix("analisar", true),
            "pesquizar" to WordFix("pesquisar", true),
            // Gafes comuns em chat/tech/trabalho
            "mause" to WordFix("mouse", true),
            "classrom" to WordFix("Classroom", false),
            "clasroom" to WordFix("Classroom", false),
            "whatsap" to WordFix("WhatsApp", false),
            "watsapp" to WordFix("WhatsApp", false),
            "watzap" to WordFix("WhatsApp", false),
            "ecolho" to WordFix("escolho", true),
            "ecolha" to WordFix("escolha", true),
            // Palavras frequentemente escritas sem acento (sem ambiguidade)
            "nao" to WordFix("não", true),
            "voce" to WordFix("você", true),
            "voces" to WordFix("vocês", true),
            "tambem" to WordFix("também", true),
            "entao" to WordFix("então", true),
            "porem" to WordFix("porém", true),
            "alem" to WordFix("além", true),
            "atraves" to WordFix("através", true),
            "disponivel" to WordFix("disponível", true),
            "disponiveis" to WordFix("disponíveis", true),
            "possivel" to WordFix("possível", true),
            "impossivel" to WordFix("impossível", true),
            "horario" to WordFix("horário", true),
            "horarios" to WordFix("horários", true),
            "reuniao" to WordFix("reunião", true),
            "reunioes" to WordFix("reuniões", true),
            "informacao" to WordFix("informação", true),
            "informacoes" to WordFix("informações", true),
            "atencao" to WordFix("atenção", true),
            "duvida" to WordFix("dúvida", true),
            "duvidas" to WordFix("dúvidas", true),
            "proximo" to WordFix("próximo", true),
            "proxima" to WordFix("próxima", true),
            "proximos" to WordFix("próximos", true),
            "proximas" to WordFix("próximas", true),
            "revisao" to WordFix("revisão", true),
            "correcao" to WordFix("correção", true),
            "correcoes" to WordFix("correções", true),
            "questao" to WordFix("questão", true),
            "questoes" to WordFix("questões", true),
            "situacao" to WordFix("situação", true),
            "situacoes" to WordFix("situações", true),
            "solucao" to WordFix("solução", true),
            "solucoes" to WordFix("soluções", true),
            "atualizacao" to WordFix("atualização", true),
            "atualizacoes" to WordFix("atualizações", true),
            "confirmacao" to WordFix("confirmação", true),
            "avaliacao" to WordFix("avaliação", true),
            "comunicacao" to WordFix("comunicação", true),
            "apresentacao" to WordFix("apresentação", true),
            "explicacao" to WordFix("explicação", true),
            "observacao" to WordFix("observação", true),
            "observacoes" to WordFix("observações", true),
            "relatorio" to WordFix("relatório", true),
            "relatorios" to WordFix("relatórios", true),
            "necessario" to WordFix("necessário", true),
            "necessaria" to WordFix("necessária", true),
            "necessarios" to WordFix("necessários", true),
            "necessarias" to WordFix("necessárias", true),
            "facil" to WordFix("fácil", true),
            "dificil" to WordFix("difícil", true),
            "rapido" to WordFix("rápido", true),
            "rapida" to WordFix("rápida", true),
            "util" to WordFix("útil", true),
            "ultimo" to WordFix("último", true),
            "ultima" to WordFix("última", true),
            "numero" to WordFix("número", true),
            "numeros" to WordFix("números", true),
            "codigo" to WordFix("código", true),
            "codigos" to WordFix("códigos", true),
            "pagina" to WordFix("página", true),
            "paginas" to WordFix("páginas", true),
            "periodo" to WordFix("período", true),
            "conteudo" to WordFix("conteúdo", true),
            "conteudos" to WordFix("conteúdos", true),
            "alguem" to WordFix("alguém", true),
            "ninguem" to WordFix("ninguém", true),
            "amanha" to WordFix("amanhã", true),
            "otimo" to WordFix("ótimo", true),
            "otima" to WordFix("ótima", true),
            "pessimo" to WordFix("péssimo", true),
            "pessima" to WordFix("péssima", true),
            "ja" to WordFix("já", true),
            "ate" to WordFix("até", true),
            "so" to WordFix("só", true),
            // Abreviações de chat em textos formais
            "vc" to WordFix("você", true),
            "vcs" to WordFix("vocês", true),
            "tbm" to WordFix("também", true),
            "tb" to WordFix("também", true),
            "obg" to WordFix("obrigado", true),
            "pfv" to WordFix("por favor", true),
            "pfvr" to WordFix("por favor", true),
            "qnd" to WordFix("quando", true),
            "qdo" to WordFix("quando", true),
            "msg" to WordFix("mensagem", true),
            "msgs" to WordFix("mensagens", true),
        )
    }

    private val protectedWords: Set<String> by lazy {
        setOf(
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
            "call", "calls", "meeting", "ok", "prof", "profa", "revisafacil", "revisafácil",
            "pix", "pdf", "api", "url", "urls", "http", "https", "apk", "kotlin", "rust",
        )
    }

    private val wordTokenizer = Regex("""\b[A-Za-zÀ-ÿ]+\b""")
    private val urlSpanRegex = Regex("""https?://\S+|www\.\S+|\S+@\S+\.\S+""")
    private val multiSpaceRegex = Regex("""[ \t]{2,}""")
    private val spaceBeforePunctRegex = Regex("""[ \t]+([,.;:!?])""")
    private val missingSpaceAfterPunctRegex = Regex("""([,;!?])([A-Za-zÀ-ÿ])""")

    /**
     * Permite apenas `http://` em loopback (`localhost`, `127.0.0.1`, `[::1]`) ou `https://`.
     */
    fun isSafeLanguageToolUrl(url: String): Boolean {
        val lower = url.trim().lowercase()
        if (lower.startsWith("https://")) {
            return lower.length > "https://".length
        }
        if (lower.startsWith("http://")) {
            val rest = lower.removePrefix("http://")
            val authority = rest.substringBefore('/')
            return authority == "localhost" ||
                authority.startsWith("localhost:") ||
                authority == "127.0.0.1" ||
                authority.startsWith("127.0.0.1:") ||
                authority == "[::1]" ||
                authority.startsWith("[::1]:")
        }
        return false
    }

    fun revise(
        text: String,
        languageToolUrl: String = "",
        dictionary: PtBrDictionary? = null,
        httpPost: HttpPostFn = HttpClient::post,
    ): OfflineResult {
        val ltUrl = languageToolUrl.trim()
        if (ltUrl.isNotEmpty() && isSafeLanguageToolUrl(ltUrl)) {
            val ltRes = tryLanguageTool(text, ltUrl, httpPost)
            if (ltRes != null) {
                return OfflineResult(
                    text = ltRes.first,
                    engineName = "LanguageTool Local (Offline)",
                    corrections = ltRes.second,
                    dictionaryUsed = false,
                )
            }
        }

        val (afterRules, ruleFixes) = applyPtBrRules(text)
        val (afterDict, dictFixes, usedDict) = if (dictionary != null) {
            val (fixed, count) = applyDictionarySpellcheck(afterRules, dictionary)
            Triple(fixed, count, true)
        } else {
            Triple(afterRules, 0, false)
        }
        val (finalText, typoFixes) = applyTypographyAndCaps(afterDict)

        val engineName = if (usedDict) {
            "Motor Offline PT-BR (Regras + Dicionário)"
        } else {
            "Motor Offline PT-BR (Regras Gramaticais)"
        }

        return OfflineResult(
            text = finalText,
            engineName = engineName,
            corrections = ruleFixes + dictFixes + typoFixes,
            dictionaryUsed = usedDict,
        )
    }

    private fun protectedSpans(text: String): List<IntRange> {
        return urlSpanRegex.findAll(text).map { it.range }.toList()
    }

    private fun isInsideProtectedSpan(range: IntRange, spans: List<IntRange>): Boolean {
        return spans.any { range.first >= it.first && range.last <= it.last }
    }

    private fun applyPtBrRules(input: String): Pair<String, Int> {
        var current = input
        var changes = 0

        for (rule in phraseRules) {
            if (!rule.regex.containsMatchIn(current)) continue
            val spans = protectedSpans(current)
            var ruleChanged = false
            val next = rule.regex.replace(current) { match ->
                if (isInsideProtectedSpan(match.range, spans)) {
                    return@replace match.value
                }
                val expanded = expandGroups(rule.replacement, match)
                val finalRep = if (rule.preserveCase) {
                    matchCase(match.value, expanded)
                } else {
                    expanded
                }
                if (finalRep != match.value) {
                    ruleChanged = true
                    changes++
                }
                finalRep
            }
            if (ruleChanged) current = next
        }

        val spans = protectedSpans(current)
        var wordChanged = false
        val next = wordTokenizer.replace(current) { match ->
            if (isInsideProtectedSpan(match.range, spans)) {
                return@replace match.value
            }
            val word = match.value
            val fix = singleWordFixes[word.lowercase()] ?: return@replace word
            val finalRep = if (fix.preserveCase) {
                matchCase(word, fix.replacement)
            } else {
                fix.replacement
            }
            if (finalRep != word) {
                wordChanged = true
                changes++
            }
            finalRep
        }
        if (wordChanged) current = next

        return current to changes
    }

    private fun applyDictionarySpellcheck(
        input: String,
        dictionary: PtBrDictionary,
    ): Pair<String, Int> {
        if (input.isBlank()) return input to 0
        val spans = protectedSpans(input)
        var fixes = 0

        val result = wordTokenizer.replace(input) { match ->
            val range = match.range
            val word = match.value
            if (isInsideProtectedSpan(range, spans)) return@replace word
            if (isSkippableToken(word, input, range.first, range.last + 1)) return@replace word

            val lower = word.lowercase()
            if (dictionary.contains(lower)) return@replace word

            val midCap = isMidSentenceCapitalized(word, input, range.first)
            val suggestion = dictionary.suggest(lower, midCap) ?: return@replace word
            val cased = matchCase(word, suggestion)
            if (cased != word) {
                fixes++
                cased
            } else {
                word
            }
        }
        return result to fixes
    }

    private fun isSkippableToken(word: String, full: String, start: Int, end: Int): Boolean {
        if (word.length <= 1) return true
        val lower = word.lowercase()
        if (protectedWords.contains(lower)) return true
        // Siglas curtas em maiúsculas (ex.: PDF, API, CPF, RG, RH, TI)
        if (word.length <= 6 && word.all { it.isUpperCase() || it.isDigit() }) return true
        // Tokens com dígitos ou colados a @, #, /, ., _
        if (word.any { it.isDigit() }) return true
        if (start > 0 && full[start - 1] in charArrayOf('@', '#', '/', '.', '_')) return true
        if (end < full.length && full[end] in charArrayOf('@', '/', '_')) return true
        return false
    }

    private fun isMidSentenceCapitalized(word: String, full: String, start: Int): Boolean {
        if (word.isEmpty() || !word[0].isUpperCase() || start == 0) return false
        var i = start - 1
        while (i >= 0) {
            val ch = full[i]
            if (!ch.isWhitespace()) {
                return ch !in charArrayOf('.', '!', '?', '\n', '\r', ':', ';')
            }
            i--
        }
        return false
    }

    private fun applyTypographyAndCaps(input: String): Pair<String, Int> {
        var fixes = 0
        var s = input

        if (multiSpaceRegex.containsMatchIn(s)) {
            s = multiSpaceRegex.replace(s, " ")
            fixes++
        }
        if (spaceBeforePunctRegex.containsMatchIn(s)) {
            s = spaceBeforePunctRegex.replace(s, "$1")
            fixes++
        }
        if (missingSpaceAfterPunctRegex.containsMatchIn(s)) {
            val spans = protectedSpans(s)
            val replaced = missingSpaceAfterPunctRegex.replace(s) { m ->
                if (isInsideProtectedSpan(m.range, spans)) m.value else "${m.groupValues[1]} ${m.groupValues[2]}"
            }
            if (replaced != s) {
                s = replaced
                fixes++
            }
        }

        val out = StringBuilder(s.length)
        var capNext = true
        var prevWasSentenceEnd = false

        for (ch in s) {
            if (capNext && ch.isLetter()) {
                if (ch.isLowerCase()) {
                    out.append(ch.uppercaseChar())
                    fixes++
                } else {
                    out.append(ch)
                }
                capNext = false
                prevWasSentenceEnd = false
            } else {
                out.append(ch)
                when {
                    ch == '\n' -> {
                        capNext = true
                        prevWasSentenceEnd = false
                    }
                    ch == '.' || ch == '!' || ch == '?' -> {
                        prevWasSentenceEnd = true
                    }
                    prevWasSentenceEnd && ch.isWhitespace() -> {
                        capNext = true
                        prevWasSentenceEnd = false
                    }
                    !ch.isWhitespace() -> {
                        prevWasSentenceEnd = false
                        if (ch.isLetterOrDigit()) {
                            capNext = false
                        }
                    }
                }
            }
        }
        return out.toString() to fixes
    }

    private fun expandGroups(template: String, match: MatchResult): String {
        var out = template
        for (i in 1 until match.groupValues.size) {
            out = out.replace("$$i", match.groupValues[i])
        }
        return out
    }

    internal fun matchCase(original: String, replacement: String): String {
        var alphaCount = 0
        var allUpper = true
        for (c in original) {
            if (c.isLetter()) {
                alphaCount++
                if (!c.isUpperCase()) {
                    allUpper = false
                    break
                }
            }
        }
        if (alphaCount > 1 && allUpper) {
            return replacement.uppercase()
        }
        if (original.isNotEmpty() && original[0].isUpperCase() && replacement.isNotEmpty()) {
            return replacement[0].uppercaseChar() + replacement.substring(1)
        }
        return replacement
    }

    private fun tryLanguageTool(
        text: String,
        url: String,
        httpPost: HttpPostFn,
    ): Pair<String, Int>? {
        return try {
            val encoded = URLEncoder.encode(text, StandardCharsets.UTF_8.name())
            val body = "language=pt-BR&text=$encoded".toByteArray(StandardCharsets.UTF_8)
            val resp = httpPost(
                url,
                mapOf("Content-Type" to "application/x-www-form-urlencoded"),
                body,
                1_500,
            )
            if (resp.statusCode !in 200..299) return null
            val json = JSONObject(resp.body)
            val matches = json.optJSONArray("matches") ?: return text to 0

            data class LtEdit(val offset: Int, val length: Int, val replacement: String)
            val edits = ArrayList<LtEdit>()
            for (i in 0 until matches.length()) {
                val m = matches.optJSONObject(i) ?: continue
                val offset = m.optInt("offset", -1)
                val length = m.optInt("length", -1)
                val reps = m.optJSONArray("replacements") ?: continue
                val first = reps.optJSONObject(0)?.optString("value") ?: continue
                if (offset >= 0 && length >= 0) {
                    edits.add(LtEdit(offset, length, first))
                }
            }
            edits.sortByDescending { it.offset }

            val sb = StringBuilder(text)
            var applied = 0
            var lastStart = Int.MAX_VALUE
            for (e in edits) {
                if (e.offset + e.length <= lastStart && e.offset + e.length <= sb.length) {
                    sb.replace(e.offset, e.offset + e.length, e.replacement)
                    lastStart = e.offset
                    applied++
                }
            }
            sb.toString() to applied
        } catch (_: Exception) {
            null
        }
    }
}
