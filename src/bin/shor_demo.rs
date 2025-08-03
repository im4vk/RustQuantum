//! Shor's Algorithm Demo
//!
//! This demo showcases Shor's algorithm for integer factorization,
//! demonstrating the quantum advantage in cryptography.

use quantum_computing_demo::algorithms::shor::{factorize_shor, estimate_resources};
use std::io::{self, Write};

fn main() {
    println!("🌟 Shor's Algorithm Demo 🌟");
    println!("=============================");
    println!();
    println!("Shor's algorithm is a quantum algorithm that can efficiently factorize");
    println!("large integers, which has significant implications for RSA cryptography.");
    println!();

    // Interactive mode
    loop {
        print!("Enter a number to factorize (or 'q' to quit): ");
        io::stdout().flush().unwrap();
        
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();
        
        if input == "q" || input == "quit" {
            break;
        }
        
        match input.parse::<u64>() {
            Ok(n) => {
                if n < 2 {
                    println!("❌ Please enter a number greater than 1");
                    continue;
                }
                
                println!("\n🔍 Factorizing {} using Shor's algorithm...", n);
                demonstrate_shor(n);
            }
            Err(_) => {
                println!("❌ Invalid input. Please enter a valid number.");
            }
        }
        
        println!();
    }
    
    // Demonstrate with pre-selected examples
    println!("\n🎯 Running demos with example numbers:");
    println!("=====================================");
    
    let examples = vec![15, 21, 35, 77, 91, 143];
    for n in examples {
        println!("\n📊 Example: Factorizing {}", n);
        demonstrate_shor(n);
    }
    
    println!("\n🎓 Educational Summary:");
    println!("======================");
    explain_shor_algorithm();
}

fn demonstrate_shor(n: u64) {
    // Show resource estimation
    let (qubits, gates, bit_length) = estimate_resources(n);
    println!("📈 Resource Estimation:");
    println!("   • Input size: {:.0} bits", bit_length);
    println!("   • Qubits needed: {}", qubits);
    println!("   • Estimated gates: {}", gates);
    
    // Run the algorithm
    let start_time = std::time::Instant::now();
    let result = factorize_shor(n);
    let duration = start_time.elapsed();
    
    // Display results
    println!("⏱️  Execution time: {:.2?}", duration);
    println!("🎯 Results:");
    
    if result.success {
        println!("   ✅ Success! Factors found: {:?}", result.factors);
        println!("   🔍 Verification: {} = {}", n, 
            result.factors.iter().map(|f| f.to_string()).collect::<Vec<_>>().join(" × "));
        
        if result.classical_preprocessing {
            println!("   📝 Method: Classical preprocessing");
        } else {
            println!("   🌀 Method: Quantum period finding");
            println!("   🔄 Quantum iterations: {}", result.quantum_iterations);
        }
    } else {
        println!("   ❌ Failed: {}", result.message);
        if result.quantum_iterations > 0 {
            println!("   🔄 Quantum attempts made: {}", result.quantum_iterations);
        }
    }
}

fn explain_shor_algorithm() {
    println!("Shor's algorithm consists of three main parts:");
    println!();
    println!("1. 🔍 Classical Preprocessing:");
    println!("   • Check for even numbers, perfect powers, and primes");
    println!("   • Use trial division for small factors");
    println!("   • These steps provide immediate answers for many cases");
    println!();
    println!("2. 🌀 Quantum Period Finding:");
    println!("   • Choose random 'a' coprime to N");
    println!("   • Use quantum circuits to find the period r of a^x mod N");
    println!("   • Quantum Fourier Transform extracts period information");
    println!();
    println!("3. 📊 Classical Post-processing:");
    println!("   • Use the period r to compute gcd(a^(r/2) ± 1, N)");
    println!("   • Extract factors from these gcd calculations");
    println!("   • Verify the factorization");
    println!();
    println!("🔐 Cryptographic Impact:");
    println!("   • RSA encryption relies on factorization being hard");
    println!("   • Shor's algorithm makes it efficient on quantum computers");
    println!("   • This necessitates post-quantum cryptography");
    println!();
    println!("⚡ Complexity:");
    println!("   • Classical best: sub-exponential (still very slow)");
    println!("   • Shor's algorithm: polynomial time (exponential speedup!)");
    println!();
    println!("💡 Note: This simulation uses classical computation to demonstrate");
    println!("    the algorithm's structure. Real quantum hardware would provide");
    println!("    the exponential speedup for large numbers.");
}