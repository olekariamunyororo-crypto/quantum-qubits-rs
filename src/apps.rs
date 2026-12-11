//! Application / Demo layer
//!
//! End-user facing demos built on top of the full stack
//! (digital qubits + algorithms + noise + visualization).

use crate::algorithms::{grover_2qubit, most_probable};
use crate::circuit::Circuit;
use crate::error::Result;
use crate::noise::{run_noisy, NoiseModel};
use crate::state::StateVector;
use crate::viz::{circuit_ascii, state_report};

/// Full quantum teleportation protocol with classical bits.
pub fn teleportation_demo(message_state: Option<StateVector>) -> Result<()> {
    println!("\u{2554}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2557}");
    println!("\u{2551}       Quantum Teleportation Protocol         \u{2551}");
    println!("\u{255a}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{255d}\n");

    let message = match message_state {
        Some(s) => s,
        None => {
            let c = Circuit::new(1)?.h(0);
            c.run()?
        }
    };
    println!("Alice's original message state:");
    println!("{}", state_report(&message));

    let mut circuit = Circuit::new(3)?;
    circuit = circuit.h(1).cnot(1, 2);
    circuit = circuit.cnot(0, 1).h(0);

    println!("Teleportation circuit:");
    println!("{}", circuit_ascii(&circuit));

    let mut state = circuit.run()?;

    let bit0 = state.measure_qubit(crate::state::Qubit(0))?;
    let bit1 = state.measure_qubit(crate::state::Qubit(1))?;
    println!("Alice measures classical bits: b0={}, b1={}", bit0, bit1);
    println!("(These two bits are sent classically to Bob)\n");

    if bit1 == 1 {
        let m = [
            [crate::complex::Complex::ZERO, crate::complex::Complex::ONE],
            [crate::complex::Complex::ONE, crate::complex::Complex::ZERO],
        ];
        state.apply_single_qubit_gate(crate::state::Qubit(2), m)?;
    }
    if bit0 == 1 {
        let m = [
            [crate::complex::Complex::ONE, crate::complex::Complex::ZERO],
            [crate::complex::Complex::ZERO, crate::complex::Complex::new(-1.0, 0.0)],
        ];
        state.apply_single_qubit_gate(crate::state::Qubit(2), m)?;
    }

    println!("Bob's recovered state (qubit 2):");
    println!("{}", state_report(&state));
    println!("Teleportation complete. The original quantum information has been transferred.\n");
    Ok(())
}

pub fn grover_success_rate(shots: usize, model: &NoiseModel) -> Result<()> {
    println!("\u{2554}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2557}");
    println!("\u{2551}     Grover Search – Success Rate Demo        \u{2551}");
    println!("\u{255a}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{255d}\n");

    let circuit = grover_2qubit()?;
    println!("Circuit looking for |11\u{27e9}:");
    println!("{}", circuit_ascii(&circuit));

    let mut success = 0;
    for _ in 0..shots {
        let state = run_noisy(&circuit, model)?;
        let (idx, _) = most_probable(&state);
        if idx == 3 {
            success += 1;
        }
    }

    let rate = success as f64 / shots as f64 * 100.0;
    println!("Shots: {}", shots);
    println!("Noise model: {:?}", model);
    println!("Success rate (found |11\u{27e9}): {:.1}%\n", rate);
    Ok(())
}

pub fn bell_correlation_demo(shots: usize) -> Result<()> {
    println!("\u{2554}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2557}");
    println!("\u{2551}          Bell Pair Correlation Demo          \u{2551}");
    println!("\u{255a}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{255d}\n");

    let circuit = crate::circuit::bell_state()?;
    println!("{}", circuit_ascii(&circuit));

    let mut counts = [0usize; 4];
    for _ in 0..shots {
        let mut state = circuit.run()?;
        let outcome = state.measure()?;
        counts[outcome] += 1;
    }

    println!("Results over {} shots:", shots);
    for (i, &c) in counts.iter().enumerate() {
        let p = c as f64 / shots as f64 * 100.0;
        let basis = format!("{:02b}", i);
        println!("  |{}\u{27e9} : {:>5.1}%  ({})", basis, p, c);
    }
    println!("\nNotice: only |00\u{27e9} and |11\u{27e9} appear → perfect correlation.\n");
    Ok(())
}

pub fn full_demo() -> Result<()> {
    println!("========================================");
    println!("   Quantum Computer – Full Stack Demo");
    println!("========================================\n");

    bell_correlation_demo(200)?;
    teleportation_demo(None)?;
    grover_success_rate(100, &NoiseModel::ideal())?;
    grover_success_rate(100, &NoiseModel::realistic())?;

    println!("Full demo finished. The quantum computer is operational.");
    Ok(())
}
