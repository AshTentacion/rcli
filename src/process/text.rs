use std::{fs, io::Read, path::Path};

use crate::{TextKeyFormat, TextSignFormat, process_genpass, read_data};
use anyhow::{Ok, Result};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use chacha20poly1305::{
    ChaCha20Poly1305, Key,
    aead::{Aead, AeadCore, KeyInit, generic_array::GenericArray},
};
use ed25519_dalek::{Signer, SigningKey, Verifier, VerifyingKey};
use rand::rngs::OsRng;
pub trait TextSign {
    //sign the data from the reader and return the signature
    fn sign(&self, reader: impl Read) -> Result<Vec<u8>>;
}

pub trait TextVerify {
    //verify the data from the reader and return true if the signature is valid
    fn verify(&self, reader: impl Read, sig: &[u8]) -> Result<bool>;
}

pub trait AeadCipher {
    //encrypt the data from the reader and return the ciphertext
    fn encrypt(&self, reader: impl Read) -> Result<Vec<Vec<u8>>>;
    //decrypt the data from the reader and return the plaintext
    fn decrypt(&self, reader: impl Read, nonce: &[u8]) -> Result<String>;
}

pub trait KeyLoader {
    fn load(path: impl AsRef<Path>) -> Result<Self>
    where
        Self: Sized;
}

pub trait KeyGenerator {
    fn generate() -> Result<Vec<Vec<u8>>>;
}

pub struct Blake3 {
    key: [u8; 32],
}

pub struct Chacha {
    cipher: ChaCha20Poly1305,
}

pub struct Ed25519Signer {
    key: SigningKey,
}

pub struct Ed25519Verifier {
    key: VerifyingKey,
}

pub fn process_text_sign(input: &str, key: &str, format: TextSignFormat) -> anyhow::Result<String> {
    let mut reader = read_data(input)?;
    let signed = match format {
        TextSignFormat::Blake3 => {
            let signer = Blake3::load(key)?;
            signer.sign(&mut reader)?
        }
        TextSignFormat::Ed25519 => {
            let signer = Ed25519Signer::load(key)?;
            signer.sign(&mut reader)?
        }
    };
    let signed = URL_SAFE_NO_PAD.encode(&signed);

    Ok(signed)
}

pub fn process_text_verify(
    input: &str,
    key: &str,
    format: TextSignFormat,
    sig: &str,
) -> anyhow::Result<bool> {
    let mut reader = read_data(input)?;
    let sig = URL_SAFE_NO_PAD.decode(sig)?;
    let verified = match format {
        TextSignFormat::Blake3 => {
            let verifier = Blake3::load(key)?;
            verifier.verify(&mut reader, &sig)?
        }
        TextSignFormat::Ed25519 => {
            let verifier = Ed25519Verifier::load(key)?;
            verifier.verify(&mut reader, &sig)?
        }
    };
    Ok(verified)
}

pub fn process_text_encrypt(input: &str, key: &str) -> Result<Vec<Vec<u8>>> {
    let reader = read_data(input)?;
    let chacha = Chacha::load(key)?;
    chacha.encrypt(reader)
}

pub fn process_text_decrypt(input: &str, key: &str, nonce: &str) -> Result<String> {
    let nonce = URL_SAFE_NO_PAD.decode(nonce)?;
    let reader = read_data(input)?;
    let chacha = Chacha::load(key)?;
    let plaintext = chacha.decrypt(reader, &nonce)?;
    Ok(plaintext)
}

pub fn process_text_generate(format: TextKeyFormat) -> Result<Vec<Vec<u8>>> {
    match format {
        TextKeyFormat::Blake3 => Blake3::generate(),
        TextKeyFormat::Ed25519 => Ed25519Signer::generate(),
        TextKeyFormat::Chacha20Poly1305 => Chacha::generate(),
    }
}

impl TextSign for Blake3 {
    fn sign(&self, mut reader: impl Read) -> Result<Vec<u8>> {
        let mut buf = Vec::new();
        reader.read_to_end(&mut buf)?;
        Ok(blake3::keyed_hash(&self.key, &buf).as_bytes().to_vec())
    }
}

impl TextVerify for Blake3 {
    fn verify(&self, mut reader: impl Read, signature: &[u8]) -> Result<bool> {
        let mut buf = Vec::new();
        reader.read_to_end(&mut buf)?;
        let hash = blake3::keyed_hash(&self.key, &buf);
        let hash = hash.as_bytes();
        Ok(hash == signature)
    }
}

impl KeyGenerator for Blake3 {
    fn generate() -> Result<Vec<Vec<u8>>> {
        let key = process_genpass(32, true, true, true, true)?;
        let key = key.as_bytes().to_vec();
        Ok(vec![key])
    }
}

impl TextSign for Ed25519Signer {
    fn sign(&self, mut reader: impl Read) -> Result<Vec<u8>> {
        let mut buf = Vec::new();
        reader.read_to_end(&mut buf)?;
        let sig = self.key.sign(&buf);
        Ok(sig.to_bytes().to_vec())
    }
}

impl TextVerify for Ed25519Verifier {
    fn verify(&self, mut reader: impl Read, sig: &[u8]) -> Result<bool> {
        let mut buf = Vec::new();
        reader.read_to_end(&mut buf)?;
        let sig = ed25519_dalek::Signature::from_bytes(sig.try_into()?);
        let ret = self.key.verify(&buf, &sig).is_ok();
        Ok(ret)
    }
}

impl KeyGenerator for Ed25519Signer {
    fn generate() -> Result<Vec<Vec<u8>>> {
        let mut csprng = OsRng;
        let sk: SigningKey = SigningKey::generate(&mut csprng);
        let pk = sk.verifying_key().to_bytes().to_vec();
        let sk = sk.to_bytes().to_vec();
        Ok(vec![sk, pk])
    }
}

impl KeyGenerator for Chacha {
    fn generate() -> Result<Vec<Vec<u8>>> {
        let key = ChaCha20Poly1305::generate_key(&mut OsRng);
        Ok(vec![key.to_vec()])
    }
}

impl Blake3 {
    pub fn new(key: [u8; 32]) -> Self {
        Self { key }
    }

    pub fn try_new(key: &[u8]) -> Result<Self> {
        let key = &key[..32];
        let key = key.try_into().unwrap();
        Ok(Self::new(key))
    }
}

impl KeyLoader for Blake3 {
    fn load(path: impl AsRef<Path>) -> Result<Self> {
        let key = fs::read(path)?;
        Self::try_new(&key)
    }
}

impl Ed25519Signer {
    pub fn new(key: SigningKey) -> Self {
        Self { key }
    }

    pub fn try_new(key: &[u8]) -> Result<Self> {
        let key = SigningKey::from_bytes(key.try_into()?);
        Ok(Self::new(key))
    }
}

impl KeyLoader for Ed25519Signer {
    fn load(path: impl AsRef<Path>) -> Result<Self> {
        let key = fs::read(path)?;
        Self::try_new(&key)
    }
}

impl Ed25519Verifier {
    pub fn new(key: VerifyingKey) -> Self {
        Self { key }
    }

    pub fn try_new(key: &[u8]) -> Result<Self> {
        let key = VerifyingKey::from_bytes(key.try_into()?)?;
        Ok(Self::new(key))
    }
}

impl KeyLoader for Ed25519Verifier {
    fn load(path: impl AsRef<Path>) -> Result<Self> {
        let key = fs::read(path)?;
        Self::try_new(&key)
    }
}

impl Chacha {
    pub fn new(key: Key) -> Self {
        let cipher = ChaCha20Poly1305::new(&key);
        Self { cipher }
    }

    pub fn try_new(key: &[u8]) -> Result<Self> {
        let key = Key::from_slice(key);
        Ok(Self::new(*key))
    }
}

impl KeyLoader for Chacha {
    fn load(path: impl AsRef<Path>) -> Result<Self> {
        let key = fs::read(path)?;
        Self::try_new(&key)
    }
}

impl AeadCipher for Chacha {
    fn encrypt(&self, mut reader: impl Read) -> Result<Vec<Vec<u8>>> {
        let mut buf = Vec::new();
        reader.read_to_end(&mut buf)?;
        let nonce = ChaCha20Poly1305::generate_nonce(&mut OsRng);
        let ciphertext = self.cipher.encrypt(&nonce, buf.as_ref()).unwrap();
        Ok(vec![ciphertext, nonce.to_vec()])
    }

    fn decrypt(&self, mut reader: impl Read, nonce: &[u8]) -> Result<String> {
        let mut buf = String::new();
        reader.read_to_string(&mut buf)?;
        let buf = buf.trim();
        let nonce = GenericArray::from_slice(nonce);
        let buf = URL_SAFE_NO_PAD.decode(buf)?;
        let plaintext = self.cipher.decrypt(nonce, buf.as_ref()).unwrap();
        Ok(String::from_utf8_lossy(&plaintext).to_string())
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_blake3_sign_verify() -> Result<()> {
        let blake3 = Blake3::load("fixtures/blake3.txt")?;
        let data = b"hello!";
        let sig = blake3.sign(&mut &data[..])?;
        assert!(blake3.verify(&mut &data[..], &sig)?);
        Ok(())
    }

    #[test]
    fn test_ed25519_sign_verify() -> Result<()> {
        let ed25519_signer = Ed25519Signer::load("fixtures/ed25519.sk")?;
        let data = b"hello!";
        let sig = ed25519_signer.sign(&mut &data[..])?;
        let ed25519_verifier = Ed25519Verifier::load("fixtures/ed25519.pk")?;
        assert!(ed25519_verifier.verify(&mut &data[..], &sig)?);
        Ok(())
    }

    #[test]
    fn test_chacha20poly1305_encrypt_decrypt() -> Result<()> {
        let chacha20poly1305_key = Chacha::load("fixtures/chacha20poly1305.txt")?;
        let data = b"hello!";
        let encrypt_ret = chacha20poly1305_key.encrypt(&mut &data[..])?;
        let ciphertext = URL_SAFE_NO_PAD.encode(&encrypt_ret[0]);
        let nonce = URL_SAFE_NO_PAD.encode(&encrypt_ret[1]);
        println!("ciphertext: {}, nonce: {}", ciphertext, nonce);
        let bytes = ciphertext.as_bytes();
        let plaintext = chacha20poly1305_key.decrypt(&mut &bytes[..], &encrypt_ret[1])?;
        println!("plaintext: {}", plaintext);
        assert_eq!(plaintext, "hello!");
        Ok(())
    }
}
