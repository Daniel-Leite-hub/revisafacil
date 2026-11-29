package io.github.danielleitehub.revisafacil.core

import android.content.Context
import io.github.danielleitehub.revisafacil.R
import java.io.BufferedReader
import java.io.InputStream
import java.io.InputStreamReader
import java.nio.charset.StandardCharsets
import java.util.zip.GZIPInputStream
import kotlin.math.abs
import kotlin.math.min

/**
 * Corretor ortográfico compacto PT-BR 100% offline.
 *
 * - Carrega sob demanda ~60.000 palavras válidas de `res/raw/pt_br_dict.gz` (~250 KB no APK),
 *   já ordenadas por frequência real de uso no português brasileiro (menor índice = mais comum).
 * - Restauração de acentos em O(1) via índice sem acento.
 * - Correções a distância de edição 1 (exclusão, transposição, substituição, inserção) em < 0,2 ms
 *   sem índices pesados em RAM.
 * - Fallback seguro a distância 2 limitado às 15.000 palavras mais frequentes.
 */
class PtBrDictionary private constructor(
    private val wordRank: HashMap<String, Int>,
    private val accentlessBest: HashMap<String, String>,
    private val topFrequentByLen: Array<ArrayList<String>>,
) {
    val size: Int get() = wordRank.size

    fun contains(wordLower: String): Boolean = wordRank.containsKey(wordLower)

    /**
     * Retorna uma correção segura (em minúsculas) para [wordLower], ou `null` se a palavra já for
     * válida ou não houver sugestão confiável.
     */
    fun suggest(
        wordLower: String,
        isMidSentenceCapitalized: Boolean,
    ): String? {
        if (wordLower.length < 2 || wordRank.containsKey(wordLower)) {
            return null
        }

        val stripped = stripPtAccents(wordLower)

        // 1) Restauração exata de acento (distância 0 sem acentos) — segura mesmo em nomes no meio da frase
        val accentCandidate = accentlessBest[stripped]
        if (accentCandidate != null && accentCandidate != wordLower) {
            return accentCandidate
        }

        // Nunca reescreve palavras capitalizadas no meio da frase (provável nome próprio / marca)
        if (isMidSentenceCapitalized) {
            return null
        }

        // 2) Distância de edição 1 (Damerau-Levenshtein = 1) — ranqueada pela frequência real
        val best1 = findBestEdit1(wordLower)
        if (best1 != null) {
            return best1
        }

        // 3) Distância de edição 2 apenas para palavras mais longas (>= 6 letras) e candidatas muito comuns
        if (wordLower.length >= 6) {
            return findBestEdit2(wordLower, stripped)
        }

        return null
    }

    private fun findBestEdit1(word: String): String? {
        var bestWord: String? = null
        var bestRank = Int.MAX_VALUE
        val n = word.length

        fun consider(cand: String) {
            val rank = wordRank[cand]
            if (rank != null && rank < bestRank) {
                bestRank = rank
                bestWord = cand
            }
        }

        // Exclusões (ex.: "converssa" -> "conversa")
        if (n > 2) {
            val sb = StringBuilder(n - 1)
            for (i in 0 until n) {
                sb.setLength(0)
                sb.append(word, 0, i).append(word, i + 1, n)
                consider(sb.toString())
            }
        }

        // Transposições adjacentes (ex.: "obirgado" -> "obrigado")
        if (n >= 2) {
            val chars = word.toCharArray()
            for (i in 0 until n - 1) {
                if (chars[i] != chars[i + 1]) {
                    val tmp = chars[i]
                    chars[i] = chars[i + 1]
                    chars[i + 1] = tmp
                    consider(String(chars))
                    chars[i + 1] = chars[i]
                    chars[i] = tmp
                }
            }
        }

        // Substituições (ex.: "exelente" parcial, "caza" -> "casa")
        run {
            val chars = word.toCharArray()
            for (i in 0 until n) {
                val orig = chars[i]
                for (c in PT_ALPHABET) {
                    if (c != orig) {
                        chars[i] = c
                        consider(String(chars))
                    }
                }
                chars[i] = orig
            }
        }

        // Inserções (ex.: "exelente" -> "excelente", "importate" -> "importante")
        run {
            val sb = StringBuilder(n + 1)
            for (i in 0..n) {
                for (c in PT_ALPHABET) {
                    sb.setLength(0)
                    sb.append(word, 0, i).append(c).append(word, i, n)
                    consider(sb.toString())
                }
            }
        }

        // Para palavras curtas (<= 4 letras), exige que a sugestão seja bem frequente (evita falsos positivos)
        if (bestWord != null && n <= 4 && bestRank > 8_000) {
            return null
        }
        return bestWord
    }

    private fun findBestEdit2(word: String, strippedWord: String): String? {
        val len = word.length
        val minLen = (len - 2).coerceAtLeast(4)
        val maxLen = (len + 2).coerceAtMost(MAX_BUCKET_LEN)
        val firstChar = strippedWord.firstOrNull() ?: return null

        var bestWord: String? = null
        var bestScore = Int.MAX_VALUE

        for (l in minLen..maxLen) {
            val bucket = topFrequentByLen[l]
            for (i in 0 until bucket.size) {
                val cand = bucket[i]
                val candStripped = stripPtAccents(cand)
                if (candStripped.firstOrNull() != firstChar) continue
                val d = damerauLevenshteinBounded(strippedWord, candStripped, 2)
                if (d in 1..2) {
                    val rank = wordRank[cand] ?: continue
                    // Prioriza distância menor e depois maior frequência
                    val score = d * 100_000 + rank
                    if (score < bestScore) {
                        bestScore = score
                        bestWord = cand
                    }
                }
            }
        }
        return bestWord
    }

    companion object {
        private const val PT_ALPHABET = "abcdefghijklmnopqrstuvwxyzáàâãéêíóôõúç"
        private const val TOP_EDIT2_LIMIT = 15_000
        private const val MAX_BUCKET_LEN = 28

        @Volatile
        private var cachedInstance: PtBrDictionary? = null

        fun getOrLoad(context: Context): PtBrDictionary? {
            cachedInstance?.let { return it }
            synchronized(this) {
                cachedInstance?.let { return it }
                return try {
                    context.applicationContext.resources.openRawResource(R.raw.pt_br_dict).use { raw ->
                        fromGzipStream(raw)
                    }.also { cachedInstance = it }
                } catch (_: Exception) {
                    null
                }
            }
        }

        fun fromGzipStream(stream: InputStream): PtBrDictionary {
            GZIPInputStream(stream).use { gz ->
                BufferedReader(InputStreamReader(gz, StandardCharsets.UTF_8)).use { reader ->
                    return fromWords(reader.lineSequence())
                }
            }
        }

        fun fromWords(words: Sequence<String>): PtBrDictionary {
            val rankMap = HashMap<String, Int>(65_536)
            val accentless = HashMap<String, String>(65_536)
            val buckets = Array(MAX_BUCKET_LEN + 1) { ArrayList<String>() }

            var rank = 0
            for (rawLine in words) {
                val w = rawLine.trim().lowercase()
                if (w.length < 2 || rankMap.containsKey(w)) continue
                rankMap[w] = rank

                val stripped = stripPtAccents(w)
                // Mantém sempre a palavra mais frequente (menor rank) para cada forma sem acento
                if (!accentless.containsKey(stripped)) {
                    accentless[stripped] = w
                }

                if (rank < TOP_EDIT2_LIMIT && w.length <= MAX_BUCKET_LEN) {
                    buckets[w.length].add(w)
                }
                rank++
            }
            return PtBrDictionary(rankMap, accentless, buckets)
        }

        fun stripPtAccents(s: String): String {
            val sb = StringBuilder(s.length)
            for (c in s) {
                sb.append(
                    when (c) {
                        'á', 'à', 'â', 'ã', 'ä', 'Á', 'À', 'Â', 'Ã', 'Ä' -> 'a'
                        'é', 'è', 'ê', 'ë', 'É', 'È', 'Ê', 'Ë' -> 'e'
                        'í', 'ì', 'î', 'ï', 'Í', 'Ì', 'Î', 'Ï' -> 'i'
                        'ó', 'ò', 'ô', 'õ', 'ö', 'Ó', 'Ò', 'Ô', 'Õ', 'Ö' -> 'o'
                        'ú', 'ù', 'û', 'ü', 'Ú', 'Ù', 'Û', 'Ü' -> 'u'
                        'ç', 'Ç' -> 'c'
                        else -> c.lowercaseChar()
                    },
                )
            }
            return sb.toString()
        }

        internal fun damerauLevenshteinBounded(a: String, b: String, maxDist: Int): Int {
            val m = a.length
            val n = b.length
            if (abs(m - n) > maxDist) return maxDist + 1
            if (a == b) return 0

            val dp = Array(m + 1) { IntArray(n + 1) }
            for (i in 0..m) dp[i][0] = i
            for (j in 0..n) dp[0][j] = j

            for (i in 1..m) {
                var rowMin = Int.MAX_VALUE
                for (j in 1..n) {
                    val cost = if (a[i - 1] == b[j - 1]) 0 else 1
                    var v = min(
                        min(dp[i - 1][j] + 1, dp[i][j - 1] + 1),
                        dp[i - 1][j - 1] + cost,
                    )
                    if (i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1]) {
                        v = min(v, dp[i - 2][j - 2] + 1)
                    }
                    dp[i][j] = v
                    if (v < rowMin) rowMin = v
                }
                if (rowMin > maxDist) return maxDist + 1
            }
            return dp[m][n]
        }
    }
}
