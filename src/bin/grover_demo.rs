//! Grover's Algorithm Demo
//!
//! This demo showcases Grover's algorithm for quantum search,
//! demonstrating the quadratic speedup over classical search.

use quantum_computing_demo::algorithms::grover::{
    grover_search, create_predicate_oracle, GroverAlgorithm, 
    optimal_iterations, grover_speedup, Oracle
};
use std::io::{self, Write};

fn main() {
    println!("🔍 Grover's Algorithm Demo 🔍");
    println!("=============================");
    println!();
    println!("Grover's algorithm provides a quadratic speedup for searching");
    println!("unstructured databases and solving satisfiability problems.");
    println!();

    // Interactive search demo
    interactive_search_demo();
    
    // Predefined examples
    println!("\n🎯 Running demonstration examples:");
    println!("==================================");
    
    // Example 1: Simple search
    println!("\n📍 Example 1: Finding a specific number");
    example_simple_search();
    
    // Example 2: Multiple targets
    println!("\n📍 Example 2: Finding multiple targets");
    example_multiple_targets();
    
    // Example 3: Predicate search
    println!("\n📍 Example 3: Finding numbers satisfying a condition");
    example_predicate_search();
    
    // Example 4: Performance analysis
    println!("\n📍 Example 4: Performance analysis");
    example_performance_analysis();
    
    // Educational summary
    println!("\n🎓 Educational Summary:");
    println!("======================");
    explain_grover_algorithm();
}

fn interactive_search_demo() {
    println!("🎮 Interactive Search Demo");
    println!("==========================");
    
    loop {
        print!("Enter number of qubits (2-5) or 'q' to skip: ");
        io::stdout().flush().unwrap();
        
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();
        
        if input == "q" || input == "quit" {
            break;
        }
        
        let num_qubits = match input.parse::<usize>() {
            Ok(n) if n >= 2 && n <= 5 => n,
            _ => {
                println!("❌ Please enter a number between 2 and 5");
                continue;
            }
        };
        
        let total_states = 1 << num_qubits;
        println!("Database size: {} items (states 0 to {})", total_states, total_states - 1);
        
        print!("Enter target state to search for (0-{}): ", total_states - 1);
        io::stdout().flush().unwrap();
        
        let mut target_input = String::new();
        io::stdin().read_line(&mut target_input).unwrap();
        let target = match target_input.trim().parse::<usize>() {
            Ok(n) if n < total_states => n,
            _ => {
                println!("❌ Invalid target state");
                continue;
            }
        };
        
        println!("\n🔍 Searching for state |{:0width$b}⟩ (decimal {})", 
            target, target, width = num_qubits);
        
        run_grover_search(num_qubits, vec![target]);
        
        print!("\nTry another search? (y/n): ");
        io::stdout().flush().unwrap();
        let mut continue_input = String::new();
        io::stdin().read_line(&mut continue_input).unwrap();
        if continue_input.trim().to_lowercase() != "y" {
            break;
        }
    }
}

fn example_simple_search() {
    println!("Searching for |101⟩ in a 3-qubit database (8 items total)");
    run_grover_search(3, vec![5]); // 5 = 101 in binary
}

fn example_multiple_targets() {
    println!("Searching for multiple targets: |001⟩, |011⟩, |111⟩ in 3-qubit database");
    run_grover_search(3, vec![1, 3, 7]);
}

fn example_predicate_search() {
    println!("Finding all even numbers in a 4-qubit database (16 items)");
    
    let oracle = create_predicate_oracle(4, |x| x % 2 == 0);
    println!("Oracle created: {} marked items out of 16", oracle.num_marked_items());
    
    let grover = GroverAlgorithm::new(oracle);
    match grover.search() {
        Ok(result) => {
            println!("✅ Search completed!");
            println!("   Success probability: {:.3}", result.success_probability);
            println!("   Iterations used: {}", result.total_iterations);
            println!("   Found states: {:?}", result.found_states);
            
            // Verify all found states are even
            let all_even = result.found_states.iter().all(|&x| x % 2 == 0);
            println!("   Verification: All found states are even: {}", all_even);
        }
        Err(e) => println!("❌ Search failed: {}", e),
    }
}

fn example_performance_analysis() {
    println!("Comparing classical vs quantum search performance:");
    println!();
    
    let test_cases = vec![
        (2, 1), // 4 items, 1 target
        (3, 1), // 8 items, 1 target  
        (4, 1), // 16 items, 1 target
        (4, 2), // 16 items, 2 targets
        (5, 1), // 32 items, 1 target
    ];
    
    println!("| Qubits | Total | Targets | Classical | Quantum | Speedup |");
    println!("| ------ | ----- | ------- | --------- | ------- | ------- |");
    
    for (qubits, targets) in test_cases {
        let total_items = 1 << qubits;
        let classical_expected = total_items / (2 * targets);
        let quantum_iterations = optimal_iterations(total_items, targets);
        let speedup = grover_speedup(total_items, targets);
        
        println!("| {:6} | {:5} | {:7} | {:9} | {:7} | {:6.1}x |", 
            qubits, total_items, targets, classical_expected, quantum_iterations, speedup);
    }
    
    println!();
    println!("💡 Classical = expected number of queries for classical search");
    println!("💡 Quantum = optimal number of Grover iterations");
    println!("💡 Speedup = quadratic improvement O(√N) vs O(N)");
}

fn run_grover_search(num_qubits: usize, targets: Vec<usize>) {
    let total_items = 1 << num_qubits;
    
    println!("📊 Search parameters:");
    println!("   Database size: {} items", total_items);
    println!("   Target states: {:?}", targets);
    println!("   Classical expected: ~{} queries", total_items / (2 * targets.len()));
    println!("   Optimal quantum iterations: {}", optimal_iterations(total_items, targets.len()));
    println!("   Expected speedup: {:.1}x", grover_speedup(total_items, targets.len()));
    println!();
    
    match grover_search(num_qubits, targets.clone()) {
        Ok(result) => {
            println!("✅ Grover search completed!");
            println!("   Success probability: {:.3}", result.success_probability);
            println!("   Iterations used: {}", result.total_iterations);
            println!("   Found states: {:?}", result.found_states);
            
            // Show binary representation
            for &state in &result.found_states {
                println!("   State {} = |{:0width$b}⟩", state, state, width = num_qubits);
            }
            
            // Verification
            let correct_targets = result.found_states.iter()
                .all(|state| targets.contains(state));
            println!("   Verification: Found correct targets: {}", correct_targets);
            
            if result.success_probability > 0.8 {
                println!("   🎉 High success rate achieved!");
            } else if result.success_probability > 0.5 {
                println!("   ✓ Reasonable success rate");
            } else {
                println!("   ⚠️ Low success rate - might need iteration tuning");
            }
        }
        Err(e) => {
            println!("❌ Search failed: {}", e);
        }
    }
}

fn explain_grover_algorithm() {
    println!("Grover's algorithm has three main components:");
    println!();
    println!("1. 🔄 Initialization:");
    println!("   • Start with uniform superposition over all states");
    println!("   • Each state has equal amplitude 1/√N");
    println!("   • Creates quantum parallelism over entire search space");
    println!();
    println!("2. 🎯 Oracle:");
    println!("   • Marks target states by flipping their phase");
    println!("   • Implements the search criterion quantum mechanically");
    println!("   • Can be customized for different search problems");
    println!();
    println!("3. 🌀 Diffusion Operator:");
    println!("   • Reflects amplitudes about their average");
    println!("   • Amplifies marked states, suppresses unmarked ones");
    println!("   • Implements inversion about average technique");
    println!();
    println!("🔢 Iteration Count:");
    println!("   • Optimal: ~π/4 × √(N/M) iterations");
    println!("   • N = total items, M = marked items");
    println!("   • Too few: insufficient amplification");
    println!("   • Too many: over-rotation, decreased success probability");
    println!();
    println!("⚡ Complexity & Speedup:");
    println!("   • Classical search: O(N) - linear in database size");
    println!("   • Grover's algorithm: O(√N) - quadratic speedup!");
    println!("   • For 1 million items: 1000 vs ~500 operations");
    println!();
    println!("🎯 Applications:");
    println!("   • Database search (original motivation)");
    println!("   • SAT solving and constraint satisfaction");
    println!("   • Optimization problems");
    println!("   • Cryptanalysis and password cracking");
    println!();
    println!("🔬 Geometric Interpretation:");
    println!("   • 2D rotation in marked/unmarked subspace");
    println!("   • Each iteration rotates by fixed angle");
    println!("   • Success when rotation reaches marked subspace");
    println!();
    println!("💡 Note: Unlike Shor's algorithm, Grover provides 'only' quadratic");
    println!("    speedup, but it's optimal for unstructured search!");
}