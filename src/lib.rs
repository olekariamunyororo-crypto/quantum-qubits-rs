//! # quantum_qubits
//!
//! Digital qubits layer for a quantum computer.
//!
//! Physical hardware (dilution refrigerator + superconducting chip)
//! hosts these mathematical objects that live in Hilbert space.
//!
//! This crate provides:
//! - Complex state vectors for n qubits
//! - Common quantum gates (Pauli, Hadamard, Phase, CNOT, …)
//! - A simple circuit builder
//! - Measurement (computational basis)
//!
//! Designed to be readable and educational while remaining usable.
//! Pure standard library – no external dependencies.

pub mod complex;
pub mod state;
pub mod gates;
pub mod circuit;
pub mod error;

pub use complex::Complex;
pub use state::{StateVector, Qubit};
pub use gates::Gate;
pub use circuit::{Circuit, bell_state, ghz_state};
pub use error::QuantumError;
