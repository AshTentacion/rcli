mod opts;
mod process;

pub use opts::{Opts, SubCommand};
pub use process::{Player, process_csv, process_genpass};
