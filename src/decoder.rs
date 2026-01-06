use crate::error::SpcdasError;
use crate::instruction::Instruction;
use crate::opcodes::OPCODES;

pub fn decode(bytes: &[u8], start_address: u16) -> Result<Vec<Instruction>, SpcdasError> {
    let mut instructions = Vec::new();
    let mut pc = 0;

    while pc < bytes.len() {
        let opcode = &OPCODES[bytes[pc] as usize];
        if pc + opcode.length as usize > bytes.len() {
            return Err(SpcdasError::Decode((start_address as usize + pc) as u16));
        }

        let instruction_bytes = &bytes[pc..pc + opcode.length as usize];
        let operand = match opcode.length {
            2 => instruction_bytes[1] as u16,
            3 => u16::from_le_bytes([instruction_bytes[1], instruction_bytes[2]]),
            _ => 0,
        };

        instructions.push(Instruction {
            address: (start_address as usize + pc) as u16,
            opcode,
            bytes: instruction_bytes.to_vec(),
            operand,
        });

        pc += opcode.length as usize;
    }

    Ok(instructions)
}
