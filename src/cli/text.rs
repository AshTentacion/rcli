use core::fmt;
use std::{fmt::Display, path::PathBuf, str::FromStr};

use anyhow::{Ok, Result};
use clap::Parser;
use tokio::fs;

use super::{verify_file, verify_path};
use crate::{
    CmdExecutor, process_text_decrypt, process_text_encrypt, process_text_generate,
    process_text_sign, process_text_verify,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

#[derive(Debug, Parser)]
pub enum TextSubCommand {
    #[command(name = "sign", about = "sign a message with a private/shared key")]
    Sign(TextSignOpts),
    #[command(name = "verify", about = "verify a signed message")]
    Verify(TextVerifyOpts),
    #[command(name = "encrypt", about = "encrypt a message with key")]
    Encrypt(TextEncryptOpts),
    #[command(name = "decrypt", about = "decrypt a message with key")]
    Decrypt(TextDecryptOpts),
    #[command(name = "key", about = "generate a new key")]
    Key(TextKeyGenerateOpts),
}

#[derive(Debug, Parser)]
pub struct TextSignOpts {
    #[arg(short, long, value_parser = verify_file, default_value = "-")]
    pub input: String,
    #[arg(short, long, value_parser = verify_file)]
    pub key: String,
    #[arg(long, value_parser = parse_format, default_value = "blake3")]
    pub format: TextSignFormat,
}

#[derive(Debug, Parser)]
pub struct TextVerifyOpts {
    #[arg(short, long, value_parser = verify_file, default_value = "-")]
    pub input: String,
    #[arg(short, long, value_parser = verify_file)]
    pub key: String,
    #[arg(long, value_parser = parse_format, default_value = "blake3")]
    pub format: TextSignFormat,
    #[arg(short, long)]
    pub sig: String,
}

#[derive(Debug, Parser)]
pub struct TextEncryptOpts {
    #[arg(short, long, value_parser = verify_file, default_value = "-")]
    pub input: String,
    #[arg(short, long, value_parser = verify_file)]
    pub key: String,
}

#[derive(Debug, Parser)]
pub struct TextDecryptOpts {
    #[arg(short, long, value_parser = verify_file, default_value = "-")]
    pub input: String,
    #[arg(short, long, value_parser = verify_file)]
    pub key: String,
    #[arg(long)]
    pub nonce: String,
}

#[derive(Debug, Parser)]
pub struct TextKeyGenerateOpts {
    #[arg(long, value_parser = parse_key_format, default_value = "blake3")]
    pub format: TextKeyFormat,
    #[arg(short, long, value_parser = verify_path)]
    pub output: PathBuf,
}

#[derive(Debug, Clone, Copy)]
pub enum TextSignFormat {
    Blake3,
    Ed25519,
}

impl CmdExecutor for TextSubCommand {
    async fn execute(self) -> anyhow::Result<()> {
        match self {
            TextSubCommand::Sign(opts) => opts.execute().await,
            TextSubCommand::Verify(opts) => opts.execute().await,
            TextSubCommand::Encrypt(opts) => opts.execute().await,
            TextSubCommand::Decrypt(opts) => opts.execute().await,
            TextSubCommand::Key(opts) => opts.execute().await,
        }
    }
}

impl CmdExecutor for TextSignOpts {
    async fn execute(self) -> anyhow::Result<()> {
        let sig = process_text_sign(&self.input, &self.key, self.format)?;
        println!("{}", sig);
        Ok(())
    }
}

impl CmdExecutor for TextVerifyOpts {
    async fn execute(self) -> anyhow::Result<()> {
        let verified = process_text_verify(&self.input, &self.key, self.format, &self.sig)?;
        println!("{}", verified);
        Ok(())
    }
}

impl CmdExecutor for TextEncryptOpts {
    async fn execute(self) -> anyhow::Result<()> {
        let encrypt_ret = process_text_encrypt(&self.input, &self.key)?;
        let ciphertext = URL_SAFE_NO_PAD.encode(&encrypt_ret[0]);
        let nonce = URL_SAFE_NO_PAD.encode(&encrypt_ret[1]);
        println!("ciphertext: {}, nonce: {}", ciphertext, nonce);
        Ok(())
    }
}

impl CmdExecutor for TextDecryptOpts {
    async fn execute(self) -> anyhow::Result<()> {
        let plaintext = process_text_decrypt(&self.input, &self.key, &self.nonce)?;
        println!("plaintext: {}", plaintext);
        Ok(())
    }
}

impl CmdExecutor for TextKeyGenerateOpts {
    async fn execute(self) -> anyhow::Result<()> {
        let key = process_text_generate(self.format)?;
        match self.format {
            TextKeyFormat::Blake3 => {
                let name = self.output.join("blake3.txt");
                fs::write(name, &key[0]).await?;
            }
            TextKeyFormat::Ed25519 => {
                let name = &self.output;
                fs::write(name.join("ed25519.sk"), &key[0]).await?;
                fs::write(name.join("ed25519.pk"), &key[1]).await?;
            }
            TextKeyFormat::Chacha20Poly1305 => {
                let name = self.output.join("chacha20poly1305.txt");
                fs::write(name, &key[0]).await?;
            }
        }
        Ok(())
    }
}

fn parse_format(format: &str) -> Result<TextSignFormat, anyhow::Error> {
    format.parse()
}

impl FromStr for TextSignFormat {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "blake3" => Ok(TextSignFormat::Blake3),
            "ed25519" => Ok(TextSignFormat::Ed25519),
            _ => Err(anyhow::anyhow!("invalid format")),
        }
    }
}

impl From<TextSignFormat> for &'static str {
    fn from(f: TextSignFormat) -> Self {
        match f {
            TextSignFormat::Blake3 => "blake3",
            TextSignFormat::Ed25519 => "ed25519",
        }
    }
}

impl Display for TextSignFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", Into::<&str>::into(*self))
    }
}

#[derive(Debug, Clone, Copy)]
pub enum TextKeyFormat {
    Blake3,
    Ed25519,
    Chacha20Poly1305,
}

fn parse_key_format(format: &str) -> Result<TextKeyFormat, anyhow::Error> {
    format.parse()
}

impl FromStr for TextKeyFormat {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "blake3" => Ok(TextKeyFormat::Blake3),
            "ed25519" => Ok(TextKeyFormat::Ed25519),
            "chacha20poly1305" => Ok(TextKeyFormat::Chacha20Poly1305),
            _ => Err(anyhow::anyhow!("invalid format")),
        }
    }
}

impl From<TextKeyFormat> for &'static str {
    fn from(f: TextKeyFormat) -> Self {
        match f {
            TextKeyFormat::Blake3 => "blake3",
            TextKeyFormat::Ed25519 => "ed25519",
            TextKeyFormat::Chacha20Poly1305 => "chacha20poly1305",
        }
    }
}

impl Display for TextKeyFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", Into::<&str>::into(*self))
    }
}
