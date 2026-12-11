# quantum_qubits

**Digital qubits + Algorithms** – the software stack that runs on top of a physical quantum computer.

```
┌─────────────────────────────────────┐
│  Algorithms layer                   │  ← teleportation, Grover, Deutsch-Jozsa, GHZ, QFT
├─────────────────────────────────────┤
│  Digital qubits                     │  ← StateVector, Gates, Circuit
├─────────────────────────────────────┤
│  Physical hardware (visualized)     │  ← dilution refrigerator + superconducting chip
└─────────────────────────────────────┘
```

## Features

### Core (Digital qubits)
- Pure-Rust `StateVector` (complex amplitudes, 2ⁿ dimension)
- Gates: X, Y, Z, H, S, T, Phase, CNOT, CZ
- Fluent `Circuit` builder
- Computational-basis measurement
- Dirac notation pretty-printing

### Algorithms layer
- Quantum Teleportation circuit
- Deutsch-Jozsa (constant & balanced oracles)
- 2-qubit Grover search
- GHZ states of arbitrary size
- Simple 2-qubit QFT sketch
- Helper: `most_probable`

Zero external dependencies.

## Quick start

```rust
use quantum_qubits::{grover_2qubit, most_probable};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let circuit = grover_2qubit()?;
    let state = circuit.run()?;
    let (idx, p) = most_probable(&state);
    println!("Grover found |{:02b}\u{27e9} with p = {:.3}", idx, p);
    Ok(())
}
```

## Examples

```bash
cargo run --example bell
cargo run --example algorithms
```

## Project story

This crate was built as the digital counterpart to a 3D visualization of a real superconducting quantum computer (the golden “chandelier” cryostat).  
Physical layer → Digital qubits → Algorithms.

## License

MIT
