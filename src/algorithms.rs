//! Algorithms layer – classic quantum algorithms built on top of the digital qubits.
//!
//! Physical hardware → Digital qubits (state + gates) → Algorithms (this module)

use crate::circuit::Circuit;
use crate::error::Result;
use crate::state::StateVector;

/// Quantum Teleportation protocol.
///
/// Alice has an unknown state on qubit 0.
/// She shares a Bell pair (qubits 1 & 2) with Bob.
/// After the protocol, Bob's qubit 2 holds the original state.
///
/// Returns the final 3-qubit state (for inspection) and the two classical bits Alice sends.
pub fn teleportation_circuit() -> Result<Circuit> {
    // Qubit 0: message
    // Qubit 1: Alice's half of Bell pair
    // Qubit 2: Bob's half of Bell pair
    let mut c = Circuit::new(3)?;

    // 1. Create Bell pair between 1 and 2
    c = c.h(1).cnot(1, 2);

    // 2. Alice entangles message with her half
    c = c.cnot(0, 1).h(0);

    // 3. Alice measures qubits 0 and 1 (we leave them for the caller to measure)
    // In a real protocol the measurements produce two classical bits that are sent to Bob.
    // Bob then applies X and/or Z corrections on qubit 2.
    // For the pure-state simulator we keep the full wavefunction so the user can
    // observe the correlations.

    Ok(c)
}

/// Deutsch-Jozsa algorithm for a 1-bit function (the simplest non-trivial case).
///
/// Oracle is provided as a circuit fragment that acts on the two qubits
/// (input + ancilla).
/// Returns true if the function is constant, false if balanced.
pub fn deutsch_jozsa_constant() -> Result<Circuit> {
    // Constant oracle: do nothing (f(x)=0) or just X on ancilla (f(x)=1)
    // We implement f(x)=0 → identity
    Ok(Circuit::new(2)?
        .h(0)
        .h(1)
        // oracle = identity
        .h(0)
        // measure qubit 0: |0\u{27e9} → constant
    )
}

pub fn deutsch_jozsa_balanced() -> Result<Circuit> {
    // Balanced oracle: CNOT (f(x)=x)
    Ok(Circuit::new(2)?
        .h(0)
        .h(1)
        .cnot(0, 1) // oracle
        .h(0)
    )
}

/// 2-qubit Grover search looking for the marked state |11\u{27e9}.
///
/// After one Grover iteration the amplitude of |11\u{27e9} is amplified.
pub fn grover_2qubit() -> Result<Circuit> {
    let mut c = Circuit::new(2)?;

    // 1. Uniform superposition
    c = c.h(0).h(1);

    // 2. Oracle that marks |11\u{27e9} (phase flip)
    // CZ does exactly that
    c = c.cz(0, 1);

    // 3. Diffusion operator
    c = c.h(0).h(1)
        .x(0).x(1)
        .cz(0, 1)
        .x(0).x(1)
        .h(0).h(1);

    Ok(c)
}

/// Create a GHZ state of arbitrary size (already had a 3-qubit helper).
pub fn ghz(n: usize) -> Result<Circuit> {
    if n < 2 {
        return Circuit::new(n);
    }
    let mut c = Circuit::new(n)?.h(0);
    for i in 1..n {
        c = c.cnot(0, i);
    }
    Ok(c)
}

/// Simple quantum Fourier transform on 2 qubits (for illustration).
pub fn qft_2() -> Result<Circuit> {
    Ok(Circuit::new(2)?
        .h(0)
        .phase(1, std::f64::consts::FRAC_PI_2)
        .cnot(0, 1)
        .phase(1, -std::f64::consts::FRAC_PI_2)
        .cnot(0, 1)
        .h(1)
    )
}

/// Run a circuit and return the most probable basis state (for quick demos).
pub fn most_probable(state: &StateVector) -> (usize, f64) {
    let probs = state.probabilities();
    let (idx, &p) = probs
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
        .unwrap();
    (idx, p)
}
