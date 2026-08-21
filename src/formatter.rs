use crate::instruction::{DecodedInstruction, DecodedOperand};
use crate::spc::{Config, Spc};

pub fn format_instruction(instr: &DecodedInstruction, spc: &Spc) -> String {
    let prefix = format_prefix(instr, spc);
    let disassembly = format_disassembly(instr, &spc.config);
    format!("{}{}", prefix, disassembly).trim_end().to_string()
}

fn format_prefix(instr: &DecodedInstruction, spc: &Spc) -> String {
    let mut prefix = String::new();
    let config = &spc.config;
    if config.show_addr {
        prefix.push_str(&format!("{:04x}: ", instr.address));
    }
    if config.show_hex {
        let mut hex_part = String::new();
        let len = instr.definition.len as usize;
        for i in 0..len {
            let byte = spc.read_byte(instr.address.wrapping_add(i as u16));
            hex_part.push_str(&format!("{:02x} ", byte));
        }
        prefix.push_str(&format!("{:<10}", hex_part));
    }
    prefix
}

fn format_rel_target(pc: u16, len: u8, offset: i8, resolve: bool) -> String {
    if resolve {
        let target = pc
            .wrapping_add(len as u16)
            .wrapping_add(offset as i16 as u16);
        format!("${:04x}", target)
    } else {
        format!("${:02x}", offset as u8)
    }
}

fn substitute_template(
    template: &str,
    operand: &DecodedOperand,
    pc: u16,
    len: u8,
    resolve_rel: bool,
) -> String {
    let byte = |v: u8| format!("${:02x}", v);
    let word = |v: u16| format!("${:04x}", v);

    match operand {
        DecodedOperand::None | DecodedOperand::Indirect | DecodedOperand::IndirectAutoInc => {
            template.to_string()
        }
        DecodedOperand::Byte(v)
        | DecodedOperand::Direct(v)
        | DecodedOperand::DirectX(v)
        | DecodedOperand::DirectY(v)
        | DecodedOperand::IndirectX(v)
        | DecodedOperand::IndirectY(v)
        | DecodedOperand::PCall(v)
        | DecodedOperand::DirectBit { addr: v } => template.replace("{b}", &byte(*v)),
        DecodedOperand::Absolute(v)
        | DecodedOperand::AbsoluteX(v)
        | DecodedOperand::AbsoluteY(v) => template.replace("{w}", &word(*v)),
        DecodedOperand::Relative(offset) => {
            let target = format_rel_target(pc, len, *offset, resolve_rel);
            template.replace("{rel}", &target)
        }
        DecodedOperand::DirectBitRelative { addr, offset }
        | DecodedOperand::DirectRelative { addr, offset }
        | DecodedOperand::DirectXRelative { addr, offset } => {
            let target = format_rel_target(pc, len, *offset, resolve_rel);
            template
                .replace("{b}", &byte(*addr))
                .replace("{rel}", &target)
        }
        DecodedOperand::MemoryBit { addr, bit } => template
            .replace("{w}", &word(*addr))
            .replace("{bit}", &format!("{}", bit)),
        DecodedOperand::DpToDp { dest, src } => template
            .replace("{dest}", &byte(*dest))
            .replace("{src}", &byte(*src)),
        DecodedOperand::DpImm { addr, imm } => template
            .replace("{addr}", &byte(*addr))
            .replace("{imm}", &byte(*imm)),
        DecodedOperand::TCall(n) => template.replace("{n}", &format!("{}", n)),
    }
}

fn format_disassembly(instr: &DecodedInstruction, config: &Config) -> String {
    let mne = instr.definition.mnemonic;
    let operand_str = substitute_template(
        instr.definition.operand_template,
        &instr.operand,
        instr.address,
        instr.definition.len,
        config.resolve_rel,
    );
    if operand_str.is_empty() {
        mne.to_string()
    } else {
        format!("{:<5} {}", mne, operand_str)
    }
}
