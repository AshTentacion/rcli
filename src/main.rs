use std::fs;

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use clap::Parser;
use rcli::{
    Base64SubCommand, HttpSubCommand, Opts, SubCommand, TextKeyFormat, TextSubCommand, process_csv,
    process_decode, process_encode, process_genpass, process_http_serve, process_text_decrypt,
    process_text_encrypt, process_text_generate, process_text_sign, process_text_verify,
};
use zxcvbn::zxcvbn;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    let opts = Opts::parse();
    match opts.cmd {
        SubCommand::Csv(opts) => {
            let output = if let Some(output) = opts.output {
                output.clone()
            } else {
                format!("output.{}", opts.format)
            };
            process_csv(&opts.input, output, opts.format)?
        }
        SubCommand::GenPass(opts) => {
            let password = process_genpass(
                opts.length,
                opts.uppercase,
                opts.lowercase,
                opts.number,
                opts.symbol,
            )?;
            print!("{}", password);

            let estimate = zxcvbn(&password, &[]);
            eprintln!("Password strength: {}", estimate.score());
        }
        SubCommand::Base64(subcmd) => match subcmd {
            Base64SubCommand::Encode(opts) => {
                let encode = process_encode(&opts.input, opts.format)?;
                println!("{}", encode);
            }
            Base64SubCommand::Decode(opts) => {
                let decode = process_decode(&opts.input, opts.format)?;
                let decode = String::from_utf8(decode)?;
                println!("{}", decode);
            }
        },
        SubCommand::Text(subcmd) => match subcmd {
            TextSubCommand::Sign(opts) => {
                let sig = process_text_sign(&opts.input, &opts.key, opts.format)?;
                println!("{}", sig);
            }
            TextSubCommand::Verify(opts) => {
                let verified = process_text_verify(&opts.input, &opts.key, opts.format, &opts.sig)?;
                println!("{}", verified);
            }
            TextSubCommand::Encrypt(opts) => {
                let encrypt_ret = process_text_encrypt(&opts.input, &opts.key)?;
                let ciphertext = URL_SAFE_NO_PAD.encode(&encrypt_ret[0]);
                let nonce = URL_SAFE_NO_PAD.encode(&encrypt_ret[1]);
                println!("ciphertext: {}, nonce: {}", ciphertext, nonce);
            }

            TextSubCommand::Decrypt(opts) => {
                let plaintext = process_text_decrypt(&opts.input, &opts.key, &opts.nonce)?;
                println!("plaintext: {}", plaintext);
            }
            TextSubCommand::Key(opts) => {
                let key = process_text_generate(opts.format)?;
                match opts.format {
                    TextKeyFormat::Blake3 => {
                        let name = opts.output.join("blake3.txt");
                        fs::write(name, &key[0])?;
                    }
                    TextKeyFormat::Ed25519 => {
                        let name = &opts.output;
                        fs::write(name.join("ed25519.sk"), &key[0])?;
                        fs::write(name.join("ed25519.pk"), &key[1])?;
                    }
                    TextKeyFormat::Chacha20Poly1305 => {
                        let name = opts.output.join("chacha20poly1305.txt");
                        fs::write(name, &key[0])?;
                    }
                }
            }
        },
        SubCommand::Http(subcmd) => match subcmd {
            HttpSubCommand::Serve(opts) => process_http_serve(opts.dir, opts.port).await?,
        },
    }
    Ok(())
}
