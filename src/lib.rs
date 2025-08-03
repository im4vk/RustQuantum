//! # Quantum Computing Algorithms Library
//!
//! A comprehensive implementation of quantum algorithms including Shor's and Grover's algorithms.
//! This library provides a complete quantum simulation framework built from scratch.

pub mod quantum;
pub mod algorithms;
pub mod math;

// Re-export main components for easier access
pub use quantum::{QuantumCircuit, QuantumState, Gate};
pub use algorithms::{shor, grover};

/// Common result type for quantum operations
pub type QuantumResult<T> = Result<T, QuantumError>;

/// Errors that can occur during quantum operations
#[derive(Debug, Clone)]
pub enum QuantumError {
    InvalidQubitIndex(usize),
    InvalidGateOperation(String),
    MeasurementError(String),
    CircuitError(String),
    MathError(String),
}

impl std::fmt::Display for QuantumError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            QuantumError::InvalidQubitIndex(idx) => write!(f, "Invalid qubit index: {}", idx),
            QuantumError::InvalidGateOperation(msg) => write!(f, "Invalid gate operation: {}", msg),
            QuantumError::MeasurementError(msg) => write!(f, "Measurement error: {}", msg),
            QuantumError::CircuitError(msg) => write!(f, "Circuit error: {}", msg),
            QuantumError::MathError(msg) => write!(f, "Math error: {}", msg),
        }
    }
}

impl std::error::Error for QuantumError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_library_exports() {
        // Test that main exports are available
        let _circuit = QuantumCircuit::new(2);
        // Additional tests will be in specific modules
    }
}