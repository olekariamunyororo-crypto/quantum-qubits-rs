use quantum_qubits::{
    deutsch_jozsa_balanced, deutsch_jozsa_constant, grover_2qubit,
    most_probable, teleportation_circuit, ghz,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Algorithms Layer Demo ===\n");

    // 1. Grover (search for |11\u{27e9})
    println!("--- 2-qubit Grover (target |11\u{27e9}) ---");
    let grover = grover_2qubit()?;
    let state = grover.run()?;
    println!("State after Grover: {}", state);
    let (idx, p) = most_probable(&state);
    println!("Most probable: |{:02b}\u{27e9} with probability {:.3}\n", idx, p);

    // 2. Deutsch-Jozsa
    println!("--- Deutsch-Jozsa ---");
    let const_circ = deutsch_jozsa_constant()?;
    let s = const_circ.run()?;
    println!("Constant oracle final state: {}", s);

    let bal_circ = deutsch_jozsa_balanced()?;
    let s = bal_circ.run()?;
    println!("Balanced oracle final state: {}\n", s);

    // 3. Teleportation circuit (structure)
    println!("--- Teleportation circuit ---");
    let tel = teleportation_circuit()?;
    println!("{}", tel);

    // 4. Larger GHZ
    println!("--- 4-qubit GHZ ---");
    let g = ghz(4)?;
    let s = g.run()?;
    println!("{}\n", s);

    println!("Algorithms layer ready.");
    Ok(())
}
