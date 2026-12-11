use quantum_qubits::{
    bell_state, grover_2qubit, most_probable, run_noisy, NoiseModel,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Noise & Realism Layer ===\n");

    // Ideal Bell state
    let ideal = bell_state()?.run()?;
    println!("Ideal Bell state:\n  {}\n", ideal);

    // Same circuit with realistic noise
    let model = NoiseModel::realistic();
    println!("Noise model: {:?}", model);

    println!("\nRunning Bell circuit 8 times with noise:");
    for i in 0..8 {
        let noisy_state = run_noisy(&bell_state()?, &model)?;
        let (idx, p) = most_probable(&noisy_state);
        println!("  run {:>2}: most probable |{:02b}\u{27e9} (p={:.3})  full state: {}", 
                 i+1, idx, p, noisy_state);
    }

    // Grover under noise
    println!("\n--- Grover under increasing noise ---");
    for (name, model) in [
        ("ideal", NoiseModel::ideal()),
        ("realistic", NoiseModel::realistic()),
        ("noisy", NoiseModel::noisy()),
    ] {
        let state = run_noisy(&grover_2qubit()?, &model)?;
        let (idx, p) = most_probable(&state);
        println!("  {:10} → |{:02b}\u{27e9} with p = {:.3}", name, idx, p);
    }

    println!("\nNoise layer ready. Real hardware is never perfect.");
    Ok(())
}
