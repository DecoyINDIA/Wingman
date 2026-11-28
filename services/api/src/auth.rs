use crate::{Result, ServiceError};
use axum::http::HeaderMap;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

/// Only a hash of an owner-generated 256-bit token is kept by the service.
/// Deliberately does not implement Debug or Serialize.
pub struct Auth {
    digest: [u8; 32],
}

impl Auth {
    pub fn from_sha256_hex(value: &str) -> Result<Self> {
        let digest = decode_hex(value).ok_or(ServiceError::Config)?;
        Ok(Self { digest })
    }

    pub fn from_env() -> Result<Self> {
        let hash = std::env::var("WINGMAN_AUTH_TOKEN_SHA256").map_err(|_| ServiceError::Config)?;
        Self::from_sha256_hex(&hash)
    }

    pub(crate) fn authorized(&self, headers: &HeaderMap) -> bool {
        let mut values = headers.get_all(axum::http::header::AUTHORIZATION).iter();
        let Some(header) = values.next() else {
            return false;
        };
        if values.next().is_some() {
            return false;
        }
        let Ok(text) = header.to_str() else {
            return false;
        };
        let Some(token) = text.strip_prefix("Bearer ") else {
            return false;
        };
        if decode_hex(token).is_none() {
            return false;
        }
        let candidate: [u8; 32] = Sha256::digest(token.as_bytes()).into();
        bool::from(candidate.ct_eq(&self.digest))
    }
}

fn decode_hex(text: &str) -> Option<[u8; 32]> {
    if text.len() != 64 {
        return None;
    }
    let mut result = [0; 32];
    for (index, pair) in text.as_bytes().as_chunks::<2>().0.iter().enumerate() {
        fn digit(byte: u8) -> Option<u8> {
            match byte {
                b'0'..=b'9' => Some(byte - b'0'),
                b'a'..=b'f' => Some(byte - b'a' + 10),
                b'A'..=b'F' => Some(byte - b'A' + 10),
                _ => None,
            }
        }
        result[index] = digit(pair[0])? * 16 + digit(pair[1])?;
    }
    Some(result)
}

#[cfg(test)]
pub(crate) fn fixture_auth() -> Auth {
    let digest: [u8; 32] = Sha256::digest("a".repeat(64).as_bytes()).into();
    Auth { digest }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refuses_missing_short_wrong_and_duplicate_tokens() {
        let auth = fixture_auth();
        let mut headers = HeaderMap::new();
        assert!(!auth.authorized(&headers));
        for token in ["short".into(), "b".repeat(64), "g".repeat(64)] {
            headers.insert("authorization", format!("Bearer {token}").parse().unwrap());
            assert!(!auth.authorized(&headers));
        }
        headers.insert(
            "authorization",
            format!("Bearer {}", "a".repeat(64)).parse().unwrap(),
        );
        assert!(auth.authorized(&headers));
        headers.append("authorization", "Bearer duplicate".parse().unwrap());
        assert!(!auth.authorized(&headers));
    }
    #[test]
    fn rejects_nonhash_configuration() {
        assert!(Auth::from_sha256_hex("password").is_err());
        assert!(Auth::from_sha256_hex(&"x".repeat(64)).is_err());
        assert!(Auth::from_sha256_hex(&"0".repeat(64)).is_ok());
    }
}
