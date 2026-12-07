use crate::{key_material::KeyMaterial, purpose::Purpose, sealer_error::SealerError};
use base64::{engine::general_purpose::STANDARD_NO_PAD, Engine as _};
use chacha20poly1305::{
    aead::{Aead, Payload},
    Key, KeyInit, XChaCha20Poly1305, XNonce,
};

const TEXT_PREFIX: &str = "enc1:";
const FILE_MAGIC: &[u8; 8] = b"MOSSENC1";
const AAD_DOMAIN: &[u8] = b"medioss.v1\0";
const FORMAT_VERSION: u8 = 0x01;
const NONCE_LENGTH: usize = 24;
const TAG_LENGTH: usize = 16;

pub struct Sealer;

impl Sealer {
    pub fn build_aad(purpose: Purpose, user_id: u64, record_id: u64) -> Vec<u8> {
        let mut aad = Vec::new();
        aad.extend_from_slice(AAD_DOMAIN);
        aad.extend_from_slice(purpose.as_str().as_bytes());
        aad.extend_from_slice(&user_id.to_be_bytes());
        aad.extend_from_slice(&record_id.to_be_bytes());
        aad
    }

    pub fn seal_text(
        key: &impl KeyMaterial,
        purpose: Purpose,
        user_id: u64,
        record_id: u64,
        plaintext: &str,
    ) -> Result<String, SealerError> {
        let ciphertext_bytes =
            Self::seal_bytes(key, purpose, user_id, record_id, plaintext.as_bytes())?;
        Ok(format!(
            "{TEXT_PREFIX}{}",
            STANDARD_NO_PAD.encode(&ciphertext_bytes)
        ))
    }

    pub fn open_text(
        key: &impl KeyMaterial,
        purpose: Purpose,
        user_id: u64,
        record_id: u64,
        sealed_text: &str,
    ) -> Result<String, SealerError> {
        let b64_part = sealed_text
            .strip_prefix(TEXT_PREFIX)
            .ok_or(SealerError::InvalidFormat)?;
        let bytes = STANDARD_NO_PAD.decode(b64_part)?;
        let decrypted_bytes = Self::open_bytes(key, purpose, user_id, record_id, &bytes)?;
        let text = String::from_utf8(decrypted_bytes)?;
        Ok(text)
    }

    /// Whether the text is a whole sealed envelope: the prefix, a base64 body
    /// long enough for the version, nonce and tag, and the known version. It
    /// checks the shape only and never opens the value.
    pub fn is_well_formed_text(stored: &str) -> bool {
        let Some(body) = stored.strip_prefix(TEXT_PREFIX) else {
            return false;
        };
        STANDARD_NO_PAD.decode(body).is_ok_and(|bytes| {
            bytes.len() >= 1 + NONCE_LENGTH + TAG_LENGTH && bytes[0] == FORMAT_VERSION
        })
    }

    pub fn seal_bytes(
        key: &impl KeyMaterial,
        purpose: Purpose,
        user_id: u64,
        record_id: u64,
        plaintext: &[u8],
    ) -> Result<Vec<u8>, SealerError> {
        let xkey =
            Key::try_from(key.key_bytes().as_slice()).map_err(|_| SealerError::InvalidFormat)?;
        let cipher = XChaCha20Poly1305::new(&xkey);

        // Nonces come from the operating-system RNG (getrandom), never a seeded generator.
        let mut nonce_bytes = [0u8; NONCE_LENGTH];
        getrandom::getrandom(&mut nonce_bytes).map_err(|_| SealerError::Random)?;
        let nonce =
            XNonce::try_from(nonce_bytes.as_slice()).map_err(|_| SealerError::InvalidFormat)?;

        let aad = Self::build_aad(purpose, user_id, record_id);
        let payload = Payload {
            msg: plaintext,
            aad: &aad,
        };

        let ciphertext_with_tag = cipher.encrypt(&nonce, payload)?;

        let mut body = Vec::with_capacity(1 + NONCE_LENGTH + ciphertext_with_tag.len());
        body.push(FORMAT_VERSION);
        body.extend_from_slice(&nonce_bytes);
        body.extend_from_slice(&ciphertext_with_tag);

        Ok(body)
    }

    pub fn open_bytes(
        key: &impl KeyMaterial,
        purpose: Purpose,
        user_id: u64,
        record_id: u64,
        sealed_body: &[u8],
    ) -> Result<Vec<u8>, SealerError> {
        if sealed_body.len() < 1 + NONCE_LENGTH + TAG_LENGTH {
            return Err(SealerError::InvalidFormat);
        }
        let version = sealed_body[0];
        if version != FORMAT_VERSION {
            return Err(SealerError::UnsupportedVersion(version));
        }

        let (nonce_bytes, ciphertext_with_tag) = sealed_body[1..].split_at(NONCE_LENGTH);

        let xkey =
            Key::try_from(key.key_bytes().as_slice()).map_err(|_| SealerError::InvalidFormat)?;
        let cipher = XChaCha20Poly1305::new(&xkey);
        let nonce = XNonce::try_from(nonce_bytes).map_err(|_| SealerError::InvalidFormat)?;

        let aad = Self::build_aad(purpose, user_id, record_id);
        let payload = Payload {
            msg: ciphertext_with_tag,
            aad: &aad,
        };

        let plaintext = cipher.decrypt(&nonce, payload)?;
        Ok(plaintext)
    }

    pub fn seal_file(
        key: &impl KeyMaterial,
        purpose: Purpose,
        user_id: u64,
        record_id: u64,
        plaintext: &[u8],
    ) -> Result<Vec<u8>, SealerError> {
        let body = Self::seal_bytes(key, purpose, user_id, record_id, plaintext)?;
        let mut file_bytes = Vec::with_capacity(FILE_MAGIC.len() + body.len());
        file_bytes.extend_from_slice(FILE_MAGIC);
        file_bytes.extend_from_slice(&body);
        Ok(file_bytes)
    }

    pub fn open_file(
        key: &impl KeyMaterial,
        purpose: Purpose,
        user_id: u64,
        record_id: u64,
        file_bytes: &[u8],
    ) -> Result<Vec<u8>, SealerError> {
        if !file_bytes.starts_with(FILE_MAGIC) {
            return Err(SealerError::InvalidMagic);
        }
        Self::open_bytes(
            key,
            purpose,
            user_id,
            record_id,
            &file_bytes[FILE_MAGIC.len()..],
        )
    }
}

#[cfg(test)]
#[path = "sealer.tests.rs"]
mod tests;
