//! Grover's Algorithm for Unstructured Search
//!
//! This module implements Grover's algorithm, which provides a quadratic
//! speedup for searching unstructured databases.

use crate::quantum::QuantumState;
use crate::quantum::utils::sample_measurements;
use crate::QuantumError;
use std::collections::HashMap;
use std::f64::consts::PI;

/// Oracle function trait for Grover's algorithm
pub trait Oracle {
    /// Apply the oracle to mark target states
    fn apply(&self, state: &mut QuantumState) -> Result<(), QuantumError>;
    
    /// Get the number of qubits the oracle operates on
    fn num_qubits(&self) -> usize;
    
    /// Get the number of marked items
    fn num_marked_items(&self) -> usize;
    
    /// Check if a given state is marked by the oracle
    fn is_marked(&self, state: usize) -> bool;
    
    /// Get a description of the oracle
    fn description(&self) -> String;
}

/// Simple oracle that marks specific states
#[derive(Debug, Clone)]
pub struct SimpleOracle {
    pub num_qubits: usize,
    pub marked_states: Vec<usize>,
}

impl SimpleOracle {
    pub fn new(num_qubits: usize, marked_states: Vec<usize>) -> Self {
        SimpleOracle { num_qubits, marked_states }
    }
    
    /// Create an oracle that marks a single state
    pub fn single_item(num_qubits: usize, marked_state: usize) -> Self {
        SimpleOracle::new(num_qubits, vec![marked_state])
    }
}

impl Oracle for SimpleOracle {
    fn apply(&self, state: &mut QuantumState) -> Result<(), QuantumError> {
        if state.num_qubits() != self.num_qubits {
            return Err(QuantumError::InvalidGateOperation(
                format!("Oracle expects {} qubits, got {}", self.num_qubits, state.num_qubits())
            ));
        }

        // Apply phase flip to marked states
        for &marked_state in &self.marked_states {
            if marked_state < state.num_states() {
                state.amplitudes[marked_state] *= -1.0;
            }
        }
        
        Ok(())
    }

    fn num_qubits(&self) -> usize {
        self.num_qubits
    }

    fn num_marked_items(&self) -> usize {
        self.marked_states.len()
    }

    fn is_marked(&self, state: usize) -> bool {
        self.marked_states.contains(&state)
    }

    fn description(&self) -> String {
        format!("Simple oracle marking states: {:?}", self.marked_states)
    }
}

/// Oracle for searching based on a boolean function
pub struct FunctionOracle {
    pub num_qubits: usize,
    pub predicate: Box<dyn Fn(usize) -> bool>,
    pub marked_states: Vec<usize>,
}

impl FunctionOracle {
    pub fn new<F>(num_qubits: usize, predicate: F) -> Self 
    where 
        F: Fn(usize) -> bool + 'static,
    {
        let mut marked_states = Vec::new();
        let num_states = 1 << num_qubits;
        
        for state in 0..num_states {
            if predicate(state) {
                marked_states.push(state);
            }
        }
        
        FunctionOracle {
            num_qubits,
            predicate: Box::new(predicate),
            marked_states,
        }
    }
}

impl Oracle for FunctionOracle {
    fn apply(&self, state: &mut QuantumState) -> Result<(), QuantumError> {
        if state.num_qubits() != self.num_qubits {
            return Err(QuantumError::InvalidGateOperation(
                format!("Oracle expects {} qubits, got {}", self.num_qubits, state.num_qubits())
            ));
        }

        for &marked_state in &self.marked_states {
            if marked_state < state.num_states() {
                state.amplitudes[marked_state] *= -1.0;
            }
        }
        
        Ok(())
    }

    fn num_qubits(&self) -> usize {
        self.num_qubits
    }

    fn num_marked_items(&self) -> usize {
        self.marked_states.len()
    }

    fn is_marked(&self, state: usize) -> bool {
        (self.predicate)(state)
    }

    fn description(&self) -> String {
        format!("Function oracle with {} marked states", self.marked_states.len())
    }
}

/// Grover's algorithm implementation
pub struct GroverAlgorithm<O: Oracle> {
    pub oracle: O,
    pub num_qubits: usize,
    pub num_iterations: usize,
}

impl<O: Oracle> GroverAlgorithm<O> {
    /// Create a new Grover algorithm instance
    pub fn new(oracle: O) -> Self {
        let num_qubits = oracle.num_qubits();
        let num_marked = oracle.num_marked_items();
        let total_states = 1 << num_qubits;
        
        // Calculate optimal number of iterations: ≈ π/4 * √(N/M)
        let num_iterations = optimal_iterations(total_states, num_marked);
        
        GroverAlgorithm {
            oracle,
            num_qubits,
            num_iterations,
        }
    }

    /// Set a custom number of iterations
    pub fn with_iterations(mut self, iterations: usize) -> Self {
        self.num_iterations = iterations;
        self
    }

    /// Run Grover's algorithm
    pub fn search(&self) -> Result<GroverResult, QuantumError> {
        println!("Running Grover's algorithm with {} iterations", self.num_iterations);
        println!("Oracle: {}", self.oracle.description());
        
        // Step 1: Initialize uniform superposition
        let mut state = QuantumState::uniform_superposition(self.num_qubits);
        
        println!("Initial state probabilities:");
        self.print_state_info(&state);

        // Step 2: Apply Grover iterations
        for iteration in 0..self.num_iterations {
            println!("\nIteration {}/{}", iteration + 1, self.num_iterations);
            
            // Apply oracle
            self.oracle.apply(&mut state)?;
            
            // Apply diffusion operator
            self.apply_diffusion_operator(&mut state)?;
            
            if iteration < 3 || iteration == self.num_iterations - 1 {
                println!("After iteration {}, state probabilities:", iteration + 1);
                self.print_state_info(&state);
            }
        }

        // Step 3: Measure and analyze results
        let measurements = sample_measurements(&state, 1000);
        let result = self.analyze_measurements(&measurements);
        
        Ok(GroverResult {
            found_states: result.0,
            success_probability: result.1,
            total_iterations: self.num_iterations,
            measurements: measurements,
        })
    }

    /// Apply the diffusion operator (amplitude amplification about average)
    fn apply_diffusion_operator(&self, state: &mut QuantumState) -> Result<(), QuantumError> {
        // The diffusion operator is: 2|s⟩⟨s| - I
        // where |s⟩ is the uniform superposition state
        // This reflects amplitudes about their average
        
        // Calculate the average amplitude
        let sum: num_complex::Complex64 = state.amplitudes.iter().sum();
        let average = sum / (state.num_states() as f64);
        
        // Apply the reflection: amplitude → 2*average - amplitude
        for amplitude in &mut state.amplitudes {
            *amplitude = 2.0 * average - *amplitude;
        }
        
        Ok(())
    }

    /// Print information about the current state
    fn print_state_info(&self, state: &QuantumState) {
        let mut marked_prob = 0.0;
        let mut unmarked_prob = 0.0;
        
        for i in 0..state.num_states() {
            let prob = state.probability(i);
            if self.oracle.is_marked(i) {
                marked_prob += prob;
                if prob > 0.01 {
                    println!("  Marked state |{:0width$b}⟩ ({}): {:.4}", 
                        i, i, prob, width = self.num_qubits);
                }
            } else {
                unmarked_prob += prob;
            }
        }
        
        println!("  Total marked probability: {:.4}", marked_prob);
        println!("  Total unmarked probability: {:.4}", unmarked_prob);
    }

    /// Analyze measurement results
    fn analyze_measurements(&self, measurements: &HashMap<usize, usize>) -> (Vec<usize>, f64) {
        let total_measurements: usize = measurements.values().sum();
        let mut found_states = Vec::new();
        let mut success_count = 0;
        
        // Find the most frequently measured states
        let mut sorted_measurements: Vec<(usize, usize)> = measurements.iter()
            .map(|(&state, &count)| (state, count))
            .collect();
        sorted_measurements.sort_by(|a, b| b.1.cmp(&a.1));
        
        println!("\nMeasurement results:");
        for (state, count) in sorted_measurements.iter().take(5) {
            let probability = *count as f64 / total_measurements as f64;
            let is_marked = self.oracle.is_marked(*state);
            
            if is_marked {
                found_states.push(*state);
                success_count += count;
            }
            
            println!("  State |{:0width$b}⟩ ({}): {} measurements ({:.3}) {}",
                state, state, count, probability,
                if is_marked { "✓ MARKED" } else { "" },
                width = self.num_qubits);
        }
        
        let success_probability = success_count as f64 / total_measurements as f64;
        (found_states, success_probability)
    }
}

/// Result of Grover's algorithm
#[derive(Debug)]
pub struct GroverResult {
    pub found_states: Vec<usize>,
    pub success_probability: f64,
    pub total_iterations: usize,
    pub measurements: HashMap<usize, usize>,
}

impl GroverResult {
    /// Check if the algorithm successfully found marked items
    pub fn is_successful(&self, threshold: f64) -> bool {
        self.success_probability >= threshold
    }

    /// Get the most likely found state
    pub fn best_result(&self) -> Option<usize> {
        self.found_states.first().copied()
    }
}

/// Convenience function to run Grover's algorithm with a simple oracle
pub fn grover_search(num_qubits: usize, marked_states: Vec<usize>) -> Result<GroverResult, QuantumError> {
    let oracle = SimpleOracle::new(num_qubits, marked_states);
    let grover = GroverAlgorithm::new(oracle);
    grover.search()
}

/// Create a Grover oracle for finding numbers satisfying a predicate
pub fn create_predicate_oracle<F>(num_qubits: usize, predicate: F) -> FunctionOracle
where
    F: Fn(usize) -> bool + 'static,
{
    FunctionOracle::new(num_qubits, predicate)
}

/// Calculate the optimal number of Grover iterations
pub fn optimal_iterations(total_items: usize, marked_items: usize) -> usize {
    if marked_items == 0 {
        return 0;
    }
    
    let ratio = total_items as f64 / marked_items as f64;
    ((PI / 4.0) * ratio.sqrt() - 0.5).max(0.0).round() as usize
}

/// Estimate the speedup provided by Grover's algorithm
pub fn grover_speedup(total_items: usize, marked_items: usize) -> f64 {
    if marked_items == 0 {
        return 1.0;
    }
    
    let classical_expected = total_items as f64 / (2.0 * marked_items as f64);
    let quantum_iterations = optimal_iterations(total_items, marked_items) as f64;
    
    classical_expected / quantum_iterations
}

#[cfg(test)]
mod tests {
    use super::*;
    // use crate::quantum::utils::computational_basis_state;

    #[test]
    fn test_simple_oracle() {
        let oracle = SimpleOracle::single_item(2, 3); // Mark |11⟩
        assert_eq!(oracle.num_qubits(), 2);
        assert_eq!(oracle.num_marked_items(), 1);
        assert!(oracle.is_marked(3));
        assert!(!oracle.is_marked(0));
    }

    #[test]
    fn test_oracle_application() {
        let mut state = QuantumState::uniform_superposition(2);
        let oracle = SimpleOracle::single_item(2, 1); // Mark |01⟩
        
        oracle.apply(&mut state).unwrap();
        
        // The amplitude for state |01⟩ should be negative
        assert!(state.get_amplitude(1).re < 0.0);
        // Other amplitudes should remain positive
        assert!(state.get_amplitude(0).re > 0.0);
    }

    #[test]
    fn test_grover_single_item() {
        let oracle = SimpleOracle::single_item(2, 2); // Search for |10⟩
        let grover = GroverAlgorithm::new(oracle);
        
        let result = grover.search().unwrap();
        
        // Should find the marked state with high probability
        assert!(result.success_probability > 0.8);
        assert!(result.found_states.contains(&2));
    }

    #[test]
    fn test_function_oracle() {
        // Find even numbers in 3-bit space
        let oracle = create_predicate_oracle(3, |x| x % 2 == 0);
        assert_eq!(oracle.num_marked_items(), 4); // 0, 2, 4, 6
        
        let grover = GroverAlgorithm::new(oracle);
        let result = grover.search().unwrap();
        
        // Should find some even numbers
        assert!(!result.found_states.is_empty());
        for &state in &result.found_states {
            assert_eq!(state % 2, 0);
        }
    }

    #[test]
    fn test_optimal_iterations() {
        assert_eq!(optimal_iterations(4, 1), 1); // π/4 * √4 ≈ 1.57 → 2
        assert_eq!(optimal_iterations(16, 1), 3); // π/4 * √16 ≈ 3.14 → 3
        assert_eq!(optimal_iterations(8, 2), 1); // π/4 * √4 ≈ 1.57 → 2
    }

    #[test]
    fn test_grover_speedup() {
        let speedup = grover_speedup(16, 1);
        // Classical: 16/2 = 8, Quantum: ~3 iterations → speedup ~2.7
        assert!(speedup > 2.0 && speedup < 4.0);
    }

    #[test]
    fn test_diffusion_operator() {
        let oracle = SimpleOracle::single_item(2, 0);
        let grover = GroverAlgorithm::new(oracle);
        
        let mut state = QuantumState::uniform_superposition(2);
        grover.apply_diffusion_operator(&mut state).unwrap();
        
        // After diffusion, the state should still be normalized
        assert!(state.is_normalized());
    }
}