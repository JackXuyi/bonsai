//! PKCE S256 + OAuth `state`（plan-mcp-parity M4）。

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use sha2::{Digest, Sha256};

#[derive(Debug, Clone)]
pub struct PkcePair {
    pub verifier: String,
    pub challenge: String,
}

pub fn generate_pkce() -> Result<PkcePair, String> {
    let verifier = random_urlsafe(32)?;
    let mut hasher = Sha256::new();
    hasher.update(verifier.as_bytes());
    let challenge = URL_SAFE_NO_PAD.encode(hasher.finalize());
    Ok(PkcePair {
        verifier,
        challenge,
    })
}

pub fn generate_state() -> Result<String, String> {
    random_urlsafe(24)
}

fn random_urlsafe(nbytes: usize) -> Result<String, String> {
    let mut buf = vec![0u8; nbytes];
    getrandom::fill(&mut buf).map_err(|e| format!("oauth_rng: {e}"))?;
    Ok(URL_SAFE_NO_PAD.encode(buf))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_challenge_is_s256() {
        let pair = generate_pkce().unwrap();
        assert!(pair.verifier.len() >= 32);
        let mut hasher = Sha256::new();
        hasher.update(pair.verifier.as_bytes());
        assert_eq!(pair.challenge, URL_SAFE_NO_PAD.encode(hasher.finalize()));
        assert_ne!(generate_state().unwrap(), generate_state().unwrap());
    }
}
