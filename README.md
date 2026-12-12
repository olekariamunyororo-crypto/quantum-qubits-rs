# quantum_qubits

Complete software stack that sits on top of a physical quantum computer.

```
┌─────────────────────────────────────┐
│  Stabilizer + Surface Code      NEW │  ← Pauli algebra, d=3 surface-code decoder
├─────────────────────────────────────┤
│  Error Correction (Shor etc.)       │
├─────────────────────────────────────┤
│  Application / Demo layer           │
├─────────────────────────────────────┤
│  Visualization layer                │
├─────────────────────────────────────┤
│  Noise & Realism layer              │
├─────────────────────────────────────┤
│  Algorithms layer                   │
├─────────────────────────────────────┤
│  Digital qubits                     │
├─────────────────────────────────────┤
│  Physical hardware                  │
└─────────────────────────────────────┘
```

## Error correction & stabilizers

| Feature                         | Description                              |
|---------------------------------|------------------------------------------|
| Bit-flip / Phase-flip codes     | 3-qubit repetition                       |
| Shor 9-qubit code               | Corrects any single X, Z or Y            |
| Stabilizer formalism            | Pauli operators, anticommutation, syndromes |
| Distance-3 surface-code sketch  | 3×3 lattice + lookup-table decoder       |

```bash
cargo run --example stabilizer_demo
cargo run --example error_correction_demo
cargo run --example full_demo
```

Zero external dependencies. Pure Rust.

## Story

Started as “Build me a Quantum Computer inside a 3D world.”  
We built every layer from the physical cryostat through digital qubits, algorithms, noise, visualization, applications, classical error-correcting codes, and now the full stabilizer formalism with a minimal surface-code decoder.

## License

MIT
