use thiserror::Error;

#[derive(Error, Debug)]
pub enum SpcdasError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Decode error at 0x{0:04x}")]
    Decode(u16),
}
