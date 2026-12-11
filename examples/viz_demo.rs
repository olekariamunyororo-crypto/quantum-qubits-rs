use quantum_qubits::{
    bell_state, circuit_ascii, grover_2qubit, state_report, Circuit,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Visualization Layer ===\n");

    let bell = bell_state()?;
    println!("Bell circuit (ASCII):\n{}", circuit_ascii(&bell));

    let state = bell.run()?;
    println!("{}", state_report(&state));

    println!("\n--- Grover circuit ---");
    let grover = grover_2qubit()?;
    println!("{}", circuit_ascii(&grover));
    let gstate = grover.run()?;
    println!("{}", state_report(&gstate));

    println!("--- Custom 3-qubit circuit ---");
    let custom = Circuit::new(3)?
        .h(0)
        .cnot(0, 1)
        .cnot(1, 2)
        .h(2);
    println!("{}", circuit_ascii(&custom));
    let cstate = custom.run()?;
    println!("{}", state_report(&cstate));

    println!("Visualization layer ready. You can now see the quantum world.");
    Ok(())
}
