//! Quantum gate implementations
//!
//! This module provides implementations of all standard quantum gates
//! used in quantum algorithms, including single-qubit and multi-qubit gates.

use num_complex::Complex64;
use crate::quantum::QuantumState;
use crate::QuantumError;
use std::f64::consts::PI;

/// Trait for quantum gates that can be applied to quantum states
pub trait Gate {
    /// Apply the gate to a quantum state
    fn apply(&self, state: &mut QuantumState) -> Result<(), QuantumError>;
    
    /// Get the name of the gate for debugging
    fn name(&self) -> &str;
    
    /// Get the number of qubits this gate acts on
    fn num_qubits(&self) -> usize;
}

/// Pauli-X gate (bit flip): |0⟩ ↔ |1⟩
#[derive(Debug, Clone)]
pub struct PauliX {
    pub target: usize,
}

impl PauliX {
    pub fn new(target: usize) -> Self {
        PauliX { target }
    }
}

impl Gate for PauliX {
    fn apply(&self, state: &mut QuantumState) -> Result<(), QuantumError> {
        if self.target >= state.num_qubits() {
            return Err(QuantumError::InvalidQubitIndex(self.target));
        }

        for i in 0..state.num_states() {
            let flipped_state = i ^ (1 << self.target);
            if i < flipped_state {
                // Swap amplitudes
                let temp = state.amplitudes[i];
                state.amplitudes[i] = state.amplitudes[flipped_state];
                state.amplitudes[flipped_state] = temp;
            }
        }
        Ok(())
    }

    fn name(&self) -> &str { "PauliX" }
    fn num_qubits(&self) -> usize { 1 }
}

/// Pauli-Y gate: |0⟩ → i|1⟩, |1⟩ → -i|0⟩
#[derive(Debug, Clone)]
pub struct PauliY {
    pub target: usize,
}

impl PauliY {
    pub fn new(target: usize) -> Self {
        PauliY { target }
    }
}

impl Gate for PauliY {
    fn apply(&self, state: &mut QuantumState) -> Result<(), QuantumError> {
        if self.target >= state.num_qubits() {
            return Err(QuantumError::InvalidQubitIndex(self.target));
        }

        let mut new_amplitudes = state.amplitudes.clone();
        
        for i in 0..state.num_states() {
            let bit = (i >> self.target) & 1;
            let flipped_state = i ^ (1 << self.target);
            
            if bit == 0 {
                // |0⟩ → i|1⟩
                new_amplitudes[flipped_state] = Complex64::new(0.0, 1.0) * state.amplitudes[i];
            } else {
                // |1⟩ → -i|0⟩
                new_amplitudes[flipped_state] = Complex64::new(0.0, -1.0) * state.amplitudes[i];
            }
        }
        
        state.amplitudes = new_amplitudes;
        Ok(())
    }

    fn name(&self) -> &str { "PauliY" }
    fn num_qubits(&self) -> usize { 1 }
}

/// Pauli-Z gate (phase flip): |0⟩ → |0⟩, |1⟩ → -|1⟩
#[derive(Debug, Clone)]
pub struct PauliZ {
    pub target: usize,
}

impl PauliZ {
    pub fn new(target: usize) -> Self {
        PauliZ { target }
    }
}

impl Gate for PauliZ {
    fn apply(&self, state: &mut QuantumState) -> Result<(), QuantumError> {
        if self.target >= state.num_qubits() {
            return Err(QuantumError::InvalidQubitIndex(self.target));
        }

        for i in 0..state.num_states() {
            if (i >> self.target) & 1 == 1 {
                state.amplitudes[i] *= -1.0;
            }
        }
        Ok(())
    }

    fn name(&self) -> &str { "PauliZ" }
    fn num_qubits(&self) -> usize { 1 }
}

/// Hadamard gate: |0⟩ → (|0⟩ + |1⟩)/√2, |1⟩ → (|0⟩ - |1⟩)/√2
#[derive(Debug, Clone)]
pub struct Hadamard {
    pub target: usize,
}

impl Hadamard {
    pub fn new(target: usize) -> Self {
        Hadamard { target }
    }
}

impl Gate for Hadamard {
    fn apply(&self, state: &mut QuantumState) -> Result<(), QuantumError> {
        if self.target >= state.num_qubits() {
            return Err(QuantumError::InvalidQubitIndex(self.target));
        }

        let sqrt_2_inv = 1.0 / 2.0_f64.sqrt();
        let mut new_amplitudes = vec![Complex64::new(0.0, 0.0); state.num_states()];

        for i in 0..state.num_states() {
            let bit = (i >> self.target) & 1;
            let flipped_state = i ^ (1 << self.target);
            
            if bit == 0 {
                // |0⟩ component contributes to both |0⟩ and |1⟩
                new_amplitudes[i] += sqrt_2_inv * state.amplitudes[i];
                new_amplitudes[flipped_state] += sqrt_2_inv * state.amplitudes[i];
            } else {
                // |1⟩ component contributes to |0⟩ - |1⟩
                new_amplitudes[flipped_state] += sqrt_2_inv * state.amplitudes[i];
                new_amplitudes[i] -= sqrt_2_inv * state.amplitudes[i];
            }
        }

        state.amplitudes = new_amplitudes;
        Ok(())
    }

    fn name(&self) -> &str { "Hadamard" }
    fn num_qubits(&self) -> usize { 1 }
}

/// Phase gate: |0⟩ → |0⟩, |1⟩ → e^(iφ)|1⟩
#[derive(Debug, Clone)]
pub struct Phase {
    pub target: usize,
    pub angle: f64,
}

impl Phase {
    pub fn new(target: usize, angle: f64) -> Self {
        Phase { target, angle }
    }
    
    /// S gate (π/2 phase)
    pub fn s(target: usize) -> Self {
        Phase::new(target, PI / 2.0)
    }
    
    /// T gate (π/4 phase)
    pub fn t(target: usize) -> Self {
        Phase::new(target, PI / 4.0)
    }
}

impl Gate for Phase {
    fn apply(&self, state: &mut QuantumState) -> Result<(), QuantumError> {
        if self.target >= state.num_qubits() {
            return Err(QuantumError::InvalidQubitIndex(self.target));
        }

        let phase_factor = Complex64::new(0.0, self.angle).exp();
        
        for i in 0..state.num_states() {
            if (i >> self.target) & 1 == 1 {
                state.amplitudes[i] *= phase_factor;
            }
        }
        Ok(())
    }

    fn name(&self) -> &str { "Phase" }
    fn num_qubits(&self) -> usize { 1 }
}

/// Rotation gates around X, Y, Z axes
#[derive(Debug, Clone)]
pub struct RotationX {
    pub target: usize,
    pub angle: f64,
}

impl RotationX {
    pub fn new(target: usize, angle: f64) -> Self {
        RotationX { target, angle }
    }
}

impl Gate for RotationX {
    fn apply(&self, state: &mut QuantumState) -> Result<(), QuantumError> {
        if self.target >= state.num_qubits() {
            return Err(QuantumError::InvalidQubitIndex(self.target));
        }

        let cos_half = (self.angle / 2.0).cos();
        let sin_half = (self.angle / 2.0).sin();
        let mut new_amplitudes = vec![Complex64::new(0.0, 0.0); state.num_states()];

        for i in 0..state.num_states() {
            let bit = (i >> self.target) & 1;
            let flipped_state = i ^ (1 << self.target);
            
            if bit == 0 {
                new_amplitudes[i] += cos_half * state.amplitudes[i];
                new_amplitudes[flipped_state] += Complex64::new(0.0, -sin_half) * state.amplitudes[i];
            } else {
                new_amplitudes[flipped_state] += cos_half * state.amplitudes[i];
                new_amplitudes[i] += Complex64::new(0.0, -sin_half) * state.amplitudes[i];
            }
        }

        state.amplitudes = new_amplitudes;
        Ok(())
    }

    fn name(&self) -> &str { "RotationX" }
    fn num_qubits(&self) -> usize { 1 }
}

/// Controlled-NOT (CNOT) gate
#[derive(Debug, Clone)]
pub struct CNOT {
    pub control: usize,
    pub target: usize,
}

impl CNOT {
    pub fn new(control: usize, target: usize) -> Self {
        CNOT { control, target }
    }
}

impl Gate for CNOT {
    fn apply(&self, state: &mut QuantumState) -> Result<(), QuantumError> {
        if self.control >= state.num_qubits() || self.target >= state.num_qubits() {
            return Err(QuantumError::InvalidQubitIndex(
                std::cmp::max(self.control, self.target)
            ));
        }
        
        if self.control == self.target {
            return Err(QuantumError::InvalidGateOperation(
                "Control and target qubits must be different".to_string()
            ));
        }

        // Create a copy of amplitudes to avoid double-swapping
        let mut new_amplitudes = state.amplitudes.clone();
        
        for i in 0..state.num_states() {
            // Check if control qubit is |1⟩
            if (i >> self.control) & 1 == 1 {
                // Flip the target qubit
                let flipped_state = i ^ (1 << self.target);
                new_amplitudes[flipped_state] = state.amplitudes[i];
            } else {
                new_amplitudes[i] = state.amplitudes[i];
            }
        }
        
        state.amplitudes = new_amplitudes;
        Ok(())
    }

    fn name(&self) -> &str { "CNOT" }
    fn num_qubits(&self) -> usize { 2 }
}

/// Controlled-Z gate
#[derive(Debug, Clone)]
pub struct CZ {
    pub control: usize,
    pub target: usize,
}

impl CZ {
    pub fn new(control: usize, target: usize) -> Self {
        CZ { control, target }
    }
}

impl Gate for CZ {
    fn apply(&self, state: &mut QuantumState) -> Result<(), QuantumError> {
        if self.control >= state.num_qubits() || self.target >= state.num_qubits() {
            return Err(QuantumError::InvalidQubitIndex(
                std::cmp::max(self.control, self.target)
            ));
        }

        for i in 0..state.num_states() {
            // Apply phase if both control and target are |1⟩
            if ((i >> self.control) & 1) == 1 && ((i >> self.target) & 1) == 1 {
                state.amplitudes[i] *= -1.0;
            }
        }
        Ok(())
    }

    fn name(&self) -> &str { "CZ" }
    fn num_qubits(&self) -> usize { 2 }
}

/// Toffoli gate (CCX - Controlled-Controlled-NOT)
#[derive(Debug, Clone)]
pub struct Toffoli {
    pub control1: usize,
    pub control2: usize,
    pub target: usize,
}

impl Toffoli {
    pub fn new(control1: usize, control2: usize, target: usize) -> Self {
        Toffoli { control1, control2, target }
    }
}

impl Gate for Toffoli {
    fn apply(&self, state: &mut QuantumState) -> Result<(), QuantumError> {
        let qubits = [self.control1, self.control2, self.target];
        let max_qubit = qubits.iter().max().unwrap();
        if *max_qubit >= state.num_qubits() {
            return Err(QuantumError::InvalidQubitIndex(*max_qubit));
        }

        for i in 0..state.num_states() {
            // Check if both control qubits are |1⟩
            if ((i >> self.control1) & 1) == 1 && ((i >> self.control2) & 1) == 1 {
                // Flip the target qubit
                let flipped_state = i ^ (1 << self.target);
                if i < flipped_state {
                    let temp = state.amplitudes[i];
                    state.amplitudes[i] = state.amplitudes[flipped_state];
                    state.amplitudes[flipped_state] = temp;
                }
            }
        }
        Ok(())
    }

    fn name(&self) -> &str { "Toffoli" }
    fn num_qubits(&self) -> usize { 3 }
}

/// Controlled phase gate
#[derive(Debug, Clone)]
pub struct ControlledPhase {
    pub control: usize,
    pub target: usize,
    pub angle: f64,
}

impl ControlledPhase {
    pub fn new(control: usize, target: usize, angle: f64) -> Self {
        ControlledPhase { control, target, angle }
    }
}

impl Gate for ControlledPhase {
    fn apply(&self, state: &mut QuantumState) -> Result<(), QuantumError> {
        if self.control >= state.num_qubits() || self.target >= state.num_qubits() {
            return Err(QuantumError::InvalidQubitIndex(
                std::cmp::max(self.control, self.target)
            ));
        }

        let phase_factor = Complex64::new(0.0, self.angle).exp();
        
        for i in 0..state.num_states() {
            // Apply phase if control is |1⟩ and target is |1⟩
            if ((i >> self.control) & 1) == 1 && ((i >> self.target) & 1) == 1 {
                state.amplitudes[i] *= phase_factor;
            }
        }
        Ok(())
    }

    fn name(&self) -> &str { "ControlledPhase" }
    fn num_qubits(&self) -> usize { 2 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pauli_x() {
        let mut state = QuantumState::new(1);
        let gate = PauliX::new(0);
        gate.apply(&mut state).unwrap();
        
        assert_eq!(state.get_amplitude(0), Complex64::new(0.0, 0.0));
        assert_eq!(state.get_amplitude(1), Complex64::new(1.0, 0.0));
    }

    #[test]
    fn test_hadamard() {
        let mut state = QuantumState::new(1);
        let gate = Hadamard::new(0);
        gate.apply(&mut state).unwrap();
        
        let expected = Complex64::new(1.0 / 2.0_f64.sqrt(), 0.0);
        assert!((state.get_amplitude(0) - expected).norm() < 1e-10);
        assert!((state.get_amplitude(1) - expected).norm() < 1e-10);
    }

    #[test]
    fn test_cnot() {
        let mut state = QuantumState::new(2);
        // Set to |01⟩ (qubit 0=1, qubit 1=0, state index 1)
        state.set_amplitude(0, Complex64::new(0.0, 0.0));
        state.set_amplitude(1, Complex64::new(1.0, 0.0));
        
        let gate = CNOT::new(0, 1);  // Control=0, Target=1
        gate.apply(&mut state).unwrap();
        
        // Since control qubit 0 is |1⟩, target qubit 1 should flip: |01⟩ → |11⟩ (state index 3)
        assert_eq!(state.get_amplitude(3), Complex64::new(1.0, 0.0));
        assert_eq!(state.get_amplitude(1), Complex64::new(0.0, 0.0));
    }
}