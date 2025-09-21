use clap::Parser;

use crate::{CmdExecutor, process_genpass};
use zxcvbn::zxcvbn;

#[derive(Debug, Parser)]
pub struct GenPassOpts {
    #[arg(short, long, default_value_t = 16)]
    pub length: u8,

    #[arg(long, default_value_t = false)]
    pub uppercase: bool,

    #[arg(long, default_value_t = false)]
    pub lowercase: bool,

    #[arg(long, default_value_t = false)]
    pub number: bool,

    #[arg(long, default_value_t = false)]
    pub symbol: bool,
}

impl CmdExecutor for GenPassOpts {
    async fn execute(self) -> anyhow::Result<()> {
        let password = process_genpass(
            self.length,
            self.uppercase,
            self.lowercase,
            self.number,
            self.symbol,
        )?;
        print!("{}", password);

        let estimate = zxcvbn(&password, &[]);
        eprintln!("Password strength: {}", estimate.score());
        Ok(())
    }
}
