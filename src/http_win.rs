use std::ffi::c_void;
use std::sync::OnceLock;
use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::GetLastError;
use windows::Win32::Networking::WinHttp::{
    WinHttpAddRequestHeaders, WinHttpCloseHandle, WinHttpConnect, WinHttpCrackUrl, WinHttpOpen,
    WinHttpOpenRequest, WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData,
    WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetOption, WinHttpSetTimeouts,
    URL_COMPONENTS, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ADDREQ_FLAG_ADD,
    WINHTTP_ADDREQ_FLAG_REPLACE, WINHTTP_FLAG_SECURE, WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2,
    WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_3, WINHTTP_OPEN_REQUEST_FLAGS,
    WINHTTP_OPTION_REDIRECT_POLICY, WINHTTP_OPTION_REDIRECT_POLICY_NEVER,
    WINHTTP_OPTION_SECURE_PROTOCOLS, WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
};

/// Limite máximo de resposta HTTP (2 MiB) para evitar consumo abusivo de memória.
const MAX_RESPONSE_BYTES: usize = 2 * 1024 * 1024;
const READ_CHUNK_SIZE: usize = 8192;

#[derive(Debug)]
pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

#[derive(Debug)]
pub enum HttpError {
    Network(String),
    InvalidUrl(String),
    InvalidHeader(String),
    ResponseTooLarge,
}

impl std::fmt::Display for HttpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HttpError::Network(msg) => write!(f, "Erro de rede: {msg}"),
            HttpError::InvalidUrl(msg) => write!(f, "URL inválida: {msg}"),
            HttpError::InvalidHeader(msg) => write!(f, "Cabeçalho inválido: {msg}"),
            HttpError::ResponseTooLarge => write!(f, "Resposta do servidor excedeu o limite seguro"),
        }
    }
}

struct WinHttpHandle(*mut c_void);
unsafe impl Send for WinHttpHandle {}
unsafe impl Sync for WinHttpHandle {}

impl Drop for WinHttpHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

/// Reutiliza uma sessão WinHTTP global para aproveitar pool de conexões TLS/HTTP keep-alive
/// (reduz latência de chamadas subsequentes à API Gemini em ~150–300 ms).
fn shared_session() -> Result<*mut c_void, HttpError> {
    static SESSION: OnceLock<WinHttpHandle> = OnceLock::new();
    if let Some(h) = SESSION.get() {
        return Ok(h.0);
    }

    let ua = to_wide("RevisaFacil/0.2");
    let raw = unsafe {
        WinHttpOpen(
            PCWSTR(ua.as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        )
    };
    if raw.is_null() {
        return Err(HttpError::Network(format!(
            "WinHttpOpen falhou (código {:?})",
            unsafe { GetLastError() }
        )));
    }

    // Força TLS 1.2 / TLS 1.3 (desabilita protocolos obsoletos)
    let protocols: u32 = WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2 | WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_3;
    unsafe {
        let _ = WinHttpSetOption(
            Some(raw),
            WINHTTP_OPTION_SECURE_PROTOCOLS,
            Some(std::slice::from_raw_parts(
                (&protocols as *const u32) as *const u8,
                std::mem::size_of::<u32>(),
            )),
        );
    }

    let handle = SESSION.get_or_init(|| WinHttpHandle(raw));
    if handle.0 != raw {
        unsafe {
            let _ = WinHttpCloseHandle(raw);
        }
    }
    Ok(handle.0)
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Valida cabeçalhos contra injeção CRLF (`\r`, `\n`, `\0`).
fn validate_header(name: &str, value: &str) -> Result<(), HttpError> {
    if name.is_empty()
        || name
            .bytes()
            .any(|b| b <= 0x20 || b >= 0x7F || matches!(b, b':' | b'\r' | b'\n'))
    {
        return Err(HttpError::InvalidHeader(format!(
            "Nome de cabeçalho inválido: {name}"
        )));
    }
    if value.bytes().any(|b| matches!(b, b'\r' | b'\n' | 0)) {
        return Err(HttpError::InvalidHeader(
            "Valor do cabeçalho contém quebras de linha proibidas".to_string(),
        ));
    }
    Ok(())
}

/// Realiza uma requisição HTTP/HTTPS POST usando a pilha nativa WinHTTP do Windows
/// (TLS 1.2/1.3, sem redirecionamentos automáticos, pool de conexões e limite seguro de leitura).
pub fn post(
    url: &str,
    headers: &[(&str, &str)],
    body: &[u8],
    timeout_ms: i32,
) -> Result<HttpResponse, HttpError> {
    for (k, v) in headers {
        validate_header(k, v)?;
    }

    let url_wide = to_wide(url);
    let mut host_buf = vec![0u16; 256];
    let mut path_buf = vec![0u16; 2048];

    let mut comps = URL_COMPONENTS {
        dwStructSize: std::mem::size_of::<URL_COMPONENTS>() as u32,
        lpszHostName: PWSTR(host_buf.as_mut_ptr()),
        dwHostNameLength: host_buf.len() as u32,
        lpszUrlPath: PWSTR(path_buf.as_mut_ptr()),
        dwUrlPathLength: path_buf.len() as u32,
        ..Default::default()
    };

    unsafe {
        WinHttpCrackUrl(&url_wide[..url_wide.len() - 1], 0, &mut comps)
            .map_err(|e| HttpError::InvalidUrl(format!("{e}")))?;
    }

    // Aceita exclusivamente HTTP (1) ou HTTPS (2)
    if comps.nScheme.0 != 1 && comps.nScheme.0 != 2 {
        return Err(HttpError::InvalidUrl(
            "Apenas esquemas http:// ou https:// são permitidos".to_string(),
        ));
    }

    let host_len = comps.dwHostNameLength as usize;
    let path_len = comps.dwUrlPathLength as usize;
    if host_len == 0 {
        return Err(HttpError::InvalidUrl("Host vazio na URL".to_string()));
    }

    let mut host_wide = host_buf[..host_len].to_vec();
    host_wide.push(0);

    let path_wide = if path_len == 0 {
        to_wide("/")
    } else {
        let mut v = path_buf[..path_len].to_vec();
        v.push(0);
        v
    };

    let is_https = comps.nScheme.0 == 2;
    let port = comps.nPort;
    let session = shared_session()?;

    let connect = unsafe { WinHttpConnect(session, PCWSTR(host_wide.as_ptr()), port, 0) };
    if connect.is_null() {
        return Err(HttpError::Network(format!(
            "WinHttpConnect falhou (código {:?})",
            unsafe { GetLastError() }
        )));
    }
    let connect = WinHttpHandle(connect);

    let verb = to_wide("POST");
    let flags = if is_https {
        WINHTTP_FLAG_SECURE
    } else {
        WINHTTP_OPEN_REQUEST_FLAGS(0)
    };
    let request = unsafe {
        WinHttpOpenRequest(
            connect.0,
            PCWSTR(verb.as_ptr()),
            PCWSTR(path_wide.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            flags,
        )
    };
    if request.is_null() {
        return Err(HttpError::Network(format!(
            "WinHttpOpenRequest falhou (código {:?})",
            unsafe { GetLastError() }
        )));
    }
    let request = WinHttpHandle(request);

    // Timeout por requisição (thread-safe em sessão compartilhada) + bloqueio de redirects
    let connect_timeout = timeout_ms.clamp(500, 6_000);
    let rw_timeout = timeout_ms.clamp(1_000, 60_000);
    let no_redirect: u32 = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
    unsafe {
        let _ = WinHttpSetTimeouts(
            request.0,
            connect_timeout,
            connect_timeout,
            rw_timeout,
            rw_timeout,
        );
        let _ = WinHttpSetOption(
            Some(request.0),
            WINHTTP_OPTION_REDIRECT_POLICY,
            Some(std::slice::from_raw_parts(
                (&no_redirect as *const u32) as *const u8,
                std::mem::size_of::<u32>(),
            )),
        );
    }

    if !headers.is_empty() {
        let mut header_str = String::new();
        for (k, v) in headers {
            header_str.push_str(k);
            header_str.push_str(": ");
            header_str.push_str(v);
            header_str.push_str("\r\n");
        }
        let header_wide = to_wide(&header_str);
        unsafe {
            WinHttpAddRequestHeaders(
                request.0,
                &header_wide[..header_wide.len() - 1],
                WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE,
            )
            .map_err(|e| HttpError::Network(format!("Falha ao definir headers: {e}")))?;
        }
    }

    unsafe {
        let body_ptr = if body.is_empty() {
            None
        } else {
            Some(body.as_ptr() as *const c_void)
        };
        WinHttpSendRequest(
            request.0,
            None,
            body_ptr,
            body.len() as u32,
            body.len() as u32,
            0,
        )
        .map_err(|e| HttpError::Network(format!("Falha ao conectar/enviar: {e}")))?;

        WinHttpReceiveResponse(request.0, std::ptr::null_mut())
            .map_err(|e| HttpError::Network(format!("Sem resposta do servidor: {e}")))?;
    }

    let mut status_code: u32 = 0;
    let mut status_size = std::mem::size_of::<u32>() as u32;
    unsafe {
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&mut status_code as *mut u32) as *mut c_void),
            &mut status_size,
            std::ptr::null_mut(),
        )
        .map_err(|e| HttpError::Network(format!("Falha ao ler status HTTP: {e}")))?;
    }

    let mut response_bytes = Vec::with_capacity(4096);
    let mut chunk = [0u8; READ_CHUNK_SIZE];
    loop {
        let mut available: u32 = 0;
        unsafe {
            WinHttpQueryDataAvailable(request.0, &mut available)
                .map_err(|e| HttpError::Network(format!("Falha ao verificar dados: {e}")))?;
        }
        if available == 0 {
            break;
        }
        let to_read = (available as usize).min(READ_CHUNK_SIZE) as u32;
        let mut read: u32 = 0;
        unsafe {
            WinHttpReadData(
                request.0,
                chunk.as_mut_ptr() as *mut c_void,
                to_read,
                &mut read,
            )
            .map_err(|e| HttpError::Network(format!("Falha ao ler resposta: {e}")))?;
        }
        if read == 0 {
            break;
        }
        if response_bytes.len() + (read as usize) > MAX_RESPONSE_BYTES {
            return Err(HttpError::ResponseTooLarge);
        }
        response_bytes.extend_from_slice(&chunk[..read as usize]);
    }

    let body = String::from_utf8_lossy(&response_bytes).into_owned();
    Ok(HttpResponse {
        status: status_code as u16,
        body,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_crlf_header_injection() {
        assert!(validate_header("x-goog-api-key", "AIza123\r\nX-Evil: 1").is_err());
        assert!(validate_header("x-goog-api-key", "AIza123\nEvil").is_err());
        assert!(validate_header("Bad:Header", "val").is_err());
        assert!(validate_header("x-goog-api-key", "AIza_valid-Key.123").is_ok());
    }
}
