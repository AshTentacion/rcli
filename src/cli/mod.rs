mod base64;
mod csv;
mod genpass;

use std::path::Path;

use clap::Parser;
pub use csv::OutputFormat;

use crate::cli::{csv::CsvOpts, genpass::GenPassOpts};
pub use base64::{Base64Format, Base64SubCommand};

#[derive(Debug, Parser)]
#[command(name = "rcli", author, version, about, long_about = None)]
pub struct Opts {
    #[command(subcommand)]
    pub cmd: SubCommand,
}

#[derive(Debug, Parser)]
pub enum SubCommand {
    #[command(name = "csv", about = "show csv or convert csv to json")]
    Csv(CsvOpts),
    #[command(name = "genpass", about = "generate random password")]
    GenPass(GenPassOpts),
    #[command(subcommand)]
    Base64(Base64SubCommand),
}

fn verify_input_file(filename: &str) -> Result<String, &'static str> {
    if filename == "-" || Path::new(filename).exists() {
        Ok(filename.into())
    } else {
        Err("Input file does not exist")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verify_input_file() {
        assert_eq!(verify_input_file("-"), Ok("-".into()));
        assert_eq!(verify_input_file("*"), Err("Input file does not exist"));
        assert_eq!(
            verify_input_file("nonexistent.txt"),
            Err("Input file does not exist")
        );
        assert_eq!(verify_input_file("cargo.toml"), Ok("cargo.toml".into()));
    }
}
