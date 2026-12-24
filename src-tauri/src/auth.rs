use argon2::{password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString}, Argon2};
use totp_rs::{Algorithm, Secret, TOTP};

pub fn hash(pw: &str) -> Result<String, String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default().hash_password(pw.as_bytes(), &salt).map(|h| h.to_string()).map_err(|e| e.to_string())
}
pub fn verify(pw: &str, stored: &str) -> bool {
    PasswordHash::new(stored).map(|h| Argon2::default().verify_password(pw.as_bytes(), &h).is_ok()).unwrap_or(false)
}
pub fn new_secret() -> Result<String, String> {
    Ok(Secret::generate_secret().to_encoded().to_string())
}
pub fn totp(secret: &str) -> Result<TOTP, String> {
    let bytes = Secret::Encoded(secret.into()).to_bytes().map_err(|e| format!("{e:?}"))?;
    TOTP::new(Algorithm::SHA1, 6, 1, 30, bytes, Some("IRONVALE AEGIS".into()), "IT-Admin".into()).map_err(|e| e.to_string())
}
