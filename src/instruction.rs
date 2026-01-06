use crate::instruction::AddressingMode::{Absolute, AbsoluteX, AbsoluteY, DirectPage, DirectPageBitRelative, DirectPageToDirectPage, DirectPageX, DirectPageY, Immediate, Implied, Indirect, IndirectX, IndirectY, MemoryBit, Relative};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressingMode {
    Implied,
    Immediate,
    DirectPage,
    Absolute,
    DirectPageX,
    DirectPageY,
    AbsoluteX,
    AbsoluteY,
    IndirectX,
    IndirectY,
    Indirect,
    IndirectAutoInc,
    Relative,
    DirectPageBit,
    DirectPageBitRelative,
    MemoryBit,
    MemoryBitNegated,
    DirectPageToDirectPage,
    DirectPageImmediate,
    DirectPageRelative,
    DirectPageXRelative,
    ImpliedRelative,
    TCall,
    PCall,
    Brk,
}

pub struct Instruction {
    pub address: u16,
    pub opcode: &'static crate::opcodes::Opcode,
    pub bytes: Vec<u8>,
    pub operand: u16,
}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let bytes_str = self
            .bytes
            .iter()
            .map(|b| format!("{:02X}", b))
            .collect::<Vec<String>>()
            .join(" ");

        let operand_str = match self.opcode.mode {
            Implied => String::new(),
            Immediate => format!("#${:02X}", self.operand as u8),
            DirectPage => format!("${:02X}", self.operand as u8),
            Absolute => format!("${:04X}", self.operand),
            DirectPageX => format!("${:02X},X", self.operand as u8),
            DirectPageY => format!("${:02X},Y", self.operand as u8),
            AbsoluteX => format!("${:04X},X", self.operand),
            AbsoluteY => format!("${:04X},Y", self.operand),
            Indirect => format!("(${:02X})", self.operand as u8),
            IndirectX => format!("(${:02X},X)", self.operand as u8),
            IndirectY => format!("(${:02X}),Y", self.operand as u8),
            Relative => {
                let offset = self.operand as i8;
                let target = self.address.wrapping_add(self.opcode.length as u16).wrapping_add(offset as u16);
                format!("${:04X}", target)
            }
            DirectPageBitRelative => {
                let offset = self.bytes[2] as i8;
                let target = self.address.wrapping_add(self.opcode.length as u16).wrapping_add(offset as u16);
                format!("${:02X}, ${:04X}", self.bytes[1], target)
            }
            DirectPageToDirectPage => {
                format!("${:02X}, ${:02X}", self.bytes[2], self.bytes[1])
            }
            MemoryBit => {
                let bit = (self.operand >> 13) & 0x7;
                format!("${:04X}.{}", self.operand & 0x1FFF, bit)
            }
            _ => String::from("?"),
        };

        write!(
            f,
            "{:04X}  {: <8} {: <5} {}",
            self.address, bytes_str, self.opcode.mnemonic, operand_str
        )
    }
}
