#[derive(Debug, Clone, Copy)]
pub struct Config {
    pub show_addr: bool,
    pub show_hex: bool,
    pub resolve_rel: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            show_addr: true,
            show_hex: true,
            resolve_rel: true,
        }
    }
}

#[derive(Debug)]
pub struct Spc {
    pub mem: [u8; 65536],
    pub pc: u16,
    pub stop: u16,
    pub config: Config,
}

impl Spc {
    pub fn new(config: Config, start_pc: u16, stop_addr: u16) -> Self {
        Spc {
            mem: [0xFF; 65536],
            pc: start_pc,
            stop: stop_addr,
            config,
        }
    }

    pub fn load_rom(&mut self, data: &[u8], load_addr: u16) {
        let start = load_addr as usize;
        if start >= self.mem.len() {
            return;
        }
        let end = (start + data.len()).min(self.mem.len());
        let len_to_copy = end - start;
        self.mem[start..end].copy_from_slice(&data[..len_to_copy]);
    }

    pub fn read_byte(&self, addr: u16) -> u8 {
        self.mem[addr as usize]
    }

    pub fn read_word(&self, addr: u16) -> u16 {
        let lo = self.read_byte(addr);
        let hi = self.read_byte(addr.wrapping_add(1));
        u16::from_le_bytes([lo, hi])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_word_is_little_endian() {
        let mut spc = Spc::new(Config::default(), 0, 0);
        spc.load_rom(&[0x34, 0x12], 0x1000);
        assert_eq!(spc.read_word(0x1000), 0x1234);
    }

    #[test]
    fn read_word_wraps_at_end_of_memory() {
        let mut spc = Spc::new(Config::default(), 0, 0);
        spc.load_rom(&[0xAB], 0xFFFF);
        spc.load_rom(&[0xCD], 0x0000);
        assert_eq!(spc.read_word(0xFFFF), 0xCDAB);
    }

    #[test]
    fn load_rom_copies_bytes_at_offset() {
        let mut spc = Spc::new(Config::default(), 0, 0);
        spc.load_rom(&[0x11, 0x22, 0x33], 0x2000);
        assert_eq!(spc.read_byte(0x2000), 0x11);
        assert_eq!(spc.read_byte(0x2001), 0x22);
        assert_eq!(spc.read_byte(0x2002), 0x33);
    }
}
