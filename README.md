# quantum_qubits

Complete software stack that sits on top of a physical quantum computer.

```
┌─────────────────────────────────────┐
│  Application / Demo layer       NEW │  ← Teleportation, Bell test, Grover stats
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

## Quick start – run the full demo

```bash
cargo run --example full_demo
```

This runs:
- Bell pair correlation test
- Quantum teleportation protocol (with classical bits)
- Grover search success rate (ideal vs realistic noise)

## All examples

```bash
cargo run --example bell
cargo run --example algorithms
cargo run --example noise_demo
cargo run --example viz_demo
cargo run --example full_demo
```

## Layers summary

| Layer              | What it gives you                          |
|--------------------|--------------------------------------------|
| Digital qubits     | StateVector, Gates, Circuit                |
| Algorithms         | Teleportation, Grover, DJ, GHZ, QFT        |
| Noise & Realism    | Gate/phase/relaxation/readout errors       |
| Visualization      | ASCII circuits, Bloch, probability bars    |
| Application/Demo   | Ready-to-run protocols and statistics      |

Zero external dependencies. Pure Rust.

## Story

Started as “Build me a Quantum Computer inside a 3D world.”  
We visualized the physical cryostat, built digital qubits, added algorithms, injected noise, made it visible, and finally turned it into usable applications.

The quantum computer is now operational.

## License

MIT
