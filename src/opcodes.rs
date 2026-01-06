use crate::instruction::AddressingMode;
use once_cell::sync::Lazy;

#[derive(Clone, Copy)]
pub struct Opcode {
    pub code: u8,
    pub mnemonic: &'static str,
    pub length: u8,
    pub mode: AddressingMode,
}

const INVALID_OPCODE: Opcode = Opcode {
    code: 0,
    mnemonic: "INVALID",
    length: 1,
    mode: AddressingMode::Implied,
};

pub static OPCODES: Lazy<[Opcode; 256]> = Lazy::new(|| {
    let mut opcodes = [INVALID_OPCODE; 256];
    let defined_opcodes = [
        Opcode { code: 0x00, mnemonic: "NOP", length: 1, mode: AddressingMode::Implied },
        Opcode { code: 0x01, mnemonic: "TCALL", length: 1, mode: AddressingMode::Implied },
        Opcode { code: 0x02, mnemonic: "SET0", length: 2, mode: AddressingMode::DirectPage },
        Opcode { code: 0x03, mnemonic: "BBS0", length: 3, mode: AddressingMode::DirectPageBitRelative },
        Opcode { code: 0x04, mnemonic: "OR", length: 2, mode: AddressingMode::DirectPage },
        Opcode { code: 0x05, mnemonic: "OR", length: 3, mode: AddressingMode::Absolute },
        Opcode { code: 0x06, mnemonic: "OR", length: 1, mode: AddressingMode::Indirect },
        Opcode { code: 0x07, mnemonic: "OR", length: 2, mode: AddressingMode::IndirectX },
        Opcode { code: 0x08, mnemonic: "OR", length: 2, mode: AddressingMode::Immediate },
        Opcode { code: 0x09, mnemonic: "OR", length: 3, mode: AddressingMode::DirectPageToDirectPage },
        Opcode { code: 0x0A, mnemonic: "OR1", length: 3, mode: AddressingMode::MemoryBit },
        Opcode { code: 0x0B, mnemonic: "ASL", length: 2, mode: AddressingMode::DirectPage },
        Opcode { code: 0x0C, mnemonic: "ASL", length: 3, mode: AddressingMode::Absolute },
        Opcode { code: 0x0D, mnemonic: "PUSH", length: 1, mode: AddressingMode::Implied },
        Opcode { code: 0x0E, mnemonic: "TSET1", length: 3, mode: AddressingMode::Absolute },
        Opcode { code: 0x0F, mnemonic: "BRK", length: 1, mode: AddressingMode::Implied },
        Opcode { code: 0x10, mnemonic: "BPL", length: 2, mode: AddressingMode::Relative },
    ];

    for opcode in defined_opcodes.iter() {
        opcodes[opcode.code as usize] = *opcode;
    }

    opcodes
});
