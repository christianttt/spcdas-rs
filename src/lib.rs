pub mod decoder;
pub mod error;
pub mod instruction;
pub mod opcodes;

pub fn disassemble(bytes: &[u8], start_address: u16) -> Result<Vec<instruction::Instruction>, error::SpcdasError> {
    decoder::decode(bytes, start_address)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_disassemble() {
        let bytes = vec![
            0x00,       // NOP
            0x08, 0x10, // OR A,#$10
            0x05, 0x30, 0x02, // OR A,$0230
            0x10, 0xFA, // BPL -6
        ];
        let instructions = disassemble(&bytes, 0x0200).unwrap();
        assert_eq!(instructions.len(), 4);

        assert_eq!(instructions[0].opcode.mnemonic, "NOP");
        assert_eq!(instructions[0].address, 0x0200);
        assert_eq!(instructions[0].bytes, vec![0x00]);

        assert_eq!(instructions[1].opcode.mnemonic, "OR");
        assert_eq!(instructions[1].address, 0x0201);
        assert_eq!(instructions[1].bytes, vec![0x08, 0x10]);
        assert_eq!(instructions[1].operand, 0x10);

        assert_eq!(instructions[2].opcode.mnemonic, "OR");
        assert_eq!(instructions[2].address, 0x0203);
        assert_eq!(instructions[2].bytes, vec![0x05, 0x30, 0x02]);
        assert_eq!(instructions[2].operand, 0x0230);

        assert_eq!(instructions[3].opcode.mnemonic, "BPL");
        assert_eq!(instructions[3].address, 0x0206);
        assert_eq!(instructions[3].bytes, vec![0x10, 0xFA]);
        assert_eq!(instructions[3].operand, 0xFA);

        let output = instructions[3].to_string();
        assert!(output.contains("$0202"));
    }
}
