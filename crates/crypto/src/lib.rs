//! Established cryptographic primitives. Callers define protocol signing contexts.
#![forbid(unsafe_code)]

use ed25519_dalek::{Signature, VerifyingKey};

pub type Digest = [u8; 32];

pub fn hash(bytes: &[u8]) -> Digest {
    *blake3::hash(bytes).as_bytes()
}

/// Construct a streaming commitment bound to a static, application-specific context.
pub fn commitment(context: &'static str) -> blake3::Hasher {
    blake3::Hasher::new_derive_key(context)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyError {
    InvalidKey,
    InvalidSignature,
}

pub fn verify_ed25519(
    public_key: &[u8; 32],
    message: &[u8],
    signature: &[u8; 64],
) -> Result<(), VerifyError> {
    let key = VerifyingKey::from_bytes(public_key).map_err(|_| VerifyError::InvalidKey)?;
    key.verify_strict(message, &Signature::from_bytes(signature))
        .map_err(|_| VerifyError::InvalidSignature)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex<const N: usize>(input: &str) -> [u8; N] {
        assert_eq!(input.len(), N * 2);
        std::array::from_fn(|i| u8::from_str_radix(&input[2 * i..2 * i + 2], 16).unwrap())
    }

    #[test]
    fn known_blake3_empty_digest() {
        assert_eq!(
            hash(b""),
            hex("af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262")
        );
    }

    #[test]
    fn rfc8032_vector_and_malformed_signature() {
        let key = hex("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a");
        let signature = hex(concat!(
            "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e06522490155",
            "5fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b"
        ));
        assert_eq!(verify_ed25519(&key, b"", &signature), Ok(()));
        assert!(verify_ed25519(&key, b"changed", &signature).is_err());
        assert!(verify_ed25519(&key, b"", &[255; 64]).is_err());
        assert!(verify_ed25519(&[0; 32], b"", &signature).is_err());
    }
}
