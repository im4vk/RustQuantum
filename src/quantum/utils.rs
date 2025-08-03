//! Quantum utility functions
//!
//! This module provides utility functions for quantum operations,
//! measurements, and state analysis.

use crate::quantum::QuantumState;
use crate::QuantumError;
use num_complex::Complex64;
use std::collections::HashMap;

/// Measure all qubits in the computational basis
pub fn measure_all(state: &mut QuantumState) -> Vec<bool> {
    let measured_state = state.measure();
    (0..state.num_qubits())
        .map(|i| ((measured_state >> i) & 1) == 1)
        .collect()
}

/// Get measurement probabilities for all basis states
pub fn get_probabilities(state: &QuantumState) -> Vec<f64> {
    state.amplitudes.iter()
        .map(|amp| amp.norm_sqr())
        .collect()
}

/// Get the most likely measurement outcome
pub fn most_likely_outcome(state: &QuantumState) -> usize {
    state.amplitudes.iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.norm_sqr().partial_cmp(&b.norm_sqr()).unwrap())
        .map(|(i, _)| i)
        .unwrap_or(0)
}

/// Sample from the quantum state multiple times
pub fn sample_measurements(state: &QuantumState, num_samples: usize) -> HashMap<usize, usize> {
    let mut results = HashMap::new();
    
    for _ in 0..num_samples {
        let mut temp_state = state.clone();
        let measurement = temp_state.measure();
        *results.entry(measurement).or_insert(0) += 1;
    }
    
    results
}

/// Calculate the fidelity between two quantum states
pub fn fidelity(state1: &QuantumState, state2: &QuantumState) -> Result<f64, QuantumError> {
    if state1.num_qubits() != state2.num_qubits() {
        return Err(QuantumError::MathError(
            "States must have the same number of qubits".to_string()
        ));
    }
    
    let overlap: Complex64 = state1.amplitudes.iter()
        .zip(state2.amplitudes.iter())
        .map(|(a1, a2)| a1.conj() * a2)
        .sum();
    
    Ok(overlap.norm_sqr())
}

/// Calculate the trace distance between two quantum states
pub fn trace_distance(state1: &QuantumState, state2: &QuantumState) -> Result<f64, QuantumError> {
    if state1.num_qubits() != state2.num_qubits() {
        return Err(QuantumError::MathError(
            "States must have the same number of qubits".to_string()
        ));
    }
    
    let mut sum = 0.0;
    for i in 0..state1.num_states() {
        let diff = state1.amplitudes[i] - state2.amplitudes[i];
        sum += diff.norm_sqr();
    }
    
    Ok(sum.sqrt() / 2.0)
}

/// Check if a state is separable (not entangled) for two-qubit systems
pub fn is_separable_two_qubit(state: &QuantumState) -> Result<bool, QuantumError> {
    if state.num_qubits() != 2 {
        return Err(QuantumError::MathError(
            "Function only works for two-qubit states".to_string()
        ));
    }
    
    // A two-qubit state is separable if it can be written as |ψ⟩ = |a⟩ ⊗ |b⟩
    // This happens when the Schmidt rank is 1
    let a00 = state.get_amplitude(0); // |00⟩
    let a01 = state.get_amplitude(1); // |01⟩
    let a10 = state.get_amplitude(2); // |10⟩
    let a11 = state.get_amplitude(3); // |11⟩
    
    // Check if a00 * a11 == a01 * a10 (within numerical precision)
    let det = a00 * a11 - a01 * a10;
    Ok(det.norm() < 1e-10)
}

/// Convert a bit string to a decimal number
pub fn bits_to_decimal(bits: &[bool]) -> usize {
    bits.iter()
        .enumerate()
        .map(|(i, &bit)| if bit { 1 << i } else { 0 })
        .sum()
}

/// Convert a decimal number to a bit string
pub fn decimal_to_bits(num: usize, num_bits: usize) -> Vec<bool> {
    (0..num_bits)
        .map(|i| ((num >> i) & 1) == 1)
        .collect()
}

/// Create a computational basis state |n⟩
pub fn computational_basis_state(n: usize, num_qubits: usize) -> Result<QuantumState, QuantumError> {
    if n >= (1 << num_qubits) {
        return Err(QuantumError::InvalidGateOperation(
            format!("State {} requires more than {} qubits", n, num_qubits)
        ));
    }
    
    let mut amplitudes = vec![Complex64::new(0.0, 0.0); 1 << num_qubits];
    amplitudes[n] = Complex64::new(1.0, 0.0);
    
    Ok(QuantumState {
        amplitudes,
        num_qubits,
    })
}

/// Apply a global phase to the quantum state
pub fn apply_global_phase(state: &mut QuantumState, phase: f64) {
    let phase_factor = Complex64::new(0.0, phase).exp();
    for amplitude in &mut state.amplitudes {
        *amplitude *= phase_factor;
    }
}

/// Calculate the von Neumann entropy of a quantum state
pub fn von_neumann_entropy(state: &QuantumState) -> f64 {
    let mut entropy = 0.0;
    for amplitude in &state.amplitudes {
        let prob = amplitude.norm_sqr();
        if prob > 1e-15 {
            entropy -= prob * prob.ln();
        }
    }
    entropy
}

/// Check if two states are approximately equal within a tolerance
pub fn states_approximately_equal(state1: &QuantumState, state2: &QuantumState, tolerance: f64) -> bool {
    if state1.num_qubits() != state2.num_qubits() {
        return false;
    }
    
    for i in 0..state1.num_states() {
        let diff = state1.amplitudes[i] - state2.amplitudes[i];
        if diff.norm() > tolerance {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    // use crate::quantum::gates::*;
    use crate::quantum::QuantumCircuit;

    #[test]
    fn test_computational_basis_state() {
        let state = computational_basis_state(2, 2).unwrap(); // |10⟩
        assert_eq!(state.get_amplitude(2), Complex64::new(1.0, 0.0));
        assert_eq!(state.get_amplitude(0), Complex64::new(0.0, 0.0));
    }

    #[test]
    fn test_bits_conversion() {
        let bits = vec![false, true, false, true]; // 1010 -> 5 in little endian
        assert_eq!(bits_to_decimal(&bits), 10); // Wait, that's wrong
        
        // Actually: bit 0 = false (0), bit 1 = true (2), bit 2 = false (0), bit 3 = true (8)
        // So it should be 0 + 2 + 0 + 8 = 10
        assert_eq!(bits_to_decimal(&bits), 10);
        
        let recovered = decimal_to_bits(10, 4);
        assert_eq!(recovered, bits);
    }

    #[test]
    fn test_separable_state() {
        // |00⟩ is separable
        let state = QuantumState::new(2);
        assert!(is_separable_two_qubit(&state).unwrap());
        
        // Bell state |00⟩ + |11⟩ is not separable
        let bell_circuit = QuantumCircuit::bell_state();
        let bell_state = bell_circuit.run().unwrap();
        assert!(!is_separable_two_qubit(&bell_state).unwrap());
    }
}