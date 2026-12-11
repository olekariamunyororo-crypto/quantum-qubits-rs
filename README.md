# quantum_qubits

**Digital qubits** – the mathematical layer that lives on top of the physical quantum computer.

This crate is the software counterpart to the golden dilution-refrigerator “chandelier” and the fingernail-sized superconducting chip.

```
Physical hardware  →  Digital Hilbert space
(cryostat + chip)     (this crate)
```

## Features

- `StateVector` – full complex amplitude vector for n qubits
- Common gates: X, Y, Z, H, S, T, Phase, CNOT, CZ
- Fluent `Circuit` builder
- Computational-basis measurement (full or single qubit)
- Clean Dirac-notation pretty printing

## Quick start

```rust
use quantum_qubits::{Circuit, Gate, StateVector, Qubit};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Bell state: (|00⟩ + |11⟩)/√2
    let circuit = Circuit::new(2)?
        .h(0)
        .cnot(0, 1);

    let state = circuit.run()?;
    println!("Bell state: {}", state);

    // Measure
    let mut s = state;
    let outcome = s.measure()?;
    println!("Measured: {:02b}", outcome);

    Ok(())
}
```

## Building the digital layer

1. **Single qubit** → Bloch sphere (state vector of length 2)
2. **Entanglement** → multi-qubit state + CNOT / CZ
3. **Computation** → ordered sequence of gates = circuit
4. **Readout** → projective measurement that collapses the state

This is exactly the “digital qubits” layer that sits on the physical cryostat hardware.

## License

MIT
