use anyhow::Result;
use clap::Parser;
use spcdas::disassemble;
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[clap(author, version, about, long_about = None)]
struct Cli {
    #[clap(value_parser)]
    input: PathBuf,

    #[clap(short, long, value_parser, default_value = "0000")]
    start: String,

    #[clap(short, long, action)]
    header: bool,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let start_address = u16::from_str_radix(cli.start.trim_start_matches("0x"), 16)?;

    let mut bytes = fs::read(cli.input)?;
    if cli.header {
        bytes.drain(0..256);
    }

    let instructions = disassemble(&bytes, start_address)?;

    for instruction in instructions {
        println!("{}", instruction);
    }

    Ok(())
}
