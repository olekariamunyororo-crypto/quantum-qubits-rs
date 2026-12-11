use quantum_qubits::{bell_state, ghz_state};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Digital Qubits Demo ===\n");

    let circuit = bell_state()?;
    println!("{}", circuit);

    let state = circuit.run()?;
    println!("Final state: {}", state);
    println!("Probabilities: {:?}", state.probabilities());

    println!("\nMeasuring 12 times (showing correlations of Bell state):");
    for i in 0..12 {
        let mut s = circuit.run()?;
        let outcome = s.measure()?;
        println!("  shot {:>2}: |{:02b}\u{27e9}", i + 1, outcome);
    }

    println!("\n=== 3-qubit GHZ ===");
    let ghz = ghz_state()?;
    let ghz_state = ghz.run()?;
    println!("{}", ghz_state);

    Ok(())
}
