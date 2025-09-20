use core::fmt;
use std::{fmt::Display, path::PathBuf, str::FromStr};

use anyhow::Result;
use clap::Parser;

use super::{verify_file, verify_path};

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
