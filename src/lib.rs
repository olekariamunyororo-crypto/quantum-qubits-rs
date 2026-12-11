//! # quantum_qubits
//!
//! Digital qubits + Algorithms layer for a quantum computer.
//!
//! Stack:
//! 1. Physical hardware (dilution refrigerator + chip)
//! 2. Digital qubits (state vectors, gates, circuits)  ← this crate core
//! 3. Algorithms (teleportation, Grover, Deutsch-Jozsa, GHZ, QFT) ← this module

pub mod complex;
pub mod state;
pub mod gates;
pub mod circuit;
pub mod algorithms;
pub mod error;

pub use complex::Complex;
pub use state::{StateVector, Qubit};
pub use gates::Gate;
pub use circuit::{Circuit, bell_state, ghz_state};
pub use algorithms::{
    teleportation_circuit, deutsch_jozsa_constant, deutsch_jozsa_balanced,
    grover_2qubit, ghz, qft_2, most_probable,
};
pub use error::QuantumError;
