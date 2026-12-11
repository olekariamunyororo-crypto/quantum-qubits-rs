# quantum_qubits

Complete software stack that sits on top of a physical quantum computer.

```
┌─────────────────────────────────────┐
│  Noise & Realism layer              │  ← decoherence, gate & readout errors
├─────────────────────────────────────┤
│  Algorithms layer                   │  ← Teleportation, Grover, Deutsch-Jozsa, GHZ, QFT
├─────────────────────────────────────┤
│  Digital qubits                     │  ← StateVector, Gates, Circuit
├─────────────────────────────────────┤
│  Physical hardware (visualized)     │  ← golden dilution refrigerator + chip
└─────────────────────────────────────┘
```

## Layers

### 1. Digital qubits (core)
- Pure-Rust `StateVector`
- Gates: X Y Z H S T Phase CNOT CZ
- Fluent `Circuit` builder
- Measurement

### 2. Algorithms
- Quantum Teleportation
- Deutsch-Jozsa
- 2-qubit Grover
- GHZ (any size)
- Simple QFT

### 3. Noise & Realism (new)
- `NoiseModel` with configurable:
  - Gate error rate (bit-flip)
  - Phase error rate
  - T1-style relaxation
  - Readout error
- `run_noisy(circuit, model)` – apply noise after every gate
- Presets: `ideal()`, `realistic()`, `noisy()`

Zero external dependencies.

## Quick examples

```bash
cargo run --example bell
cargo run --example algorithms
cargo run --example noise_demo
```

```rust
use quantum_qubits::{bell_state, run_noisy, NoiseModel, most_probable};

let model = NoiseModel::realistic();
let state = run_noisy(&bell_state()?, &model)?;
let (idx, p) = most_probable(&state);
println!("Noisy Bell most probable: |{:02b}\u{27e9} p={:.3}", idx, p);
```

## Story

This project started as a crazy idea: “Build me a Quantum Computer inside a 3D world.”  
We first visualized the physical cryostat, then built the digital qubits, then the algorithms, and now the noise that real hardware actually experiences.

## License

MIT
