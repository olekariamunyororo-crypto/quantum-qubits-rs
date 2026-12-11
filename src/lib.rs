//! # quantum_qubits
//!
//! Full software stack for a quantum computer simulation.
//!
//! ```text
//! ┌─────────────────────────────────────┐
//! │  Error Correction layer         NEW │  ← 3-qubit bit-flip code + recovery
//! ├─────────────────────────────────────┤
//! │  Application / Demo layer           │  ← Teleportation, Bell test, Grover stats
//! ├─────────────────────────────────────┤
//! │  Visualization layer                │  ← Bloch vectors, probability bars, ASCII circuits
//! ├─────────────────────────────────────┤
//! │  Noise & Realism layer              │  ← decoherence, gate & readout errors
//! ├─────────────────────────────────────┤
//! │  Algorithms layer                   │  ← Teleportation, Grover, Deutsch-Jozsa…
//! ├─────────────────────────────────────┤
//! │  Digital qubits                     │  ← StateVector, Gates, Circuit
//! ├─────────────────────────────────────┤
//! │  Physical hardware (visualized)     │  ← dilution refrigerator + chip
//! └─────────────────────────────────────┘
//! ```

pub mod complex;
pub mod state;
pub mod gates;
pub mod circuit;
pub mod algorithms;
pub mod noise;
pub mod viz;
pub mod apps;
pub mod error_correction;
pub mod error;

pub use complex::Complex;
pub use state::{StateVector, Qubit};
pub use gates::Gate;
pub use circuit::{Circuit, bell_state, ghz_state};
pub use algorithms::{
    teleportation_circuit, deutsch_jozsa_constant, deutsch_jozsa_balanced,
    grover_2qubit, ghz, qft_2, most_probable,
};
pub use noise::{NoiseModel, run_noisy, noisy_measure, apply_gate_noise};
pub use viz::{bloch_vector, print_bloch, probability_bars, circuit_ascii, state_report};
pub use apps::{teleportation_demo, grover_success_rate, bell_correlation_demo, full_demo};
pub use error_correction::{encode_bit_flip, bit_flip_correct, bit_flip_demo};
pub use error::QuantumError;
