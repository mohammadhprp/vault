use totp_rs::{Algorithm, Secret, TOTP};
use url::Url;

pub fn generate(raw: &str, now: u64) -> Option<(String, u64)> {
    let raw = raw.trim();
    let mut secret = raw.to_owned();
    let (mut algo, mut digits, mut period) = (Algorithm::SHA1, 6, 30);
    if let Some(key) = raw.strip_prefix("steam://") {
        secret = key.into();
        algo = Algorithm::Steam;
    } else if raw.starts_with("otpauth://") {
        let url = Url::parse(raw).ok()?;
        if url.host_str() != Some("totp") {
            return None;
        }
        secret.clear();
        for (k, v) in url.query_pairs() {
            match k.as_ref() {
                "secret" => secret = v.into_owned(),
                "algorithm" => {
                    algo = match v.to_ascii_uppercase().as_str() {
                        "SHA1" => Algorithm::SHA1,
                        "SHA256" => Algorithm::SHA256,
                        "SHA512" => Algorithm::SHA512,
                        _ => return None,
                    }
                }
                "digits" => digits = v.parse().ok()?,
                "period" => period = v.parse().ok()?,
                _ => {}
            }
        }
    }
    secret.retain(|c| !c.is_whitespace());
    let bytes = Secret::Encoded(secret.trim_end_matches('=').to_ascii_uppercase())
        .to_bytes()
        .ok()?;
    if !crate::core::valid_otp(digits, period, bytes.len()) {
        return None;
    }
    if algo == Algorithm::Steam {
        digits = 5
    }
    let generator = TOTP::new_unchecked(algo, digits, 0, period, bytes);
    Some((generator.generate(now), period - now % period))
}

#[test]
fn rfc6238() {
    let key = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
    assert_eq!(
        generate(&format!("otpauth://totp?secret={key}&digits=8"), 59),
        Some(("94287082".into(), 1))
    );
    assert_eq!(generate(key, 59).unwrap().0, "287082");
    assert!(generate("otpauth://hotp?secret=test", 59).is_none());
    assert_eq!(generate(&format!("steam://{key}"), 59).unwrap().0.len(), 5);
}
