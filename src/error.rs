use std::fmt;

#[derive(Debug)]
pub enum QuantumError {
    InvalidQubitCount(usize),
    QubitIndexOutOfRange(usize, usize),
    InvalidStateLength(usize),
    GateQubitMismatch(usize, usize),
    MeasurementError(String),
}

impl fmt::Display for QuantumError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QuantumError::InvalidQubitCount(n) => write!(f, "Invalid number of qubits: {}", n),
            QuantumError::QubitIndexOutOfRange(idx, n) => {
                write!(f, "Qubit index {} out of range for {}-qubit system", idx, n)
            }
            QuantumError::InvalidStateLength(len) => {
                write!(f, "State vector length {} is not a power of two", len)
            }
            QuantumError::GateQubitMismatch(needed, have) => {
                write!(f, "Gate requires {} qubits but system has {}", needed, have)
            }
            QuantumError::MeasurementError(msg) => write!(f, "Measurement failed: {}", msg),
        }
    }
}

impl std::error::Error for QuantumError {}

pub type Result<T> = std::result::Result<T, QuantumError>;
