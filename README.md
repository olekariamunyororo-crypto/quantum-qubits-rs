# quantum_qubits

Complete software stack that sits on top of a physical quantum computer.

```
┌─────────────────────────────────────┐
│  Error Correction layer         NEW │  ← 3-qubit bit-flip code + recovery
├─────────────────────────────────────┤
│  Application / Demo layer           │  ← Teleportation, Bell test, Grover stats
├─────────────────────────────────────┤
│  Visualization layer                │  ← Bloch vectors, probability bars, ASCII circuits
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

## Quick demos

```bash
cargo run --example full_demo
cargo run --example error_correction_demo
```

## Layers

| Layer              | Capability                                    |
|--------------------|-----------------------------------------------|
| Digital qubits     | StateVector, Gates, Circuit                   |
| Algorithms         | Teleportation, Grover, DJ, GHZ, QFT           |
| Noise & Realism    | Gate / phase / relaxation / readout errors    |
| Visualization      | ASCII circuits, Bloch, probability bars       |
| Application/Demo   | Ready-to-run protocols & statistics           |
| Error Correction   | 3-qubit bit-flip code that fixes single X errors |

Zero external dependencies. Pure Rust.

## Story

Started as “Build me a Quantum Computer inside a 3D world.”  
We built the physical visualization, the digital qubits, algorithms, noise, visualization, applications, and now error correction — the layer that makes quantum computing reliable.

## License

MIT
