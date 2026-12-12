//! Stabilizer formalism + minimal distance-3 surface-code decoder
//!
//! This module provides:
//! - Pauli operators and multi-qubit Pauli strings
//! - Commutation relations & syndrome extraction
//! - A small distance-3 surface-code lattice
//! - A lookup-table decoder for single- and some two-error patterns

use crate::error::Result;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pauli {
    I,
    X,
    Y,
    Z,
}

impl Pauli {
    pub fn mul(self, other: Pauli) -> Pauli {
        use Pauli::*;
        match (self, other) {
            (I, p) | (p, I) => p,
            (X, X) | (Y, Y) | (Z, Z) => I,
            (X, Y) => Z,
            (Y, X) => Z,
            (Y, Z) => X,
            (Z, Y) => X,
            (Z, X) => Y,
            (X, Z) => Y,
        }
    }

    pub fn anticommutes(self, other: Pauli) -> bool {
        use Pauli::*;
        matches!((self, other), (X, Y) | (Y, X) | (Y, Z) | (Z, Y) | (Z, X) | (X, Z))
    }
}

impl fmt::Display for Pauli {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PauliString {
    pub ops: Vec<Pauli>,
}

impl PauliString {
    pub fn identity(n: usize) -> Self {
        Self { ops: vec![Pauli::I; n] }
    }

    pub fn from_ops(ops: Vec<Pauli>) -> Self {
        Self { ops }
    }

    pub fn n_qubits(&self) -> usize {
        self.ops.len()
    }

    pub fn anticommutes(&self, other: &PauliString) -> bool {
        assert_eq!(self.ops.len(), other.ops.len());
        let mut flips = 0;
        for (a, b) in self.ops.iter().zip(other.ops.iter()) {
            if a.anticommutes(*b) {
                flips += 1;
            }
        }
        flips % 2 == 1
    }

    pub fn mul(&self, other: &PauliString) -> PauliString {
        assert_eq!(self.ops.len(), other.ops.len());
        let ops = self.ops.iter().zip(other.ops.iter()).map(|(a, b)| a.mul(*b)).collect();
        PauliString { ops }
    }
}

impl fmt::Display for PauliString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for p in &self.ops {
            write!(f, "{}", p)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct StabilizerCode {
    pub n_qubits: usize,
    pub generators: Vec<PauliString>,
}

impl StabilizerCode {
    pub fn syndrome(&self, error: &PauliString) -> Vec<bool> {
        self.generators.iter().map(|g| g.anticommutes(error)).collect()
    }
}

/// 3x3 data-qubit surface-code sketch (distance 3).
pub fn surface_code_d3() -> StabilizerCode {
    let mut generators = Vec::new();

    // Z-stabilizers
    generators.push(PauliString::from_ops(vec![Pauli::Z, Pauli::Z, Pauli::I, Pauli::Z, Pauli::Z, Pauli::I, Pauli::I, Pauli::I, Pauli::I]));
    generators.push(PauliString::from_ops(vec![Pauli::I, Pauli::Z, Pauli::Z, Pauli::I, Pauli::Z, Pauli::Z, Pauli::I, Pauli::I, Pauli::I]));
    generators.push(PauliString::from_ops(vec![Pauli::I, Pauli::I, Pauli::I, Pauli::Z, Pauli::Z, Pauli::I, Pauli::Z, Pauli::Z, Pauli::I]));
    generators.push(PauliString::from_ops(vec![Pauli::I, Pauli::I, Pauli::I, Pauli::I, Pauli::Z, Pauli::Z, Pauli::I, Pauli::Z, Pauli::Z]));

    // X-stabilizers
    generators.push(PauliString::from_ops(vec![Pauli::X, Pauli::X, Pauli::I, Pauli::X, Pauli::X, Pauli::I, Pauli::I, Pauli::I, Pauli::I]));
    generators.push(PauliString::from_ops(vec![Pauli::I, Pauli::X, Pauli::X, Pauli::I, Pauli::X, Pauli::X, Pauli::I, Pauli::I, Pauli::I]));
    generators.push(PauliString::from_ops(vec![Pauli::I, Pauli::I, Pauli::I, Pauli::X, Pauli::X, Pauli::I, Pauli::X, Pauli::X, Pauli::I]));
    generators.push(PauliString::from_ops(vec![Pauli::I, Pauli::I, Pauli::I, Pauli::I, Pauli::X, Pauli::X, Pauli::I, Pauli::X, Pauli::X]));

    StabilizerCode { n_qubits: 9, generators }
}

/// Lookup-table decoder for the d=3 surface-code sketch.
pub fn surface_d3_decode(syndrome: &[bool]) -> PauliString {
    let n = 9;
    let mut correction = PauliString::identity(n);
    let mut apply = |q: usize, p: Pauli| {
        correction.ops[q] = correction.ops[q].mul(p);
    };

    let z_syn = &syndrome[0..4];
    let x_syn = &syndrome[4..8];

    match (z_syn[0], z_syn[1], z_syn[2], z_syn[3]) {
        (false, false, false, false) => {}
        (true, false, false, false) => apply(0, Pauli::X),
        (false, true, false, false) => apply(2, Pauli::X),
        (false, false, true, false) => apply(6, Pauli::X),
        (false, false, false, true) => apply(8, Pauli::X),
        (true, true, false, false) => apply(1, Pauli::X),
        (true, false, true, false) => apply(3, Pauli::X),
        (false, true, false, true) => apply(5, Pauli::X),
        (false, false, true, true) => apply(7, Pauli::X),
        (true, true, true, true) => apply(4, Pauli::X),
        (true, false, false, true) => { apply(0, Pauli::X); apply(8, Pauli::X); }
        (false, true, true, false) => { apply(2, Pauli::X); apply(6, Pauli::X); }
        _ => {
            if z_syn[0] { apply(0, Pauli::X); }
            if z_syn[1] { apply(2, Pauli::X); }
            if z_syn[2] { apply(6, Pauli::X); }
            if z_syn[3] { apply(8, Pauli::X); }
        }
    }

    match (x_syn[0], x_syn[1], x_syn[2], x_syn[3]) {
        (false, false, false, false) => {}
        (true, false, false, false) => apply(0, Pauli::Z),
        (false, true, false, false) => apply(2, Pauli::Z),
        (false, false, true, false) => apply(6, Pauli::Z),
        (false, false, false, true) => apply(8, Pauli::Z),
        (true, true, false, false) => apply(1, Pauli::Z),
        (true, false, true, false) => apply(3, Pauli::Z),
        (false, true, false, true) => apply(5, Pauli::Z),
        (false, false, true, true) => apply(7, Pauli::Z),
        (true, true, true, true) => apply(4, Pauli::Z),
        (true, false, false, true) => { apply(0, Pauli::Z); apply(8, Pauli::Z); }
        (false, true, true, false) => { apply(2, Pauli::Z); apply(6, Pauli::Z); }
        _ => {
            if x_syn[0] { apply(0, Pauli::Z); }
            if x_syn[1] { apply(2, Pauli::Z); }
            if x_syn[2] { apply(6, Pauli::Z); }
            if x_syn[3] { apply(8, Pauli::Z); }
        }
    }

    correction
}

pub fn stabilizer_demo() -> Result<()> {
    println!("=== Stabilizer Formalism + d=3 Surface-Code Decoder ===\n");

    let code = surface_code_d3();
    println!("Distance-3 surface-code sketch: {} data qubits, {} stabilizers\n",
             code.n_qubits, code.generators.len());

    println!("Stabilizer generators:");
    for (i, g) in code.generators.iter().enumerate() {
        let kind = if i < 4 { "Z-type" } else { "X-type" };
        println!("  S{:<2} ({})  {}", i, kind, g);
    }
    println!();

    println!("Decoding single X errors:");
    for q in 0..9 {
        let mut err = PauliString::identity(9);
        err.ops[q] = Pauli::X;
        let syn = code.syndrome(&err);
        let corr = surface_d3_decode(&syn);
        let residual = err.mul(&corr);
        let is_logical_id = !code.syndrome(&residual).iter().any(|&b| b);
        println!("  X on q{}  syndrome={}  correction={}  recovered={}",
                 q,
                 syn.iter().map(|&b| if b { '1' } else { '0' }).collect::<String>(),
                 corr,
                 if is_logical_id { "OK" } else { "FAIL" });
    }

    println!("\nDecoding single Z errors:");
    for q in 0..9 {
        let mut err = PauliString::identity(9);
        err.ops[q] = Pauli::Z;
        let syn = code.syndrome(&err);
        let corr = surface_d3_decode(&syn);
        let residual = err.mul(&corr);
        let is_logical_id = !code.syndrome(&residual).iter().any(|&b| b);
        println!("  Z on q{}  syndrome={}  correction={}  recovered={}",
                 q,
                 syn.iter().map(|&b| if b { '1' } else { '0' }).collect::<String>(),
                 corr,
                 if is_logical_id { "OK" } else { "FAIL" });
    }

    println!("\nStabilizer formalism essentials:");
    println!("  - Errors that anticommute with a stabilizer flip its measurement outcome.");
    println!("  - The pattern of flipped stabilizers is the syndrome.");
    println!("  - A decoder maps the syndrome back to a likely error (here a lookup table).");
    println!("  - Distance-3 means any single error is correctable.\n");

    Ok(())
}
