//! Quantum state representation and manipulation
//!
//! This module implements the fundamental quantum state representation using
//! complex amplitude vectors and provides operations for state manipulation.

use num_complex::Complex64;
use rand::Rng;
use std::fmt;
use crate::QuantumError;

/// Represents a quantum state as a vector of complex amplitudes
///
/// The quantum state |ψ⟩ = Σᵢ αᵢ|i⟩ where αᵢ are complex amplitudes
/// and |i⟩ are computational basis states.
#[derive(Debug, Clone)]
pub struct QuantumState {
    /// Complex amplitudes for each basis state
    pub amplitudes: Vec<Complex64>,
    /// Number of qubits in the system
    pub num_qubits: usize,
}

impl QuantumState {
    /// Create a new quantum state with n qubits in the |00...0⟩ state
    pub fn new(num_qubits: usize) -> Self {
        let num_states = 1 << num_qubits; // 2^n states
        let mut amplitudes = vec![Complex64::new(0.0, 0.0); num_states];
        amplitudes[0] = Complex64::new(1.0, 0.0); // |00...0⟩ state
        
        QuantumState {
            amplitudes,
            num_qubits,
        }
    }

    /// Create a quantum state from a vector of amplitudes
    pub fn from_amplitudes(amplitudes: Vec<Complex64>) -> Result<Self, QuantumError> {
        let num_states = amplitudes.len();
        
        // Check if the number of states is a power of 2
        if num_states == 0 || (num_states & (num_states - 1)) != 0 {
            return Err(QuantumError::InvalidGateOperation(
                "Number of amplitudes must be a power of 2".to_string()
            ));
        }
        
        let num_qubits = (num_states as f64).log2() as usize;
        
        Ok(QuantumState {
            amplitudes,
            num_qubits,
        })
    }

    /// Create a uniform superposition state |+⟩^⊗n = (1/√2ⁿ) Σᵢ |i⟩
    pub fn uniform_superposition(num_qubits: usize) -> Self {
        let num_states = 1 << num_qubits;
        let amplitude = Complex64::new(1.0 / (num_states as f64).sqrt(), 0.0);
        let amplitudes = vec![amplitude; num_states];
        
        QuantumState {
            amplitudes,
            num_qubits,
        }
    }

    /// Get the number of qubits
    pub fn num_qubits(&self) -> usize {
        self.num_qubits
    }

    /// Get the number of basis states (2^n)
    pub fn num_states(&self) -> usize {
        self.amplitudes.len()
    }

    /// Get the amplitude for a specific basis state
    pub fn get_amplitude(&self, state: usize) -> Complex64 {
        if state < self.amplitudes.len() {
            self.amplitudes[state]
        } else {
            Complex64::new(0.0, 0.0)
        }
    }

    /// Set the amplitude for a specific basis state
    pub fn set_amplitude(&mut self, state: usize, amplitude: Complex64) {
        if state < self.amplitudes.len() {
            self.amplitudes[state] = amplitude;
        }
    }

    /// Calculate the probability of measuring a specific basis state
    pub fn probability(&self, state: usize) -> f64 {
        if state < self.amplitudes.len() {
            self.amplitudes[state].norm_sqr()
        } else {
            0.0
        }
    }

    /// Normalize the quantum state to ensure Σᵢ |αᵢ|² = 1
    pub fn normalize(&mut self) {
        let norm_squared: f64 = self.amplitudes.iter()
            .map(|amp| amp.norm_sqr())
            .sum();
        
        if norm_squared > 0.0 {
            let norm = norm_squared.sqrt();
            for amplitude in &mut self.amplitudes {
                *amplitude /= norm;
            }
        }
    }

    /// Check if the state is normalized (within numerical precision)
    pub fn is_normalized(&self) -> bool {
        let norm_squared: f64 = self.amplitudes.iter()
            .map(|amp| amp.norm_sqr())
            .sum();
        (norm_squared - 1.0).abs() < 1e-10
    }

    /// Perform a measurement on the quantum state
    /// Returns the measured state and collapses the quantum state
    pub fn measure(&mut self) -> usize {
        let mut rng = rand::thread_rng();
        let random_value: f64 = rng.gen();
        
        let mut cumulative_probability = 0.0;
        for (state, amplitude) in self.amplitudes.iter().enumerate() {
            cumulative_probability += amplitude.norm_sqr();
            if random_value <= cumulative_probability {
                // Collapse to the measured state
                self.amplitudes.fill(Complex64::new(0.0, 0.0));
                self.amplitudes[state] = Complex64::new(1.0, 0.0);
                return state;
            }
        }
        
        // Fallback (should not happen with proper normalization)
        let last_state = self.amplitudes.len() - 1;
        self.amplitudes.fill(Complex64::new(0.0, 0.0));
        self.amplitudes[last_state] = Complex64::new(1.0, 0.0);
        last_state
    }

    /// Measure a specific qubit without affecting other qubits
    pub fn measure_qubit(&mut self, qubit: usize) -> Result<bool, QuantumError> {
        if qubit >= self.num_qubits {
            return Err(QuantumError::InvalidQubitIndex(qubit));
        }

        // Calculate probability of measuring |0⟩ for the specified qubit
        let mut prob_zero = 0.0;
        for state in 0..self.num_states() {
            if (state >> qubit) & 1 == 0 {
                prob_zero += self.amplitudes[state].norm_sqr();
            }
        }

        let mut rng = rand::thread_rng();
        let measured_zero = rng.gen::<f64>() < prob_zero;

        // Collapse the state based on measurement result
        let norm_factor = if measured_zero { prob_zero.sqrt() } else { (1.0 - prob_zero).sqrt() };
        
        if norm_factor > 0.0 {
            for state in 0..self.num_states() {
                let qubit_value = (state >> qubit) & 1 == 1;
                if qubit_value == measured_zero {
                    // Zero out amplitudes that don't match measurement
                    self.amplitudes[state] = Complex64::new(0.0, 0.0);
                } else {
                    // Renormalize remaining amplitudes
                    self.amplitudes[state] /= norm_factor;
                }
            }
        }

        Ok(!measured_zero)
    }

    /// Get the expected value of a Pauli-Z measurement on a specific qubit
    pub fn expectation_z(&self, qubit: usize) -> f64 {
        if qubit >= self.num_qubits {
            return 0.0;
        }

        let mut expectation = 0.0;
        for state in 0..self.num_states() {
            let sign = if (state >> qubit) & 1 == 0 { 1.0 } else { -1.0 };
            expectation += sign * self.amplitudes[state].norm_sqr();
        }
        expectation
    }

    /// Create a copy of the quantum state
    pub fn clone_state(&self) -> Self {
        self.clone()
    }
}

impl fmt::Display for QuantumState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Quantum State ({} qubits):", self.num_qubits)?;
        for (state, amplitude) in self.amplitudes.iter().enumerate() {
            if amplitude.norm_sqr() > 1e-10 {
                let binary = format!("{:0width$b}", state, width = self.num_qubits);
                writeln!(f, "  |{}⟩: {:.6} (prob: {:.6})", 
                    binary, amplitude, amplitude.norm_sqr())?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_state() {
        let state = QuantumState::new(2);
        assert_eq!(state.num_qubits(), 2);
        assert_eq!(state.num_states(), 4);
        assert_eq!(state.get_amplitude(0), Complex64::new(1.0, 0.0));
        assert_eq!(state.get_amplitude(1), Complex64::new(0.0, 0.0));
    }

    #[test]
    fn test_uniform_superposition() {
        let state = QuantumState::uniform_superposition(2);
        let expected_amplitude = Complex64::new(0.5, 0.0);
        for i in 0..4 {
            assert!((state.get_amplitude(i) - expected_amplitude).norm() < 1e-10);
        }
    }

    #[test]
    fn test_normalization() {
        let mut state = QuantumState::new(2);
        state.set_amplitude(0, Complex64::new(1.0, 0.0));
        state.set_amplitude(1, Complex64::new(1.0, 0.0));
        
        assert!(!state.is_normalized());
        state.normalize();
        assert!(state.is_normalized());
    }

    #[test]
    fn test_probability() {
        let state = QuantumState::uniform_superposition(2);
        for i in 0..4 {
            assert!((state.probability(i) - 0.25).abs() < 1e-10);
        }
    }
}