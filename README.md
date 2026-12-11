# quantum_qubits

Complete software stack that sits on top of a physical quantum computer.

```
┌─────────────────────────────────────┐
│  Visualization layer            NEW │  ← Bloch vectors, probability bars, ASCII circuits
├─────────────────────────────────────┤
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

### Digital qubits (core)
- Pure-Rust `StateVector`
- Gates: X Y Z H S T Phase CNOT CZ
- Fluent `Circuit` builder

### Algorithms
- Quantum Teleportation, Deutsch-Jozsa, Grover, GHZ, QFT

### Noise & Realism
- Configurable gate / phase / relaxation / readout errors
- `run_noisy(circuit, model)`

### Visualization (new)
- `circuit_ascii()` – draw circuits in the terminal
- `probability_bars()` – histogram of measurement probabilities
- `print_bloch()` / `bloch_vector()` – single-qubit Bloch components
- `state_report()` – full visual summary of a quantum state

Zero external dependencies.

## Examples

```bash
cargo run --example bell
cargo run --example algorithms
cargo run --example noise_demo
cargo run --example viz_demo
```

## Story

Started as “Build me a Quantum Computer inside a 3D world.”  
We visualized the physical cryostat, built digital qubits, added algorithms, injected realistic noise, and now made the whole thing visible in the terminal.

## License

MIT
