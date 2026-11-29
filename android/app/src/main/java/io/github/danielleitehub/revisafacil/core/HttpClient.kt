package io.github.danielleitehub.revisafacil.core

import java.io.ByteArrayOutputStream
import java.io.IOException
import java.io.InputStream
import java.net.HttpURLConnection
import java.net.URL
import java.nio.charset.StandardCharsets

data class HttpResponse(
    val statusCode: Int,
    val body: String,
)

sealed class HttpException(message: String) : IOException(message) {
    class InvalidUrl(msg: String) : HttpException(msg)
    class InvalidHeader(msg: String) : HttpException(msg)
    class Network(msg: String) : HttpException(msg)
    class ResponseTooLarge : HttpException("Resposta HTTP excedeu o limite seguro de 2 MiB")
}

typealias HttpPostFn = (
    url: String,
    headers: Map<String, String>,
    body: ByteArray,
    timeoutMs: Int,
) -> HttpResponse

/**
 * Cliente HTTP nativo minimalista (sem OkHttp/Retrofit) com proteções equivalentes ao WinHTTP:
 * - Redirecionamentos desabilitados (evita vazamento da chave API em redirects)
 * - Validação estrita contra CRLF injection em cabeçalhos
 * - Limite rígido de 2 MiB na leitura da resposta (evita OOM)
 * - Buffer fixo de 8 KiB
 */
object HttpClient {
    private const val MAX_RESPONSE_BYTES = 2 * 1024 * 1024
    private const val READ_CHUNK_SIZE = 8192

    fun validateHeader(name: String, value: String) {
        if (name.isEmpty()) {
            throw HttpException.InvalidHeader("Nome de cabeçalho HTTP vazio")
        }
        val badChar: (Char) -> Boolean = { it == '\r' || it == '\n' || it == '\u0000' }
        if (name.any(badChar) || value.any(badChar)) {
            throw HttpException.InvalidHeader("Cabeçalho HTTP contém caracteres de controle inválidos")
        }
    }

    fun post(
        url: String,
        headers: Map<String, String>,
        body: ByteArray,
        timeoutMs: Int,
    ): HttpResponse {
        val parsed = try {
            URL(url)
        } catch (e: Exception) {
            throw HttpException.InvalidUrl("URL inválida: ${e.message}")
        }

        val scheme = parsed.protocol.lowercase()
        if (scheme != "https" && !(scheme == "http" && isLoopbackHost(parsed.host))) {
            throw HttpException.InvalidUrl("Apenas HTTPS ou HTTP local (localhost/127.0.0.1) são permitidos")
        }

        for ((k, v) in headers) {
            validateHeader(k, v)
        }

        val conn = try {
            (parsed.openConnection() as HttpURLConnection).apply {
                requestMethod = "POST"
                doOutput = true
                doInput = true
                useCaches = false
                instanceFollowRedirects = false
                connectTimeout = timeoutMs.coerceIn(1_000, 60_000)
                readTimeout = timeoutMs.coerceIn(1_000, 60_000)
                setRequestProperty("User-Agent", "RevisaFacil-Android/0.3")
                setFixedLengthStreamingMode(body.size)
                for ((k, v) in headers) {
                    setRequestProperty(k, v)
                }
            }
        } catch (e: Exception) {
            throw HttpException.Network("Falha ao abrir conexão: ${e.message ?: "erro de rede"}")
        }

        return try {
            conn.outputStream.use { os ->
                os.write(body)
                os.flush()
            }
            val code = conn.responseCode
            val stream = if (code in 200..299) conn.inputStream else conn.errorStream
            val text = if (stream != null) readBoundedUtf8(stream) else ""
            HttpResponse(statusCode = code, body = text)
        } catch (e: HttpException) {
            throw e
        } catch (e: Exception) {
            throw HttpException.Network(e.message ?: "Sem conexão com a internet")
        } finally {
            conn.disconnect()
        }
    }

    private fun isLoopbackHost(host: String?): Boolean {
        val h = host?.lowercase() ?: return false
        return h == "localhost" || h == "127.0.0.1" || h == "::1" || h == "[::1]"
    }

    private fun readBoundedUtf8(stream: InputStream): String {
        val out = ByteArrayOutputStream()
        val buf = ByteArray(READ_CHUNK_SIZE)
        var total = 0
        stream.use { input ->
            while (true) {
                val read = input.read(buf)
                if (read <= 0) break
                total += read
                if (total > MAX_RESPONSE_BYTES) {
                    throw HttpException.ResponseTooLarge()
                }
                out.write(buf, 0, read)
            }
        }
        return out.toString(StandardCharsets.UTF_8.name())
    }
}
