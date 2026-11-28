use std::ffi::c_void;
use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::GetLastError;
use windows::Win32::Networking::WinHttp::{
    WinHttpAddRequestHeaders, WinHttpCloseHandle, WinHttpConnect, WinHttpCrackUrl,
    WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable, WinHttpQueryHeaders,
    WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetTimeouts,
    URL_COMPONENTS, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ADDREQ_FLAG_ADD,
    WINHTTP_ADDREQ_FLAG_REPLACE, WINHTTP_FLAG_SECURE, WINHTTP_OPEN_REQUEST_FLAGS,
    WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
};

#[derive(Debug)]
pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

#[derive(Debug)]
pub enum HttpError {
    Network(String),
    InvalidUrl(String),
}

impl std::fmt::Display for HttpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HttpError::Network(msg) => write!(f, "Erro de rede: {msg}"),
            HttpError::InvalidUrl(msg) => write!(f, "URL inválida: {msg}"),
        }
    }
}

struct WinHttpHandle(*mut c_void);

impl Drop for WinHttpHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Realiza uma requisição HTTP/HTTPS POST usando a pilha nativa WinHTTP do Windows
/// (respeita proxy do sistema e certificados nativos, sem dependências extras de TLS).
pub fn post(
    url: &str,
    headers: &[(&str, &str)],
    body: &[u8],
    timeout_ms: i32,
) -> Result<HttpResponse, HttpError> {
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

    let is_https = comps.nScheme.0 == 2 || url.trim_start().to_ascii_lowercase().starts_with("https://");
    let port = comps.nPort;

    let ua = to_wide("RevisaFacil/0.1");
    let session = unsafe {
        WinHttpOpen(
            PCWSTR(ua.as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        )
    };
    if session.is_null() {
        return Err(HttpError::Network(format!(
            "WinHttpOpen falhou (código {:?})",
            unsafe { GetLastError() }
        )));
    }
    let session = WinHttpHandle(session);

    let connect_timeout = timeout_ms.min(6_000);
    unsafe {
        let _ = WinHttpSetTimeouts(
            session.0,
            connect_timeout,
            connect_timeout,
            timeout_ms,
            timeout_ms,
        );
    }

    let connect = unsafe { WinHttpConnect(session.0, PCWSTR(host_wide.as_ptr()), port, 0) };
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

    let mut response_bytes = Vec::new();
    loop {
        let mut available: u32 = 0;
        unsafe {
            WinHttpQueryDataAvailable(request.0, &mut available)
                .map_err(|e| HttpError::Network(format!("Falha ao verificar dados: {e}")))?;
        }
        if available == 0 {
            break;
        }
        let mut chunk = vec![0u8; available as usize];
        let mut read: u32 = 0;
        unsafe {
            WinHttpReadData(
                request.0,
                chunk.as_mut_ptr() as *mut c_void,
                available,
                &mut read,
            )
            .map_err(|e| HttpError::Network(format!("Falha ao ler resposta: {e}")))?;
        }
        if read == 0 {
            break;
        }
        response_bytes.extend_from_slice(&chunk[..read as usize]);
    }

    let body = String::from_utf8_lossy(&response_bytes).into_owned();
    Ok(HttpResponse {
        status: status_code as u16,
        body,
    })
}
