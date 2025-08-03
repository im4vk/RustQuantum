//! Integration tests for quantum algorithms

use quantum_computing_demo::algorithms::shor::factorize_shor;
use quantum_computing_demo::algorithms::grover::{grover_search, create_predicate_oracle, GroverAlgorithm, SimpleOracle, Oracle};
use quantum_computing_demo::quantum::{QuantumState, QuantumCircuit};

#[test]
fn test_shor_small_composites() {
    let test_cases = vec![
        (15, vec![3, 5]),
        (21, vec![3, 7]),
        (35, vec![5, 7]),
    ];
    
    for (n, expected_factors) in test_cases {
        let result = factorize_shor(n);
        assert!(result.success, "Failed to factorize {}", n);
        
        let product: u64 = result.factors.iter().product();
        assert_eq!(product, n, "Factors don't multiply to original number");
        
        // Check that we found the expected prime factors
        let mut sorted_factors = result.factors.clone();
        sorted_factors.sort();
        let mut sorted_expected = expected_factors.clone();
        sorted_expected.sort();
        
        assert_eq!(sorted_factors, sorted_expected, 
            "Found factors {:?} don't match expected {:?} for {}", 
            sorted_factors, sorted_expected, n);
    }
}

#[test]
fn test_shor_edge_cases() {
    // Even number
    let result = factorize_shor(14);
    assert!(result.success);
    assert!(result.factors.contains(&2));
    
    // Prime number
    let result = factorize_shor(17);
    assert!(result.success);
    assert_eq!(result.factors, vec![17]);
    
    // Perfect power
    let result = factorize_shor(16); // 2^4
    assert!(result.success);
    // Verify product is correct (could be [2,8] or [4,4] or [2,2,2,2] etc.)
    let product: u64 = result.factors.iter().product();
    assert_eq!(product, 16);
    assert!(result.factors.iter().all(|&f| f > 1));
}

#[test]
fn test_grover_single_target() {
    let result = grover_search(3, vec![5]).unwrap(); // Find |101⟩ in 3-qubit space
    
    assert!(result.success_probability > 0.7, 
        "Success probability {} too low", result.success_probability);
    assert!(result.found_states.contains(&5), 
        "Didn't find target state 5 in {:?}", result.found_states);
}

#[test]
fn test_grover_multiple_targets() {
    let targets = vec![1, 3, 7]; // Multiple targets in 3-qubit space
    let result = grover_search(3, targets.clone()).unwrap();
    
    assert!(result.success_probability > 0.5, 
        "Success probability {} too low", result.success_probability);
    
    // Check that found states are all in the target set
    for &found in &result.found_states {
        assert!(targets.contains(&found), 
            "Found unexpected state {} not in targets {:?}", found, targets);
    }
}

#[test]
fn test_grover_predicate_oracle() {
    // Find even numbers in 4-bit space
    let oracle = create_predicate_oracle(4, |x| x % 2 == 0 && x > 0);
    let grover = GroverAlgorithm::new(oracle);
    let result = grover.search().unwrap();
    
    // Should find some even numbers
    assert!(!result.found_states.is_empty(), "No states found");
    
    // All found states should be even and positive
    for &state in &result.found_states {
        assert!(state % 2 == 0 && state > 0, 
            "Found state {} is not even and positive", state);
    }
}

#[test]
fn test_quantum_circuit_bell_state() {
    let circuit = QuantumCircuit::bell_state();
    let state = circuit.run().unwrap();
    
    // Bell state should have amplitudes only for |00⟩ and |11⟩
    let amp_00 = state.get_amplitude(0);
    let amp_01 = state.get_amplitude(1);
    let amp_10 = state.get_amplitude(2);
    let amp_11 = state.get_amplitude(3);
    
    // |00⟩ and |11⟩ should have equal amplitudes (1/√2)
    let expected_amp = 1.0 / 2.0_f64.sqrt();
    assert!((amp_00.norm() - expected_amp).abs() < 1e-10);
    assert!((amp_11.norm() - expected_amp).abs() < 1e-10);
    
    // |01⟩ and |10⟩ should have zero amplitude
    assert!(amp_01.norm() < 1e-10);
    assert!(amp_10.norm() < 1e-10);
    
    // State should be normalized
    assert!(state.is_normalized());
}

#[test]
fn test_quantum_state_measurement() {
    let state = QuantumState::uniform_superposition(2);
    
    // Measure multiple times and check distribution
    let mut measurements = vec![0; 4];
    for _ in 0..1000 {
        let mut temp_state = state.clone();
        let measurement = temp_state.measure();
        measurements[measurement] += 1;
    }
    
    // All states should be measured roughly equally (within statistical variance)
    for count in &measurements {
        assert!(*count > 200 && *count < 300, 
            "Measurement distribution not uniform: {:?}", measurements);
    }
}

#[test]
fn test_grover_oracle_functionality() {
    let oracle = SimpleOracle::new(3, vec![2, 5]); // Mark |010⟩ and |101⟩
    
    assert_eq!(oracle.num_qubits(), 3);
    assert_eq!(oracle.num_marked_items(), 2);
    assert!(oracle.is_marked(2));
    assert!(oracle.is_marked(5));
    assert!(!oracle.is_marked(0));
    assert!(!oracle.is_marked(7));
    
    // Test oracle application
    let mut state = QuantumState::uniform_superposition(3);
    oracle.apply(&mut state).unwrap();
    
    // Marked states should have negative amplitude
    assert!(state.get_amplitude(2).re < 0.0);
    assert!(state.get_amplitude(5).re < 0.0);
    
    // Unmarked states should still be positive
    assert!(state.get_amplitude(0).re > 0.0);
    assert!(state.get_amplitude(1).re > 0.0);
    assert!(state.get_amplitude(3).re > 0.0);
    assert!(state.get_amplitude(4).re > 0.0);
    assert!(state.get_amplitude(6).re > 0.0);
    assert!(state.get_amplitude(7).re > 0.0);
}

#[test]
fn test_quantum_circuit_ghz_state() {
    let circuit = QuantumCircuit::ghz_state(3);
    let state = circuit.run().unwrap();
    
    // GHZ state should have amplitudes only for |000⟩ and |111⟩
    let expected_amp = 1.0 / 2.0_f64.sqrt();
    
    assert!((state.get_amplitude(0).norm() - expected_amp).abs() < 1e-10); // |000⟩
    assert!((state.get_amplitude(7).norm() - expected_amp).abs() < 1e-10); // |111⟩
    
    // All other states should have zero amplitude
    for i in 1..7 {
        assert!(state.get_amplitude(i).norm() < 1e-10, 
            "State {} has non-zero amplitude in GHZ state", i);
    }
}

#[test] 
fn test_shor_algorithm_resource_estimation() {
    use quantum_computing_demo::algorithms::shor::estimate_resources;
    
    let (qubits, gates, bits) = estimate_resources(15);
    
    // For small numbers, should need reasonable resources
    assert!(qubits > 0 && qubits < 100);
    assert!(gates > 0);
    assert!(bits > 0.0 && bits < 10.0);
    
    // Larger numbers should need more resources
    let (qubits2, gates2, bits2) = estimate_resources(2048);
    assert!(qubits2 > qubits);
    assert!(gates2 > gates);
    assert!(bits2 > bits);
}

#[test]
fn test_grover_optimal_iterations() {
    use quantum_computing_demo::algorithms::grover::optimal_iterations;
    
    // Test cases with known optimal iteration counts
    assert_eq!(optimal_iterations(4, 1), 1);  // π/4 * √4 - 0.5 ≈ 1.07 → 1
    assert_eq!(optimal_iterations(16, 1), 3); // π/4 * √16 - 0.5 ≈ 2.64 → 3
    assert_eq!(optimal_iterations(8, 2), 1);  // π/4 * √4 - 0.5 ≈ 1.07 → 1
    assert_eq!(optimal_iterations(64, 4), 3); // π/4 * √16 - 0.5 ≈ 2.64 → 3
}

#[test]
fn test_comprehensive_shor_factorization() {
    // Test a range of composite numbers
    let test_numbers = vec![6, 10, 14, 15, 21, 22, 26, 33, 34, 35, 38, 39, 46, 51, 55, 57, 58];
    
    for n in test_numbers {
        let result = factorize_shor(n);
        assert!(result.success, "Failed to factorize {}: {}", n, result.message);
        
        let product: u64 = result.factors.iter().product();
        assert_eq!(product, n, "Factors {:?} don't multiply to {} for input {}", 
            result.factors, n, n);
        
        // Check that factors are all greater than 1
        for &factor in &result.factors {
            assert!(factor > 1, "Found trivial factor {} for {}", factor, n);
        }
    }
}