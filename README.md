# quantum_qubits

Complete software stack that sits on top of a physical quantum computer.

```
┌─────────────────────────────────────┐
│  Error Correction (stronger)    NEW │  ← bit-flip, phase-flip, Shor 9-qubit, surface sketch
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

## Error-correction codes now included

| Code                    | Qubits | Protects against          |
|-------------------------|--------|---------------------------|
| Bit-flip repetition     | 3      | Single X error            |
| Phase-flip repetition   | 3      | Single Z error            |
| Shor code               | 9      | Any single X, Z or Y      |
| Surface-code sketch     | –      | Conceptual illustration   |

```bash
cargo run --example error_correction_demo
```

## Full demo

```bash
cargo run --example full_demo
```

Zero external dependencies. Pure Rust.

## Story

Started as “Build me a Quantum Computer inside a 3D world.”  
We built every layer from the physical cryostat up through digital qubits, algorithms, noise, visualization, applications, and now proper quantum error correction.

## License

MIT
