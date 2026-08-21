use spcdas_rs::{cli, decoder, formatter, spc};

use clap::Parser;
use std::error::Error;
use std::fs;
use std::io::{BufWriter, Write};

fn parse_hex_arg(name: &str, value: &str) -> Result<u16, String> {
    cli::parse_hex(value)
        .map_err(|e| format!("invalid hex value for --{} '{}': {}", name, value, e))
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = cli::Args::parse();

    let load_addr = parse_hex_arg("load", &args.load)?;
    let start_pc = match &args.pc {
        Some(pc_str) => parse_hex_arg("pc", pc_str)?,
        None => load_addr,
    };

    let rom_bytes = fs::read(&args.input_file)
        .map_err(|e| format!("could not read input file '{}': {}", args.input_file, e))?;

    let stop_addr = if args.stop.eq_ignore_ascii_case("eof") {
        load_addr.wrapping_add(rom_bytes.len() as u16)
    } else {
        parse_hex_arg("stop", &args.stop)?
    };

    let config = spc::Config {
        show_addr: !args.no_addr,
        show_hex: !args.no_hex,
        resolve_rel: !args.no_rel_resolve,
    };

    let mut spc = spc::Spc::new(config, start_pc, stop_addr);
    spc.load_rom(&rom_bytes, load_addr);

    let output = fs::File::create(&args.output_file)
        .map_err(|e| format!("could not create output file '{}': {}", args.output_file, e))?;
    let mut writer = BufWriter::new(output);

    while spc.pc != spc.stop {
        let pc = spc.pc;
        match decoder::decode_one(&spc, pc) {
            Ok(instr) => {
                let line = formatter::format_instruction(&instr, &spc);
                writeln!(writer, "{}", line)?;
                spc.pc = spc.pc.wrapping_add(instr.definition.len as u16);
            }
            Err(e) => {
                writeln!(
                    writer,
                    "{:04x}: db {:02x}    ; unknown opcode",
                    e.pc, e.opcode
                )?;
                spc.pc = spc.pc.wrapping_add(1);
            }
        }
    }

    Ok(())
}
