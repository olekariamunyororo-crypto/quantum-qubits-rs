//! # quantum_qubits
//!
//! Full software stack for a quantum computer simulation.
//!
//! ```text
//! ┌─────────────────────────────────────┐
//! │  Stabilizer + Surface Code      NEW │  ← Pauli algebra, d=3 surface-code decoder
//! ├─────────────────────────────────────┤
//! │  Error Correction (Shor etc.)       │
//! ├─────────────────────────────────────┤
//! │  Application / Demo layer           │
//! ├─────────────────────────────────────┤
//! │  Visualization layer                │
//! ├─────────────────────────────────────┤
//! │  Noise & Realism layer              │
//! ├─────────────────────────────────────┤
//! │  Algorithms layer                   │
//! ├─────────────────────────────────────┤
//! │  Digital qubits                     │
//! ├─────────────────────────────────────┤
//! │  Physical hardware                  │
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
pub mod stabilizer;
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
pub use error_correction::{
    encode_bit_flip, bit_flip_correct, bit_flip_demo,
    encode_phase_flip, phase_flip_correct, phase_flip_demo,
    encode_shor, shor_correct, shor_demo,
    surface_code_sketch_demo, stronger_codes_demo,
};
pub use stabilizer::{
    Pauli, PauliString, StabilizerCode, surface_code_d3, surface_d3_decode, stabilizer_demo,
};
pub use error::QuantumError;
