use windows::core::PCWSTR;
use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::Security::Cryptography::{
    CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
};

const DPAPI_PREFIX: &str = "dpapi:";

fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0F) as usize] as char);
    }
    out
}

fn decode_hex(s: &str) -> Option<Vec<u8>> {
    let bytes = s.as_bytes();
    if bytes.len() % 2 != 0 {
        return None;
    }
    let val = |c: u8| -> Option<u8> {
        match c {
            b'0'..=b'9' => Some(c - b'0'),
            b'a'..=b'f' => Some(c - b'a' + 10),
            b'A'..=b'F' => Some(c - b'A' + 10),
            _ => None,
        }
    };
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.chunks_exact(2) {
        let hi = val(pair[0])?;
        let lo = val(pair[1])?;
        out.push((hi << 4) | lo);
    }
    Some(out)
}

/// Criptografa um segredo usando a Windows DPAPI vinculada ao usuário atual do Windows.
pub fn protect_secret(plain: &str) -> Result<String, String> {
    let trimmed = plain.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    if trimmed.starts_with(DPAPI_PREFIX) {
        return Ok(trimmed.to_string());
    }

    let mut plain_bytes = trimmed.as_bytes().to_vec();
    let in_blob = CRYPT_INTEGER_BLOB {
        cbData: plain_bytes.len() as u32,
        pbData: plain_bytes.as_mut_ptr(),
    };
    let mut out_blob = CRYPT_INTEGER_BLOB::default();

    let res = unsafe {
        CryptProtectData(
            &in_blob,
            PCWSTR::null(),
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
    };

    // Zera o buffer temporário em memória
    for b in &mut plain_bytes {
        *b = 0;
    }

    res.map_err(|e| format!("DPAPI CryptProtectData falhou: {e}"))?;

    let protected = unsafe {
        let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
        let hex = encode_hex(slice);
        let _ = LocalFree(HLOCAL(out_blob.pbData as *mut _));
        hex
    };

    Ok(format!("{DPAPI_PREFIX}{protected}"))
}

/// Descriptografa um segredo protegido via DPAPI. Mantém compatibilidade com chaves legadas em texto puro.
pub fn unprotect_secret(stored: &str) -> (String, bool) {
    let trimmed = stored.trim();
    if trimmed.is_empty() {
        return (String::new(), false);
    }
    let Some(hex) = trimmed.strip_prefix(DPAPI_PREFIX) else {
        // Formato legado em texto puro — sinaliza para migrar para DPAPI ao salvar
        return (trimmed.to_string(), true);
    };

    let Some(mut cipher) = decode_hex(hex) else {
        return (String::new(), false);
    };
    let in_blob = CRYPT_INTEGER_BLOB {
        cbData: cipher.len() as u32,
        pbData: cipher.as_mut_ptr(),
    };
    let mut out_blob = CRYPT_INTEGER_BLOB::default();

    let res = unsafe {
        CryptUnprotectData(
            &in_blob,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
    };

    if res.is_err() || out_blob.pbData.is_null() {
        return (String::new(), false);
    }

    let plain = unsafe {
        let slice = std::slice::from_raw_parts_mut(out_blob.pbData, out_blob.cbData as usize);
        let text = String::from_utf8_lossy(slice).into_owned();
        for b in slice.iter_mut() {
            *b = 0;
        }
        let _ = LocalFree(HLOCAL(out_blob.pbData as *mut _));
        text
    };

    (plain, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpapi_roundtrips_secret_and_hides_plaintext() {
        let sample = "AIzaSyTestKey1234567890";
        let encrypted = protect_secret(sample).expect("DPAPI protect should succeed on Windows");
        assert!(encrypted.starts_with(DPAPI_PREFIX));
        assert!(!encrypted.contains(sample));

        let (decrypted, was_legacy) = unprotect_secret(&encrypted);
        assert_eq!(decrypted, sample);
        assert!(!was_legacy);
    }

    #[test]
    fn unprotect_handles_legacy_plaintext() {
        let (plain, was_legacy) = unprotect_secret("AIzaLegacyPlaintext");
        assert_eq!(plain, "AIzaLegacyPlaintext");
        assert!(was_legacy);
    }
}
