use base64::prelude::*;

pub const DPAPI_ENTROPY: &[u8] = b"DahoraApp-clipboard-history-v1";

#[cfg(windows)]
pub fn dpapi_encrypt_bytes(data: &[u8], entropy: &[u8]) -> Result<Vec<u8>, String> {
    use windows::Win32::Foundation::*;
    use windows::Win32::Security::Cryptography::*;

    let mut data_in = CRYPT_INTEGER_BLOB {
        cbData: data.len() as u32,
        pbData: data.as_ptr() as *mut u8,
    };
    let mut entropy_blob = CRYPT_INTEGER_BLOB {
        cbData: entropy.len() as u32,
        pbData: entropy.as_ptr() as *mut u8,
    };
    let mut data_out = CRYPT_INTEGER_BLOB::default();

    unsafe {
        CryptProtectData(
            &mut data_in,
            None,
            Some(&mut entropy_blob),
            None,
            None,
            0,
            &mut data_out,
        )
        .map_err(|e| format!("CryptProtectData error: {e}"))?;

        let slice = std::slice::from_raw_parts(data_out.pbData, data_out.cbData as usize);
        let result = slice.to_vec();
        let _ = LocalFree(HLOCAL(data_out.pbData as _));
        Ok(result)
    }
}

#[cfg(windows)]
pub fn dpapi_decrypt_bytes(blob: &[u8], entropy: &[u8]) -> Result<Vec<u8>, String> {
    use windows::Win32::Foundation::*;
    use windows::Win32::Security::Cryptography::*;

    let mut data_in = CRYPT_INTEGER_BLOB {
        cbData: blob.len() as u32,
        pbData: blob.as_ptr() as *mut u8,
    };
    let mut entropy_blob = CRYPT_INTEGER_BLOB {
        cbData: entropy.len() as u32,
        pbData: entropy.as_ptr() as *mut u8,
    };
    let mut data_out = CRYPT_INTEGER_BLOB::default();

    unsafe {
        CryptUnprotectData(
            &mut data_in,
            None,
            Some(&mut entropy_blob),
            None,
            None,
            0,
            &mut data_out,
        )
        .map_err(|e| format!("CryptUnprotectData error: {e}"))?;

        let slice = std::slice::from_raw_parts(data_out.pbData, data_out.cbData as usize);
        let result = slice.to_vec();
        let _ = LocalFree(HLOCAL(data_out.pbData as _));
        Ok(result)
    }
}

#[cfg(not(windows))]
pub fn dpapi_encrypt_bytes(data: &[u8], _entropy: &[u8]) -> Result<Vec<u8>, String> {
    Ok(data.to_vec())
}

#[cfg(not(windows))]
pub fn dpapi_decrypt_bytes(blob: &[u8], _entropy: &[u8]) -> Result<Vec<u8>, String> {
    Ok(blob.to_vec())
}

pub fn encrypt_to_base64(data: &[u8]) -> Result<String, String> {
    let encrypted = dpapi_encrypt_bytes(data, DPAPI_ENTROPY)?;
    Ok(BASE64_STANDARD.encode(encrypted))
}

pub fn decrypt_from_base64(b64: &str) -> Result<Vec<u8>, String> {
    let decoded = BASE64_STANDARD
        .decode(b64.trim())
        .map_err(|e| format!("Base64 decode error: {e}"))?;
    dpapi_decrypt_bytes(&decoded, DPAPI_ENTROPY)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dpapi_roundtrip() {
        let sample = b"Teste de criptografia com DPAPI";
        let b64 = encrypt_to_base64(sample).expect("encrypt ok");
        let decrypted = decrypt_from_base64(&b64).expect("decrypt ok");
        assert_eq!(sample.as_slice(), decrypted.as_slice());
    }
}
