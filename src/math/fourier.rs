//! Quantum Fourier Transform implementation
//!
//! This module implements the Quantum Fourier Transform (QFT) and its inverse,
//! which are essential components of Shor's algorithm.

use crate::quantum::{QuantumState, QuantumCircuit, Gate};
use crate::quantum::gates::{Hadamard, ControlledPhase};
use crate::QuantumError;
use num_complex::Complex64;
use std::f64::consts::PI;

/// Quantum Fourier Transform gate
#[derive(Debug, Clone)]
pub struct QFT {
    pub qubits: Vec<usize>,
    pub inverse: bool,
}

impl QFT {
    /// Create a QFT gate for the specified qubits
    pub fn new(qubits: Vec<usize>) -> Self {
        QFT { qubits, inverse: false }
    }

    /// Create an inverse QFT gate
    pub fn inverse(qubits: Vec<usize>) -> Self {
        QFT { qubits, inverse: true }
    }

    /// Create a QFT for a range of qubits
    pub fn range(start: usize, end: usize) -> Self {
        let qubits = (start..end).collect();
        QFT::new(qubits)
    }
}

impl Gate for QFT {
    fn apply(&self, state: &mut QuantumState) -> Result<(), QuantumError> {
        let n = self.qubits.len();
        if n == 0 {
            return Ok(());
        }

        // Check that all qubits are valid
        for &qubit in &self.qubits {
            if qubit >= state.num_qubits() {
                return Err(QuantumError::InvalidQubitIndex(qubit));
            }
        }

        if self.inverse {
            self.apply_inverse_qft(state)
        } else {
            self.apply_qft(state)
        }
    }

    fn name(&self) -> &str {
        if self.inverse { "QFT†" } else { "QFT" }
    }

    fn num_qubits(&self) -> usize {
        self.qubits.len()
    }
}

impl QFT {
    fn apply_qft(&self, state: &mut QuantumState) -> Result<(), QuantumError> {
        let n = self.qubits.len();
        
        for i in 0..n {
            // Apply Hadamard to qubit i
            let h_gate = Hadamard::new(self.qubits[i]);
            h_gate.apply(state)?;
            
            // Apply controlled phase gates
            for j in (i + 1)..n {
                let angle = 2.0 * PI / (1 << (j - i + 1)) as f64;
                let cp_gate = ControlledPhase::new(self.qubits[j], self.qubits[i], angle);
                cp_gate.apply(state)?;
            }
        }
        
        // Reverse the order of qubits (swap)
        self.swap_qubits(state)?;
        
        Ok(())
    }

    fn apply_inverse_qft(&self, state: &mut QuantumState) -> Result<(), QuantumError> {
        let n = self.qubits.len();
        
        // Reverse the order of qubits first
        self.swap_qubits(state)?;
        
        for i in (0..n).rev() {
            // Apply controlled phase gates (in reverse order with negative angles)
            for j in ((i + 1)..n).rev() {
                let angle = -2.0 * PI / (1 << (j - i + 1)) as f64;
                let cp_gate = ControlledPhase::new(self.qubits[j], self.qubits[i], angle);
                cp_gate.apply(state)?;
            }
            
            // Apply Hadamard to qubit i
            let h_gate = Hadamard::new(self.qubits[i]);
            h_gate.apply(state)?;
        }
        
        Ok(())
    }

    fn swap_qubits(&self, state: &mut QuantumState) -> Result<(), QuantumError> {
        let n = self.qubits.len();
        
        for i in 0..(n / 2) {
            let q1 = self.qubits[i];
            let q2 = self.qubits[n - 1 - i];
            self.swap_two_qubits(state, q1, q2)?;
        }
        
        Ok(())
    }

    fn swap_two_qubits(&self, state: &mut QuantumState, q1: usize, q2: usize) -> Result<(), QuantumError> {
        if q1 == q2 {
            return Ok(());
        }
        
        let num_states = state.num_states();
        let mask1 = 1 << q1;
        let mask2 = 1 << q2;
        
        for i in 0..num_states {
            let bit1 = (i & mask1) != 0;
            let bit2 = (i & mask2) != 0;
            
            if bit1 != bit2 {
                let swapped = i ^ mask1 ^ mask2;
                if i < swapped {
                    let temp = state.amplitudes[i];
                    state.amplitudes[i] = state.amplitudes[swapped];
                    state.amplitudes[swapped] = temp;
                }
            }
        }
        
        Ok(())
    }
}

/// Build a QFT circuit using elementary gates
pub fn build_qft_circuit(qubits: &[usize]) -> QuantumCircuit {
    let n = qubits.len();
    let max_qubit = qubits.iter().max().copied().unwrap_or(0);
    let mut circuit = QuantumCircuit::new(max_qubit + 1);
    
    for i in 0..n {
        circuit.h(qubits[i]).unwrap();
        
        for j in (i + 1)..n {
            let angle = 2.0 * PI / (1 << (j - i + 1)) as f64;
            circuit.controlled_phase(qubits[j], qubits[i], angle).unwrap();
        }
    }
    
    // Add swap gates to reverse qubit order
    for i in 0..(n / 2) {
        // Swap using three CNOTs
        let q1 = qubits[i];
        let q2 = qubits[n - 1 - i];
        circuit.cnot(q1, q2).unwrap();
        circuit.cnot(q2, q1).unwrap();
        circuit.cnot(q1, q2).unwrap();
    }
    
    circuit
}

/// Classical Discrete Fourier Transform for comparison
pub fn classical_dft(input: &[Complex64]) -> Vec<Complex64> {
    let n = input.len();
    let mut output = vec![Complex64::new(0.0, 0.0); n];
    
    for k in 0..n {
        for j in 0..n {
            let angle = -2.0 * PI * (k * j) as f64 / n as f64;
            let twiddle = Complex64::new(0.0, angle).exp();
            output[k] += input[j] * twiddle;
        }
    }
    
    output
}

/// Classical Inverse Discrete Fourier Transform
pub fn classical_idft(input: &[Complex64]) -> Vec<Complex64> {
    let n = input.len();
    let mut output = vec![Complex64::new(0.0, 0.0); n];
    
    for k in 0..n {
        for j in 0..n {
            let angle = 2.0 * PI * (k * j) as f64 / n as f64;
            let twiddle = Complex64::new(0.0, angle).exp();
            output[k] += input[j] * twiddle;
        }
        output[k] /= n as f64;
    }
    
    output
}

/// Extract frequency information from QFT result
pub fn extract_period(measurements: &[usize], total_measurements: usize, _register_size: usize) -> Vec<(usize, f64)> {
    use std::collections::HashMap;
    
    let mut frequency_counts = HashMap::new();
    for &measurement in measurements {
        *frequency_counts.entry(measurement).or_insert(0) += 1;
    }
    
    let mut frequencies: Vec<(usize, f64)> = frequency_counts
        .into_iter()
        .map(|(freq, count)| (freq, count as f64 / total_measurements as f64))
        .collect();
    
    frequencies.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    frequencies
}

/// Phase estimation using QFT
pub fn phase_estimation(
    _eigenstate: &QuantumState,
    _unitary_power: fn(&mut QuantumState, usize) -> Result<(), QuantumError>,
    precision_bits: usize
) -> Result<f64, QuantumError> {
    // Create a circuit for phase estimation
    let total_qubits = precision_bits + _eigenstate.num_qubits();
    let mut circuit = QuantumCircuit::new(total_qubits);
    
    // Initialize precision qubits in superposition
    for i in 0..precision_bits {
        circuit.h(i)?;
    }
    
    // Apply controlled unitary operations
    for i in 0..precision_bits {
        let _power = 1 << i;
        // This is a simplified version - in practice, we'd need to implement
        // controlled versions of the unitary
        // For now, we'll return a placeholder
    }
    
    // Apply inverse QFT to precision register
    let _qft = QFT::inverse((0..precision_bits).collect());
    
    // This is a simplified implementation
    Ok(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quantum::utils::computational_basis_state;

    #[test]
    fn test_qft_creation() {
        let qft = QFT::new(vec![0, 1, 2]);
        assert_eq!(qft.num_qubits(), 3);
        assert_eq!(qft.name(), "QFT");
        
        let iqft = QFT::inverse(vec![0, 1, 2]);
        assert_eq!(iqft.name(), "QFT†");
    }

    #[test]
    fn test_qft_on_basis_state() {
        let mut state = computational_basis_state(0, 2).unwrap();
        let qft = QFT::new(vec![0, 1]);
        qft.apply(&mut state).unwrap();
        
        // QFT of |00⟩ should give uniform superposition
        for i in 0..4 {
            let expected_amplitude = 0.5; // 1/√4
            assert!((state.get_amplitude(i).norm() - expected_amplitude).abs() < 1e-10);
        }
    }

    #[test]
    fn test_classical_dft() {
        let input = vec![
            Complex64::new(1.0, 0.0),
            Complex64::new(0.0, 0.0),
            Complex64::new(0.0, 0.0),
            Complex64::new(0.0, 0.0),
        ];
        
        let output = classical_dft(&input);
        
        // DFT of [1,0,0,0] should be [1,1,1,1]
        for amp in &output {
            assert!((amp.norm() - 1.0).abs() < 1e-10);
        }
    }

    #[test]
    fn test_dft_idft_inverse() {
        let input = vec![
            Complex64::new(1.0, 0.0),
            Complex64::new(2.0, 1.0),
            Complex64::new(-1.0, 0.5),
            Complex64::new(0.5, -2.0),
        ];
        
        let dft_result = classical_dft(&input);
        let recovered = classical_idft(&dft_result);
        
        for (original, recovered) in input.iter().zip(recovered.iter()) {
            assert!((original - recovered).norm() < 1e-10);
        }
    }
}