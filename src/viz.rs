//! Visualization layer
//!
//! Turn abstract quantum states and circuits into something you can actually see
//! in the terminal. No external graphics libraries required.

use crate::circuit::Circuit;
use crate::state::StateVector;
use std::fmt::Write;

/// Render a simple ASCII Bloch-sphere style summary for a single qubit.
pub fn bloch_vector(state: &StateVector, qubit: usize) -> (f64, f64, f64) {
    if qubit >= state.n_qubits {
        return (0.0, 0.0, 0.0);
    }

    let mut x = 0.0;
    let mut y = 0.0;
    let mut z = 0.0;
    let dim = state.dim();

    for i in 0..dim {
        let bit = (i >> qubit) & 1;
        let amp = state.amplitudes[i];
        let p = amp.norm_sqr();

        if bit == 0 {
            z += p;
        } else {
            z -= p;
        }

        if bit == 0 {
            let j = i | (1 << qubit);
            let a = state.amplitudes[i];
            let b = state.amplitudes[j];
            let re = a.re * b.re + a.im * b.im;
            let im = a.im * b.re - a.re * b.im;
            x += 2.0 * re;
            y += 2.0 * im;
        }
    }

    (x, y, z)
}

pub fn print_bloch(state: &StateVector, qubit: usize) -> String {
    let (x, y, z) = bloch_vector(state, qubit);
    let mut s = String::new();
    writeln!(s, "Qubit {} Bloch vector:", qubit).unwrap();
    writeln!(s, "  x = {:+.3}", x).unwrap();
    writeln!(s, "  y = {:+.3}", y).unwrap();
    writeln!(s, "  z = {:+.3}", z).unwrap();

    let polar = if z > 0.7 {
        "near |0\u{27e9} (north pole)"
    } else if z < -0.7 {
        "near |1\u{27e9} (south pole)"
    } else if x.abs() > 0.5 || y.abs() > 0.5 {
        "on the equator (superposition)"
    } else {
        "mixed / partially decohered"
    };
    writeln!(s, "  → {}", polar).unwrap();
    s
}

pub fn probability_bars(state: &StateVector, width: usize) -> String {
    let probs = state.probabilities();
    let max_p = probs.iter().cloned().fold(0.0_f64, f64::max).max(1e-12);
    let mut s = String::new();
    writeln!(s, "Measurement probabilities:").unwrap();

    for (i, &p) in probs.iter().enumerate() {
        if p < 1e-4 {
            continue;
        }
        let bar_len = ((p / max_p) * width as f64).round() as usize;
        let bar: String = "\u{2588}".repeat(bar_len);
        let basis = format!("{:0width$b}", i, width = state.n_qubits);
        writeln!(s, "  |{}\u{27e9}  {:>5.1}%  {}", basis, p * 100.0, bar).unwrap();
    }
    s
}

pub fn circuit_ascii(circuit: &Circuit) -> String {
    let n = circuit.n_qubits;
    let mut lines: Vec<String> = (0..n).map(|q| format!("q{}: ", q)).collect();
    let mut s = String::new();

    for gate in &circuit.gates {
        match gate {
            crate::gates::Gate::H(q) => {
                for (i, line) in lines.iter_mut().enumerate() {
                    if i == q.0 { line.push_str("\u{2500}[H]\u{2500}"); }
                    else { line.push_str("\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}"); }
                }
            }
            crate::gates::Gate::X(q) => {
                for (i, line) in lines.iter_mut().enumerate() {
                    if i == q.0 { line.push_str("\u{2500}[X]\u{2500}"); }
                    else { line.push_str("\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}"); }
                }
            }
            crate::gates::Gate::Y(q) => {
                for (i, line) in lines.iter_mut().enumerate() {
                    if i == q.0 { line.push_str("\u{2500}[Y]\u{2500}"); }
                    else { line.push_str("\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}"); }
                }
            }
            crate::gates::Gate::Z(q) => {
                for (i, line) in lines.iter_mut().enumerate() {
                    if i == q.0 { line.push_str("\u{2500}[Z]\u{2500}"); }
                    else { line.push_str("\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}"); }
                }
            }
            crate::gates::Gate::S(q) => {
                for (i, line) in lines.iter_mut().enumerate() {
                    if i == q.0 { line.push_str("\u{2500}[S]\u{2500}"); }
                    else { line.push_str("\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}"); }
                }
            }
            crate::gates::Gate::T(q) => {
                for (i, line) in lines.iter_mut().enumerate() {
                    if i == q.0 { line.push_str("\u{2500}[T]\u{2500}"); }
                    else { line.push_str("\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}"); }
                }
            }
            crate::gates::Gate::Phase(q, _) => {
                for (i, line) in lines.iter_mut().enumerate() {
                    if i == q.0 { line.push_str("\u{2500}[P]\u{2500}"); }
                    else { line.push_str("\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}"); }
                }
            }
            crate::gates::Gate::CNOT { control, target } => {
                let c = control.0;
                let t = target.0;
                for (i, line) in lines.iter_mut().enumerate() {
                    if i == c { line.push_str("\u{2500}\u{2500}\u{25cf}\u{2500}\u{2500}"); }
                    else if i == t { line.push_str("\u{2500}\u{2500}\u{2295}\u{2500}\u{2500}"); }
                    else if (i > c.min(t)) && (i < c.max(t)) { line.push_str("\u{2500}\u{2500}\u{2502}\u{2500}\u{2500}"); }
                    else { line.push_str("\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}"); }
                }
            }
            crate::gates::Gate::CZ { control, target } => {
                let c = control.0;
                let t = target.0;
                for (i, line) in lines.iter_mut().enumerate() {
                    if i == c || i == t { line.push_str("\u{2500}\u{2500}\u{25cf}\u{2500}\u{2500}"); }
                    else if (i > c.min(t)) && (i < c.max(t)) { line.push_str("\u{2500}\u{2500}\u{2502}\u{2500}\u{2500}"); }
                    else { line.push_str("\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}"); }
                }
            }
        }
    }

    for line in &lines {
        writeln!(s, "{}", line).unwrap();
    }
    s
}

pub fn state_report(state: &StateVector) -> String {
    let mut s = String::new();
    writeln!(s, "\u{2554}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2557}").unwrap();
    writeln!(s, "\u{2551}         Quantum State Report         \u{2551}").unwrap();
    writeln!(s, "\u{255a}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{255d}").unwrap();
    writeln!(s).unwrap();
    writeln!(s, "Dirac notation:\n  {}\n", state).unwrap();
    s.push_str(&probability_bars(state, 20));
    writeln!(s).unwrap();

    for q in 0..state.n_qubits {
        s.push_str(&print_bloch(state, q));
        writeln!(s).unwrap();
    }
    s
}
