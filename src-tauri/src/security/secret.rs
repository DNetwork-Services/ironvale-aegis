//! Protects the authenticator secret with Windows DPAPI (bound to the Windows account).
#[cfg(windows)]
mod dpapi {
    use windows_sys::Win32::{Foundation::LocalFree, Security::Cryptography::*};

    pub fn run(data: &[u8], protect: bool) -> Result<Vec<u8>, String> {
        let input = CRYPT_INTEGER_BLOB {
            cbData: data.len() as u32,
            pbData: data.as_ptr() as *mut u8,
        };
        let mut out = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: std::ptr::null_mut(),
        };
        // SAFETY: input outlives the call; out is allocated by Windows and freed below.
        unsafe {
            let ok = if protect {
                CryptProtectData(
                    &input,
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null(),
                    0,
                    &mut out,
                )
            } else {
                CryptUnprotectData(
                    &input,
                    std::ptr::null_mut(),
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null(),
                    0,
                    &mut out,
                )
            };
            if ok == 0 {
                return Err("Windows data protection failed".into());
            }
            let bytes = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
            LocalFree(out.pbData.cast());
            Ok(bytes)
        }
    }
}

pub fn seal(plain: &str) -> Result<String, String> {
    #[cfg(windows)]
    {
        let bytes = dpapi::run(plain.as_bytes(), true)?;
        return Ok(format!(
            "dp:{}",
            bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()
        ));
    }
    #[allow(unreachable_code)]
    Ok(plain.to_string())
}
/// Values saved by older versions are returned unchanged.
pub fn open(stored: &str) -> Result<String, String> {
    let Some(hex) = stored.strip_prefix("dp:") else {
        return Ok(stored.to_string());
    };
    #[cfg(windows)]
    {
        let bytes = (0..hex.len())
            .step_by(2)
            .map(|i| {
                hex.get(i..i + 2)
                    .and_then(|h| u8::from_str_radix(h, 16).ok())
                    .ok_or("Corrupt secret")
            })
            .collect::<Result<Vec<u8>, _>>()?;
        return String::from_utf8(dpapi::run(&bytes, false)?).map_err(|e| e.to_string());
    }
    #[allow(unreachable_code)]
    {
        let _ = hex;
        Err("This secret was protected on Windows".into())
    }
}
