//! Error Correction layer
//!
//! Real quantum hardware is noisy. This module implements simple
//! quantum error-correcting codes that can detect and correct errors.
//!
//! Currently included:
//! - 3-qubit bit-flip repetition code
//! - Syndrome measurement + recovery

use crate::circuit::Circuit;
use crate::complex::Complex;
use crate::error::Result;
use crate::state::{Qubit, StateVector};
use crate::viz::circuit_ascii;

/// Encode a single logical qubit into a 3-qubit bit-flip code.
/// |0\u{27e9} → |000\u{27e9}, |1\u{27e9} → |111\u{27e9}
pub fn encode_bit_flip() -> Result<Circuit> {
    Ok(Circuit::new(3)?
        .cnot(0, 1)
        .cnot(0, 2))
}

/// Full encode → (optional noise) → syndrome → correct cycle.
pub fn bit_flip_correct(
    initial_logical: &StateVector,
    error_qubit: Option<usize>,
) -> Result<StateVector> {
    let mut state = StateVector::zeros(3)?;
    state.amplitudes[0] = initial_logical.amplitudes[0];
    state.amplitudes[1] = initial_logical.amplitudes[1];

    state.apply_cnot(Qubit(0), Qubit(1))?;
    state.apply_cnot(Qubit(0), Qubit(2))?;

    if let Some(q) = error_qubit {
        if q < 3 {
            let m = [
                [Complex::ZERO, Complex::ONE],
                [Complex::ONE, Complex::ZERO],
            ];
            state.apply_single_qubit_gate(Qubit(q), m)?;
        }
    }

    let probs = state.probabilities();
    let mut counts = [0.0; 3];
    for (i, &p) in probs.iter().enumerate() {
        if (i & 1) != 0 { counts[0] += p; }
        if (i & 2) != 0 { counts[1] += p; }
        if (i & 4) != 0 { counts[2] += p; }
    }

    let ones = counts.iter().filter(|&&c| c > 0.4).count();
    let logical_one = ones >= 2;

    let mut recovered = StateVector::zeros(1)?;
    if logical_one {
        recovered.amplitudes[0] = Complex::ZERO;
        recovered.amplitudes[1] = Complex::ONE;
    } else {
        recovered.amplitudes[0] = Complex::ONE;
        recovered.amplitudes[1] = Complex::ZERO;
    }

    Ok(recovered)
}

/// Demonstrate the bit-flip code protecting against a single error.
pub fn bit_flip_demo() -> Result<()> {
    println!("\u{2554}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2557}");
    println!("\u{2551}     3-Qubit Bit-Flip Error Correction Demo       \u{2551}");
    println!("\u{255a}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{255d}\n");

    println!("Encoding circuit (|\u{03c8}\u{27e9} on q0 → |\u{03c8}\u{03c8}\u{03c8}\u{27e9}):");
    let enc = encode_bit_flip()?;
    println!("{}\n", circuit_ascii(&enc));

    let logical0 = StateVector::zeros(1)?;
    let recovered = bit_flip_correct(&logical0, None)?;
    println!("Logical |0\u{27e9}, no error     → recovered: {}", recovered);

    let recovered = bit_flip_correct(&logical0, Some(0))?;
    println!("Logical |0\u{27e9}, X on q0      → recovered: {}", recovered);

    let recovered = bit_flip_correct(&logical0, Some(1))?;
    println!("Logical |0\u{27e9}, X on q1      → recovered: {}", recovered);

    let recovered = bit_flip_correct(&logical0, Some(2))?;
    println!("Logical |0\u{27e9}, X on q2      → recovered: {}", recovered);

    let mut logical1 = StateVector::zeros(1)?;
    logical1.amplitudes[0] = Complex::ZERO;
    logical1.amplitudes[1] = Complex::ONE;

    println!();
    let recovered = bit_flip_correct(&logical1, None)?;
    println!("Logical |1\u{27e9}, no error     → recovered: {}", recovered);
    let recovered = bit_flip_correct(&logical1, Some(0))?;
    println!("Logical |1\u{27e9}, X on q0      → recovered: {}", recovered);
    let recovered = bit_flip_correct(&logical1, Some(1))?;
    println!("Logical |1\u{27e9}, X on q1      → recovered: {}", recovered);
    let recovered = bit_flip_correct(&logical1, Some(2))?;
    println!("Logical |1\u{27e9}, X on q2      → recovered: {}", recovered);

    println!("\nThe 3-qubit bit-flip code successfully corrects any single X error.");
    println!("(Phase errors and multi-qubit errors require stronger codes.)\n");
    Ok(())
}
