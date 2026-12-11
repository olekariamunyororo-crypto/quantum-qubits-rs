//! Noise & Realism layer
//!
//! Ideal digital qubits live in a perfect Hilbert space.
//! Real hardware (the cryostat) suffers from decoherence, gate errors,
//! and imperfect readout. This module injects those imperfections.

use crate::complex::Complex;
use crate::error::Result;
use crate::state::{Qubit, StateVector};

/// Simple noise model parameters that approximate a real superconducting device.
#[derive(Debug, Clone)]
pub struct NoiseModel {
    /// Probability of a bit-flip (X) error after a gate
    pub gate_error_rate: f64,
    /// Probability of a phase-flip (Z) error
    pub phase_error_rate: f64,
    /// T1 relaxation time factor (higher = more relaxation toward |0\u{27e9})
    pub relaxation_strength: f64,
    /// Readout error: probability of flipping the measured bit
    pub readout_error: f64,
}

impl Default for NoiseModel {
    fn default() -> Self {
        // Roughly typical values for a modern superconducting processor
        Self {
            gate_error_rate: 0.005,      // 0.5 %
            phase_error_rate: 0.003,
            relaxation_strength: 0.01,
            readout_error: 0.02,         // 2 %
        }
    }
}

impl NoiseModel {
    pub fn ideal() -> Self {
        Self {
            gate_error_rate: 0.0,
            phase_error_rate: 0.0,
            relaxation_strength: 0.0,
            readout_error: 0.0,
        }
    }

    pub fn realistic() -> Self {
        Self::default()
    }

    pub fn noisy() -> Self {
        Self {
            gate_error_rate: 0.02,
            phase_error_rate: 0.015,
            relaxation_strength: 0.05,
            readout_error: 0.05,
        }
    }
}

/// Apply a probabilistic Pauli error to a single qubit.
fn apply_pauli_error(state: &mut StateVector, qubit: Qubit, p_x: f64, p_z: f64) -> Result<()> {
    static mut SEED: u64 = 42;
    let r1 = unsafe {
        SEED = SEED.wrapping_mul(1103515245).wrapping_add(12345);
        (SEED >> 16) as f64 / 65536.0
    };
    let r2 = unsafe {
        SEED = SEED.wrapping_mul(1103515245).wrapping_add(12345);
        (SEED >> 16) as f64 / 65536.0
    };

    if r1 < p_x {
        let m = [
            [Complex::ZERO, Complex::ONE],
            [Complex::ONE, Complex::ZERO],
        ];
        state.apply_single_qubit_gate(qubit, m)?;
    }
    if r2 < p_z {
        let m = [
            [Complex::ONE, Complex::ZERO],
            [Complex::ZERO, Complex::new(-1.0, 0.0)],
        ];
        state.apply_single_qubit_gate(qubit, m)?;
    }
    Ok(())
}

/// Apply amplitude damping (T1 relaxation) toward |0\u{27e9} on one qubit.
fn apply_relaxation(state: &mut StateVector, qubit: Qubit, strength: f64) -> Result<()> {
    if strength <= 0.0 {
        return Ok(());
    }
    let dim = state.dim();
    let mut new_amps = state.amplitudes.clone();

    for i in 0..dim {
        if (i >> qubit.0) & 1 == 1 {
            let i0 = i & !(1 << qubit.0);
            let damp = strength;
            let moved = new_amps[i] * damp;
            new_amps[i0] = new_amps[i0] + moved;
            new_amps[i] = new_amps[i] * (1.0 - damp);
        }
    }

    state.amplitudes = new_amps;
    state.normalize();
    Ok(())
}

/// Apply the full noise model after a gate on the given qubits.
pub fn apply_gate_noise(
    state: &mut StateVector,
    qubits: &[Qubit],
    model: &NoiseModel,
) -> Result<()> {
    for &q in qubits {
        apply_pauli_error(state, q, model.gate_error_rate, model.phase_error_rate)?;
        apply_relaxation(state, q, model.relaxation_strength)?;
    }
    Ok(())
}

/// Noisy measurement: flip the classical outcome with probability `readout_error`.
pub fn noisy_measure(state: &mut StateVector, model: &NoiseModel) -> Result<usize> {
    let ideal = state.measure()?;
    if model.readout_error <= 0.0 {
        return Ok(ideal);
    }

    static mut SEED: u64 = 99;
    let r = unsafe {
        SEED = SEED.wrapping_mul(1103515245).wrapping_add(12345);
        (SEED >> 16) as f64 / 65536.0
    };

    if r < model.readout_error {
        let bit_to_flip = (r * state.n_qubits as f64) as usize % state.n_qubits;
        Ok(ideal ^ (1 << bit_to_flip))
    } else {
        Ok(ideal)
    }
}

/// Helper: run a circuit with noise applied after every gate.
pub fn run_noisy(
    circuit: &crate::circuit::Circuit,
    model: &NoiseModel,
) -> Result<StateVector> {
    let mut state = StateVector::zeros(circuit.n_qubits)?;
    for gate in &circuit.gates {
        gate.apply(&mut state)?;
        let qubits = match gate {
            crate::gates::Gate::X(q)
            | crate::gates::Gate::Y(q)
            | crate::gates::Gate::Z(q)
            | crate::gates::Gate::H(q)
            | crate::gates::Gate::S(q)
            | crate::gates::Gate::T(q)
            | crate::gates::Gate::Phase(q, _) => vec![*q],
            crate::gates::Gate::CNOT { control, target }
            | crate::gates::Gate::CZ { control, target } => vec![*control, *target],
        };
        apply_gate_noise(&mut state, &qubits, model)?;
    }
    Ok(state)
}
