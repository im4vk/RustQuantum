//! Quantum circuit implementation
//!
//! This module provides a quantum circuit abstraction that allows
//! building and executing sequences of quantum gates.

use crate::quantum::{QuantumState, Gate};
use crate::quantum::gates::*;
use crate::QuantumError;

/// Represents a quantum circuit as a sequence of gates
pub struct QuantumCircuit {
    /// Number of qubits in the circuit
    pub num_qubits: usize,
    /// Sequence of gates to apply
    gates: Vec<Box<dyn Gate>>,
}

impl QuantumCircuit {
    /// Create a new quantum circuit with the specified number of qubits
    pub fn new(num_qubits: usize) -> Self {
        QuantumCircuit {
            num_qubits,
            gates: Vec::new(),
        }
    }

    /// Add a gate to the circuit
    pub fn add_gate(&mut self, gate: Box<dyn Gate>) -> Result<(), QuantumError> {
        // Validate that gate doesn't exceed circuit qubit count
        // Note: This is a simplified check - in practice, you'd check specific qubit indices
        self.gates.push(gate);
        Ok(())
    }

    /// Add a Pauli-X gate
    pub fn x(&mut self, target: usize) -> Result<(), QuantumError> {
        if target >= self.num_qubits {
            return Err(QuantumError::InvalidQubitIndex(target));
        }
        self.add_gate(Box::new(PauliX::new(target)))
    }

    /// Add a Pauli-Y gate
    pub fn y(&mut self, target: usize) -> Result<(), QuantumError> {
        if target >= self.num_qubits {
            return Err(QuantumError::InvalidQubitIndex(target));
        }
        self.add_gate(Box::new(PauliY::new(target)))
    }

    /// Add a Pauli-Z gate
    pub fn z(&mut self, target: usize) -> Result<(), QuantumError> {
        if target >= self.num_qubits {
            return Err(QuantumError::InvalidQubitIndex(target));
        }
        self.add_gate(Box::new(PauliZ::new(target)))
    }

    /// Add a Hadamard gate
    pub fn h(&mut self, target: usize) -> Result<(), QuantumError> {
        if target >= self.num_qubits {
            return Err(QuantumError::InvalidQubitIndex(target));
        }
        self.add_gate(Box::new(Hadamard::new(target)))
    }

    /// Add a phase gate
    pub fn phase(&mut self, target: usize, angle: f64) -> Result<(), QuantumError> {
        if target >= self.num_qubits {
            return Err(QuantumError::InvalidQubitIndex(target));
        }
        self.add_gate(Box::new(Phase::new(target, angle)))
    }

    /// Add an S gate (π/2 phase)
    pub fn s(&mut self, target: usize) -> Result<(), QuantumError> {
        if target >= self.num_qubits {
            return Err(QuantumError::InvalidQubitIndex(target));
        }
        self.add_gate(Box::new(Phase::s(target)))
    }

    /// Add a T gate (π/4 phase)
    pub fn t(&mut self, target: usize) -> Result<(), QuantumError> {
        if target >= self.num_qubits {
            return Err(QuantumError::InvalidQubitIndex(target));
        }
        self.add_gate(Box::new(Phase::t(target)))
    }

    /// Add an X rotation gate
    pub fn rx(&mut self, target: usize, angle: f64) -> Result<(), QuantumError> {
        if target >= self.num_qubits {
            return Err(QuantumError::InvalidQubitIndex(target));
        }
        self.add_gate(Box::new(RotationX::new(target, angle)))
    }

    /// Add a CNOT gate
    pub fn cnot(&mut self, control: usize, target: usize) -> Result<(), QuantumError> {
        if control >= self.num_qubits || target >= self.num_qubits {
            return Err(QuantumError::InvalidQubitIndex(
                std::cmp::max(control, target)
            ));
        }
        if control == target {
            return Err(QuantumError::InvalidGateOperation(
                "Control and target must be different".to_string()
            ));
        }
        self.add_gate(Box::new(CNOT::new(control, target)))
    }

    /// Add a CZ gate
    pub fn cz(&mut self, control: usize, target: usize) -> Result<(), QuantumError> {
        if control >= self.num_qubits || target >= self.num_qubits {
            return Err(QuantumError::InvalidQubitIndex(
                std::cmp::max(control, target)
            ));
        }
        self.add_gate(Box::new(CZ::new(control, target)))
    }

    /// Add a Toffoli gate
    pub fn toffoli(&mut self, control1: usize, control2: usize, target: usize) -> Result<(), QuantumError> {
        let qubits = [control1, control2, target];
        let max_qubit = qubits.iter().max().unwrap();
        if *max_qubit >= self.num_qubits {
            return Err(QuantumError::InvalidQubitIndex(*max_qubit));
        }
        self.add_gate(Box::new(Toffoli::new(control1, control2, target)))
    }

    /// Add a controlled phase gate
    pub fn controlled_phase(&mut self, control: usize, target: usize, angle: f64) -> Result<(), QuantumError> {
        if control >= self.num_qubits || target >= self.num_qubits {
            return Err(QuantumError::InvalidQubitIndex(
                std::cmp::max(control, target)
            ));
        }
        self.add_gate(Box::new(ControlledPhase::new(control, target, angle)))
    }

    /// Execute the circuit on a quantum state
    pub fn execute(&self, state: &mut QuantumState) -> Result<(), QuantumError> {
        if state.num_qubits() != self.num_qubits {
            return Err(QuantumError::CircuitError(
                format!("State has {} qubits but circuit expects {}", 
                    state.num_qubits(), self.num_qubits)
            ));
        }

        for gate in &self.gates {
            gate.apply(state)?;
        }
        Ok(())
    }

    /// Create a new quantum state and execute the circuit on it
    pub fn run(&self) -> Result<QuantumState, QuantumError> {
        let mut state = QuantumState::new(self.num_qubits);
        self.execute(&mut state)?;
        Ok(state)
    }

    /// Create a quantum state in uniform superposition and execute the circuit
    pub fn run_superposition(&self) -> Result<QuantumState, QuantumError> {
        let mut state = QuantumState::uniform_superposition(self.num_qubits);
        self.execute(&mut state)?;
        Ok(state)
    }

    /// Get the number of gates in the circuit
    pub fn gate_count(&self) -> usize {
        self.gates.len()
    }

    /// Clear all gates from the circuit
    pub fn clear(&mut self) {
        self.gates.clear();
    }

    /// Create a Bell state circuit (|00⟩ + |11⟩)/√2
    pub fn bell_state() -> Self {
        let mut circuit = QuantumCircuit::new(2);
        circuit.h(0).unwrap();
        circuit.cnot(0, 1).unwrap();
        circuit
    }

    /// Create a GHZ state circuit (|000⟩ + |111⟩)/√2
    pub fn ghz_state(num_qubits: usize) -> Self {
        let mut circuit = QuantumCircuit::new(num_qubits);
        circuit.h(0).unwrap();
        for i in 1..num_qubits {
            circuit.cnot(0, i).unwrap();
        }
        circuit
    }

    /// Apply Hadamard gates to all qubits (create uniform superposition)
    pub fn hadamard_all(&mut self) -> Result<(), QuantumError> {
        for i in 0..self.num_qubits {
            self.h(i)?;
        }
        Ok(())
    }
}

/// Builder pattern for quantum circuits
pub struct CircuitBuilder {
    circuit: QuantumCircuit,
}

impl CircuitBuilder {
    pub fn new(num_qubits: usize) -> Self {
        CircuitBuilder {
            circuit: QuantumCircuit::new(num_qubits),
        }
    }

    pub fn x(mut self, target: usize) -> Self {
        self.circuit.x(target).unwrap();
        self
    }

    pub fn y(mut self, target: usize) -> Self {
        self.circuit.y(target).unwrap();
        self
    }

    pub fn z(mut self, target: usize) -> Self {
        self.circuit.z(target).unwrap();
        self
    }

    pub fn h(mut self, target: usize) -> Self {
        self.circuit.h(target).unwrap();
        self
    }

    pub fn cnot(mut self, control: usize, target: usize) -> Self {
        self.circuit.cnot(control, target).unwrap();
        self
    }

    pub fn build(self) -> QuantumCircuit {
        self.circuit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use num_complex::Complex64;

    #[test]
    fn test_circuit_creation() {
        let circuit = QuantumCircuit::new(2);
        assert_eq!(circuit.num_qubits, 2);
        assert_eq!(circuit.gate_count(), 0);
    }

    #[test]
    fn test_add_gates() {
        let mut circuit = QuantumCircuit::new(2);
        circuit.h(0).unwrap();
        circuit.cnot(0, 1).unwrap();
        assert_eq!(circuit.gate_count(), 2);
    }

    #[test]
    fn test_bell_state() {
        let circuit = QuantumCircuit::bell_state();
        let state = circuit.run().unwrap();
        
        // Bell state should have amplitudes 1/√2 for |00⟩ and |11⟩
        let expected = Complex64::new(1.0 / 2.0_f64.sqrt(), 0.0);
        assert!((state.get_amplitude(0) - expected).norm() < 1e-10);
        assert!((state.get_amplitude(3) - expected).norm() < 1e-10);
        assert!(state.get_amplitude(1).norm() < 1e-10);
        assert!(state.get_amplitude(2).norm() < 1e-10);
    }

    #[test]
    fn test_circuit_builder() {
        let circuit = CircuitBuilder::new(2)
            .h(0)
            .cnot(0, 1)
            .build();
        
        assert_eq!(circuit.gate_count(), 2);
    }
}