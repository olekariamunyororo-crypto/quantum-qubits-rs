use crate::error::{QuantumError, Result};
use crate::gates::Gate;
use crate::state::StateVector;
use std::fmt;

#[derive(Debug, Clone)]
pub struct Circuit {
    pub n_qubits: usize,
    pub gates: Vec<Gate>,
}

impl Circuit {
    pub fn new(n_qubits: usize) -> Result<Self> {
        if n_qubits == 0 {
            return Err(QuantumError::InvalidQubitCount(0));
        }
        Ok(Self {
            n_qubits,
            gates: Vec::new(),
        })
    }

    pub fn add(&mut self, gate: Gate) -> &mut Self {
        self.gates.push(gate);
        self
    }

    pub fn x(mut self, q: usize) -> Self { self.add(Gate::x(q)); self }
    pub fn y(mut self, q: usize) -> Self { self.add(Gate::y(q)); self }
    pub fn z(mut self, q: usize) -> Self { self.add(Gate::z(q)); self }
    pub fn h(mut self, q: usize) -> Self { self.add(Gate::h(q)); self }
    pub fn s(mut self, q: usize) -> Self { self.add(Gate::s(q)); self }
    pub fn t(mut self, q: usize) -> Self { self.add(Gate::t(q)); self }
    pub fn phase(mut self, q: usize, theta: f64) -> Self { self.add(Gate::phase(q, theta)); self }
    pub fn cnot(mut self, control: usize, target: usize) -> Self { self.add(Gate::cnot(control, target)); self }
    pub fn cz(mut self, control: usize, target: usize) -> Self { self.add(Gate::cz(control, target)); self }

    pub fn run(&self) -> Result<StateVector> {
        let mut state = StateVector::zeros(self.n_qubits)?;
        for gate in &self.gates {
            gate.apply(&mut state)?;
        }
        Ok(state)
    }

    pub fn run_on(&self, state: &mut StateVector) -> Result<()> {
        if state.n_qubits != self.n_qubits {
            return Err(QuantumError::GateQubitMismatch(self.n_qubits, state.n_qubits));
        }
        for gate in &self.gates {
            gate.apply(state)?;
        }
        Ok(())
    }
}

impl fmt::Display for Circuit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Circuit ({} qubits, {} gates):", self.n_qubits, self.gates.len())?;
        for (i, g) in self.gates.iter().enumerate() {
            writeln!(f, "  {:3}: {:?}", i, g)?;
        }
        Ok(())
    }
}

pub fn bell_state() -> Result<Circuit> {
    Ok(Circuit::new(2)?.h(0).cnot(0, 1))
}

pub fn ghz_state() -> Result<Circuit> {
    Ok(Circuit::new(3)?.h(0).cnot(0, 1).cnot(0, 2))
}
