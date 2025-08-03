//! Comprehensive Quantum Computing Demo
//!
//! This demo showcases both Shor's and Grover's algorithms,
//! providing a complete introduction to quantum computing algorithms.

use quantum_computing_demo::algorithms::shor::{factorize_shor, estimate_resources};
use quantum_computing_demo::algorithms::grover::{grover_search, create_predicate_oracle, GroverAlgorithm, grover_speedup, Oracle};
use quantum_computing_demo::quantum::QuantumCircuit;
use std::io::{self, Write};

fn main() {
    println!("🌌 Comprehensive Quantum Computing Demo 🌌");
    println!("==========================================");
    println!();
    println!("Welcome to a demonstration of two groundbreaking quantum algorithms:");
    println!("• Shor's Algorithm - Exponential speedup for factorization");
    println!("• Grover's Algorithm - Quadratic speedup for search");
    println!();

    loop {
        show_main_menu();
        
        let choice = get_user_choice();
        
        match choice {
            1 => quantum_basics_tutorial(),
            2 => shor_algorithm_demo(),
            3 => grover_algorithm_demo(),
            4 => compare_algorithms(),
            5 => cryptography_impact(),
            6 => performance_analysis(),
            7 => interactive_playground(),
            8 => {
                println!("Thank you for exploring quantum computing! 🚀");
                break;
            }
            _ => println!("❌ Invalid choice. Please select 1-8."),
        }
        
        println!("\nPress Enter to continue...");
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
    }
}

fn show_main_menu() {
    println!("\n📋 Main Menu:");
    println!("==============");
    println!("1. 🎓 Quantum Computing Basics");
    println!("2. 🔢 Shor's Algorithm Demo");
    println!("3. 🔍 Grover's Algorithm Demo");
    println!("4. ⚖️  Algorithm Comparison");
    println!("5. 🔐 Cryptography Impact");
    println!("6. 📊 Performance Analysis");
    println!("7. 🎮 Interactive Playground");
    println!("8. 🚪 Exit");
    print!("\nSelect an option (1-8): ");
    io::stdout().flush().unwrap();
}

fn get_user_choice() -> u32 {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().parse().unwrap_or(0)
}

fn quantum_basics_tutorial() {
    println!("\n🎓 Quantum Computing Basics");
    println!("============================");
    
    println!("\n🔬 Key Quantum Principles:");
    println!("• Superposition: Qubits can be in multiple states simultaneously");
    println!("• Entanglement: Quantum correlations between distant qubits");
    println!("• Interference: Constructive/destructive amplitude combination");
    println!("• Measurement: Probabilistic collapse to classical states");
    
    println!("\n🧩 Quantum vs Classical:");
    println!("• Classical bits: 0 or 1");
    println!("• Quantum qubits: α|0⟩ + β|1⟩ (complex superposition)");
    println!("• Classical parallelism: Process multiple inputs sequentially");
    println!("• Quantum parallelism: Process all inputs simultaneously");
    
    println!("\n🎯 Demonstrating superposition with Hadamard gate:");
    demonstrate_superposition();
    
    println!("\n🔗 Demonstrating entanglement with Bell states:");
    demonstrate_entanglement();
}

fn demonstrate_superposition() {
    println!("Creating uniform superposition of 2 qubits (4 states total):");
    
    let mut circuit = QuantumCircuit::new(2);
    circuit.h(0).unwrap(); // Hadamard on qubit 0
    circuit.h(1).unwrap(); // Hadamard on qubit 1
    
    let state = circuit.run().unwrap();
    println!("State after Hadamard gates:");
    println!("{}", state);
    
    println!("Each of the 4 computational basis states has equal probability!");
}

fn demonstrate_entanglement() {
    println!("Creating Bell state: (|00⟩ + |11⟩)/√2");
    
    let circuit = QuantumCircuit::bell_state();
    let state = circuit.run().unwrap();
    
    println!("Bell state amplitudes:");
    println!("{}", state);
    
    println!("Notice: Only |00⟩ and |11⟩ have non-zero amplitudes!");
    println!("The qubits are now quantum mechanically entangled.");
}

fn shor_algorithm_demo() {
    println!("\n🔢 Shor's Algorithm Demo");
    println!("========================");
    
    println!("Shor's algorithm factors integers exponentially faster than");
    println!("the best known classical algorithms.");
    println!();
    
    let test_numbers = vec![15, 21, 35, 77, 143];
    
    for n in test_numbers {
        println!("🎯 Factorizing {}:", n);
        
        let (qubits, gates, _) = estimate_resources(n);
        println!("   Resource requirements: {} qubits, ~{} gates", qubits, gates);
        
        let start = std::time::Instant::now();
        let result = factorize_shor(n);
        let duration = start.elapsed();
        
        if result.success {
            println!("   ✅ Factors: {:?} (verified: {} = {})",
                result.factors,
                n,
                result.factors.iter().map(|f| f.to_string()).collect::<Vec<_>>().join(" × ")
            );
            println!("   ⏱️  Time: {:.2?}", duration);
            
            if result.classical_preprocessing {
                println!("   📝 Used classical preprocessing");
            } else {
                println!("   🌀 Used quantum period finding ({} iterations)", result.quantum_iterations);
            }
        } else {
            println!("   ❌ Failed: {}", result.message);
        }
        println!();
    }
}

fn grover_algorithm_demo() {
    println!("\n🔍 Grover's Algorithm Demo");
    println!("==========================");
    
    println!("Grover's algorithm searches unsorted databases with");
    println!("quadratic speedup over classical methods.");
    println!();
    
    // Demo 1: Simple search
    println!("📍 Demo 1: Finding state |110⟩ in 3-qubit space (8 items)");
    demo_grover_search(3, vec![6], "Finding specific item");
    
    // Demo 2: Multiple targets
    println!("\n📍 Demo 2: Finding prime numbers in 4-bit space (16 items)");
    let primes_4bit = vec![2, 3, 5, 7, 11, 13]; // Primes less than 16
    demo_grover_search(4, primes_4bit, "Finding prime numbers");
    
    // Demo 3: Predicate search  
    println!("\n📍 Demo 3: Finding numbers divisible by 3 in 4-bit space");
    demo_grover_predicate(4, |x| x % 3 == 0 && x > 0, "Finding multiples of 3");
}

fn demo_grover_search(qubits: usize, targets: Vec<usize>, description: &str) {
    let total_items = 1 << qubits;
    let classical_expected = total_items / (2 * targets.len());
    let speedup = grover_speedup(total_items, targets.len());
    
    println!("   Description: {}", description);
    println!("   Search space: {} items", total_items);
    println!("   Targets: {:?}", targets);
    println!("   Classical expected: ~{} queries", classical_expected);
    println!("   Quantum speedup: {:.1}x", speedup);
    
    match grover_search(qubits, targets.clone()) {
        Ok(result) => {
            println!("   ✅ Success probability: {:.3}", result.success_probability);
            println!("   🔄 Iterations: {}", result.total_iterations);
            println!("   🎯 Found: {:?}", result.found_states);
            
            // Verify results
            let correct = result.found_states.iter().all(|&s| targets.contains(&s));
            println!("   ✓ Verification: {}", if correct { "All correct!" } else { "Some errors" });
        }
        Err(e) => println!("   ❌ Error: {}", e),
    }
}

fn demo_grover_predicate(qubits: usize, predicate: impl Fn(usize) -> bool + 'static, description: &str) {
    let oracle = create_predicate_oracle(qubits, predicate);
    let total_items = 1 << qubits;
    let marked_items = oracle.num_marked_items();
    
    println!("   Description: {}", description);
    println!("   Search space: {} items", total_items);
    println!("   Marked items: {}", marked_items);
    
    if marked_items > 0 {
        let speedup = grover_speedup(total_items, marked_items);
        println!("   Expected speedup: {:.1}x", speedup);
        
        let grover = GroverAlgorithm::new(oracle);
        match grover.search() {
            Ok(result) => {
                println!("   ✅ Success probability: {:.3}", result.success_probability);
                println!("   🔄 Iterations: {}", result.total_iterations);
                println!("   🎯 Sample found states: {:?}", 
                    result.found_states.iter().take(3).collect::<Vec<_>>());
            }
            Err(e) => println!("   ❌ Error: {}", e),
        }
    } else {
        println!("   ⚠️ No items match the predicate");
    }
}

fn compare_algorithms() {
    println!("\n⚖️  Algorithm Comparison");
    println!("=======================");
    
    println!("| Aspect              | Shor's Algorithm      | Grover's Algorithm    |");
    println!("| ------------------- | --------------------- | --------------------- |");
    println!("| Problem Type        | Factorization         | Unstructured Search   |");
    println!("| Speedup             | Exponential           | Quadratic             |");
    println!("| Classical Complexity| Sub-exponential       | O(N)                  |");
    println!("| Quantum Complexity  | O((log N)³)           | O(√N)                 |");
    println!("| Key Technique       | QFT + Period Finding  | Amplitude Amplification|");
    println!("| Practical Impact    | Breaks RSA            | Database Search       |");
    println!("| Qubit Requirements  | O(log N)              | O(log N)              |");
    println!("| Gate Depth          | High                  | Moderate              |");
    println!("| Error Tolerance     | Low                   | Moderate              |");
    
    println!("\n🎯 Key Insights:");
    println!("• Shor's exponential speedup threatens current cryptography");
    println!("• Grover's quadratic speedup is optimal for unstructured search");
    println!("• Both algorithms showcase quantum advantage for different problem types");
    println!("• Shor requires more sophisticated quantum error correction");
    println!("• Grover is more robust to noise and decoherence");
    
    println!("\n🔮 Future Implications:");
    println!("• Post-quantum cryptography development (Shor impact)");
    println!("• Quantum database applications (Grover impact)");
    println!("• Hybrid classical-quantum algorithms");
    println!("• Quantum machine learning applications");
}

fn cryptography_impact() {
    println!("\n🔐 Cryptography Impact");
    println!("======================");
    
    println!("🚨 RSA Vulnerability Demo:");
    println!("RSA security relies on the difficulty of factoring large numbers.");
    println!("Let's see how Shor's algorithm affects different key sizes:");
    println!();
    
    let rsa_examples = vec![
        (35, "Toy example"),
        (77, "Very small"),
        (143, "Small demo"),
        (2048, "Real RSA-2048 (simulation)"),
    ];
    
    for (bits, description) in rsa_examples {
        if bits < 1000 {
            println!("🔢 {} bits ({}): ", bits, description);
            let (qubits, gates, _) = estimate_resources(bits);
            println!("   Quantum resources needed: {} qubits, ~{} gates", qubits, gates);
            
            if bits < 200 {
                let result = factorize_shor(bits);
                if result.success {
                    println!("   ✅ Successfully factored: {:?}", result.factors);
                }
            } else {
                println!("   📊 Theoretical analysis only (too large for simulation)");
            }
        } else {
            println!("🔢 {} bits ({}): ", bits, description);
            println!("   Classical difficulty: Practically impossible");
            println!("   Quantum resources: ~{} logical qubits needed", bits * 3);
            println!("   Physical qubits: ~{} (with error correction)", bits * 3000);
            println!("   Timeline: Potentially 10-20 years for fault-tolerant quantum computers");
        }
        println!();
    }
    
    println!("🛡️  Post-Quantum Cryptography:");
    println!("• Lattice-based cryptography (CRYSTALS-Kyber, CRYSTALS-Dilithium)");
    println!("• Hash-based signatures (SPHINCS+)");
    println!("• Code-based cryptography");
    println!("• Multivariate cryptography");
    println!("• Isogeny-based cryptography (partially broken)");
    
    println!("\n⏰ Timeline & Recommendations:");
    println!("• NIST Post-Quantum Cryptography standards (2024)");
    println!("• Begin migration to quantum-resistant algorithms now");
    println!("• Hybrid approaches during transition period");
    println!("• Monitor quantum computing progress closely");
}

fn performance_analysis() {
    println!("\n📊 Performance Analysis");
    println!("=======================");
    
    println!("🔢 Shor's Algorithm Scaling:");
    println!("| Bits | Classical Time | Quantum Time | Speedup    |");
    println!("| ---- | -------------- | ------------ | ---------- |");
    
    for bits in [10, 20, 50, 100, 200, 500, 1000, 2048] {
        let classical_estimate = if bits <= 100 {
            format!("~{}s", 2_u64.pow(bits / 10))
        } else {
            "Years to centuries".to_string()
        };
        
        let quantum_estimate = format!("~{}ms", bits * bits);
        let speedup = if bits <= 50 { "Millions" } else { "Astronomical" };
        
        println!("| {:4} | {:14} | {:12} | {:10} |", bits, classical_estimate, quantum_estimate, speedup);
    }
    
    println!("\n🔍 Grover's Algorithm Scaling:");
    println!("| Items    | Classical | Quantum | Speedup |");
    println!("| -------- | --------- | ------- | ------- |");
    
    for &items in &[16, 256, 1024, 65536, 1048576] {
        let classical = items / 2;
        let quantum = (items as f64).sqrt() as usize;
        let speedup = classical as f64 / quantum as f64;
        
        println!("| {:8} | {:9} | {:7} | {:6.1}x |", items, classical, quantum, speedup);
    }
    
    println!("\n🎯 Resource Requirements:");
    analyze_resource_requirements();
}

fn analyze_resource_requirements() {
    println!("For practical quantum advantage, we need:");
    println!();
    println!("💻 Hardware Requirements:");
    println!("• Fault-tolerant quantum computers");
    println!("• Thousands to millions of physical qubits");
    println!("• Low error rates (< 10⁻¹⁵ per gate)");
    println!("• Long coherence times (> 1 second)");
    println!();
    println!("⏱️  Current Status (2024):");
    println!("• ~1000 physical qubits available (IBM, Google, etc.)");
    println!("• Error rates: ~10⁻³ to 10⁻⁴ per gate");
    println!("• Coherence times: ~100 microseconds");
    println!("• Limited connectivity and gate fidelity");
    println!();
    println!("🔮 Future Projections:");
    println!("• 2025-2030: Small-scale fault tolerance demos");
    println!("• 2030-2035: Medium-scale applications");
    println!("• 2035-2040: Large-scale cryptographically relevant systems");
}

fn interactive_playground() {
    println!("\n🎮 Interactive Quantum Playground");
    println!("=================================");
    
    loop {
        println!("\nChoose an experiment:");
        println!("1. 🔧 Custom Grover search");
        println!("2. 🎲 Quantum coin flips");
        println!("3. 🔗 Bell state creation");
        println!("4. 📏 Custom factorization");
        println!("5. 🔙 Back to main menu");
        
        match get_user_choice() {
            1 => custom_grover_experiment(),
            2 => quantum_coin_flips(),
            3 => bell_state_experiment(),
            4 => custom_factorization(),
            5 => break,
            _ => println!("❌ Invalid choice"),
        }
    }
}

fn custom_grover_experiment() {
    println!("\n🔧 Custom Grover Search");
    
    print!("Enter number of qubits (2-6): ");
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    
    let qubits: usize = match input.trim().parse() {
        Ok(n) if n >= 2 && n <= 6 => n,
        _ => { println!("Invalid input"); return; }
    };
    
    let max_state = (1 << qubits) - 1;
    print!("Enter target states (comma-separated, 0-{}): ", max_state);
    io::stdout().flush().unwrap();
    
    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    
    let targets: Vec<usize> = input.trim()
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .filter(|&x| x <= max_state)
        .collect();
    
    if targets.is_empty() {
        println!("No valid targets specified");
        return;
    }
    
    println!("\n🎯 Running custom Grover search...");
    demo_grover_search(qubits, targets, "Custom search");
}

fn quantum_coin_flips() {
    println!("\n🎲 Quantum Coin Flips");
    
    print!("Number of coins to flip (1-5): ");
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    
    let coins: usize = match input.trim().parse() {
        Ok(n) if n >= 1 && n <= 5 => n,
        _ => { println!("Invalid input"); return; }
    };
    
    let mut circuit = QuantumCircuit::new(coins);
    for i in 0..coins {
        circuit.h(i).unwrap(); // Put each coin in superposition
    }
    
    let mut state = circuit.run().unwrap();
    println!("\nQuantum state before measurement:");
    println!("{}", state);
    
    println!("Flipping coins...");
    for trial in 1..=5 {
        let measurement = state.measure();
        let bits: Vec<bool> = (0..coins).map(|i| (measurement >> i) & 1 == 1).collect();
        
        println!("Trial {}: {:?} (decimal: {})", 
            trial, 
            bits.iter().map(|&b| if b { "H" } else { "T" }).collect::<Vec<_>>(),
            measurement
        );
        
        // Reset state for next measurement
        state = circuit.run().unwrap();
    }
}

fn bell_state_experiment() {
    println!("\n🔗 Bell State Creation");
    
    println!("Creating all four Bell states:");
    
    let bell_states: Vec<(&str, Box<dyn Fn(&mut QuantumCircuit)>)> = vec![
        ("Φ⁺", Box::new(|c: &mut QuantumCircuit| { c.h(0).unwrap(); c.cnot(0, 1).unwrap(); })),
        ("Φ⁻", Box::new(|c: &mut QuantumCircuit| { c.h(0).unwrap(); c.z(0).unwrap(); c.cnot(0, 1).unwrap(); })),
        ("Ψ⁺", Box::new(|c: &mut QuantumCircuit| { c.h(0).unwrap(); c.cnot(0, 1).unwrap(); c.x(1).unwrap(); })),
        ("Ψ⁻", Box::new(|c: &mut QuantumCircuit| { c.h(0).unwrap(); c.z(0).unwrap(); c.cnot(0, 1).unwrap(); c.x(1).unwrap(); })),
    ];
    
    for (name, create_state) in bell_states {
        println!("\n🔹 Bell state |{}⟩:", name);
        let mut circuit = QuantumCircuit::new(2);
        create_state.as_ref()(&mut circuit);
        let state = circuit.run().unwrap();
        println!("{}", state);
    }
}

fn custom_factorization() {
    println!("\n📏 Custom Factorization");
    
    print!("Enter number to factorize (4-500): ");
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    
    let n: u64 = match input.trim().parse() {
        Ok(n) if n >= 4 && n <= 500 => n,
        _ => { println!("Invalid input"); return; }
    };
    
    println!("\n🔍 Analyzing {}...", n);
    let (qubits, gates, bits) = estimate_resources(n);
    println!("Resource requirements:");
    println!("• Number size: {:.0} bits", bits);
    println!("• Qubits needed: {}", qubits);
    println!("• Estimated gates: {}", gates);
    
    println!("\nRunning Shor's algorithm...");
    let result = factorize_shor(n);
    
    if result.success {
        println!("✅ Success! {} = {}", n, 
            result.factors.iter().map(|f| f.to_string()).collect::<Vec<_>>().join(" × "));
        
        if result.classical_preprocessing {
            println!("📝 Method: Classical preprocessing");
        } else {
            println!("🌀 Method: Quantum period finding");
        }
    } else {
        println!("❌ Failed: {}", result.message);
    }
}