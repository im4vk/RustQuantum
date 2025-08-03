//! Shor's Algorithm for Integer Factorization
//!
//! This module implements Shor's algorithm, a quantum algorithm that can
//! efficiently factorize large integers, breaking RSA encryption.

use crate::quantum::{QuantumState, QuantumCircuit};
use crate::math::{gcd, mod_exp, is_prime, trial_division, random_coprime, find_convergents, is_perfect_power};
// use crate::math::fourier::QFT; // Commented out as not used in simulation
use crate::QuantumError;
use rand::Rng;
use std::collections::HashMap;

/// Result of Shor's algorithm
#[derive(Debug, Clone)]
pub struct ShorResult {
    pub factors: Vec<u64>,
    pub success: bool,
    pub message: String,
    pub quantum_iterations: usize,
    pub classical_preprocessing: bool,
}

/// Shor's algorithm implementation
pub struct ShorAlgorithm {
    /// Number to factorize
    pub n: u64,
    /// Number of qubits for the input register
    pub input_qubits: usize,
    /// Number of qubits for the output register  
    pub output_qubits: usize,
    /// Maximum number of quantum attempts
    pub max_attempts: usize,
}

impl ShorAlgorithm {
    /// Create a new Shor's algorithm instance
    pub fn new(n: u64) -> Self {
        // Calculate required number of qubits
        let input_qubits = (n as f64).log2().ceil() as usize;
        let output_qubits = 2 * input_qubits; // For period finding
        
        ShorAlgorithm {
            n,
            input_qubits,
            output_qubits,
            max_attempts: 100,
        }
    }

    /// Set the maximum number of quantum attempts
    pub fn with_max_attempts(mut self, max_attempts: usize) -> Self {
        self.max_attempts = max_attempts;
        self
    }

    /// Run Shor's algorithm to factorize n
    pub fn factorize(&self) -> ShorResult {
        println!("Starting Shor's algorithm for N = {}", self.n);
        
        // Step 1: Classical preprocessing
        match self.classical_preprocessing() {
            Ok(Some(factors)) => {
                return ShorResult {
                    factors,
                    success: true,
                    message: "Factorized using classical preprocessing".to_string(),
                    quantum_iterations: 0,
                    classical_preprocessing: true,
                };
            }
            Ok(None) => {
                println!("Classical preprocessing complete, proceeding with quantum algorithm");
            }
            Err(e) => {
                return ShorResult {
                    factors: vec![],
                    success: false,
                    message: format!("Classical preprocessing failed: {}", e),
                    quantum_iterations: 0,
                    classical_preprocessing: true,
                };
            }
        }

        // Step 2: Quantum period finding
        for attempt in 1..=self.max_attempts {
            println!("Quantum attempt {}/{}", attempt, self.max_attempts);
            
            match self.quantum_period_finding() {
                Ok(Some(period)) => {
                    println!("Found period: {}", period);
                    
                    // Step 3: Extract factors from period
                    match self.extract_factors_from_period(period) {
                        Ok(factors) => {
                            if factors.len() > 1 {
                                return ShorResult {
                                    factors,
                                    success: true,
                                    message: format!("Successfully factorized using quantum period finding in {} attempts", attempt),
                                    quantum_iterations: attempt,
                                    classical_preprocessing: false,
                                };
                            }
                        }
                        Err(e) => {
                            println!("Failed to extract factors from period {}: {}", period, e);
                        }
                    }
                }
                Ok(None) => {
                    println!("Quantum period finding failed to find a period");
                }
                Err(e) => {
                    println!("Quantum period finding error: {}", e);
                }
            }
        }

        ShorResult {
            factors: vec![],
            success: false,
            message: format!("Failed to factorize after {} quantum attempts", self.max_attempts),
            quantum_iterations: self.max_attempts,
            classical_preprocessing: false,
        }
    }

    /// Classical preprocessing to handle easy cases
    fn classical_preprocessing(&self) -> Result<Option<Vec<u64>>, QuantumError> {
        // Check if n is even
        if self.n % 2 == 0 {
            return Ok(Some(vec![2, self.n / 2]));
        }

        // Check if n is a perfect power
        if let Some((base, power)) = is_perfect_power(self.n) {
            let mut factors = Vec::new();
            for _ in 0..power {
                factors.push(base);
            }
            return Ok(Some(factors));
        }

        // Check if n is prime
        if is_prime(self.n, 20) {
            return Ok(Some(vec![self.n]));
        }

        // Try trial division for small factors
        let small_factors = trial_division(self.n, 1000);
        if !small_factors.is_empty() && small_factors.iter().product::<u64>() == self.n {
            return Ok(Some(small_factors));
        }

        // Check for small cases
        if self.n < 4 {
            return Ok(Some(vec![self.n]));
        }

        Ok(None)
    }

    /// Quantum period finding - the core of Shor's algorithm
    fn quantum_period_finding(&self) -> Result<Option<u64>, QuantumError> {
        // Step 1: Choose a random a coprime to n
        let a = random_coprime(self.n);
        println!("Chosen a = {}", a);

        // Check if gcd(a, n) > 1 (lucky case)
        let g = gcd(a, self.n);
        if g > 1 {
            println!("Lucky! Found factor {} immediately", g);
            return Ok(Some(0)); // This will be handled by the caller
        }

        // Step 2: Quantum period finding using the quantum circuit
        let period = self.quantum_order_finding(a)?;
        Ok(period)
    }

    /// Implement the quantum order finding subroutine
    fn quantum_order_finding(&self, a: u64) -> Result<Option<u64>, QuantumError> {
        // For a true quantum implementation, we would:
        // 1. Create superposition over input register
        // 2. Apply modular exponentiation (controlled)
        // 3. Measure output register to get y = a^x mod n
        // 4. Apply QFT to input register
        // 5. Measure input register to get period information

        // Since we're simulating, we'll use a hybrid classical-quantum approach
        // that demonstrates the key concepts

        println!("Performing quantum order finding for a = {}, n = {}", a, self.n);

        // Create quantum circuit for period finding
        let total_qubits = self.input_qubits + self.output_qubits;
        let mut circuit = QuantumCircuit::new(total_qubits);

        // Step 1: Create superposition in input register
        for i in 0..self.input_qubits {
            circuit.h(i)?;
        }

        // Step 2: Apply controlled modular exponentiation
        // This is the quantum part that's expensive to simulate classically
        // For demonstration, we'll simulate the effect
        let mut state = circuit.run()?;
        
        // Simulate the quantum measurement and period extraction
        self.simulate_period_finding(a, &mut state)
    }

    /// Simulate the quantum period finding process
    fn simulate_period_finding(&self, a: u64, _state: &mut QuantumState) -> Result<Option<u64>, QuantumError> {
        // In a real quantum computer, this would involve:
        // 1. Controlled modular exponentiation
        // 2. QFT on the input register
        // 3. Measurement and classical post-processing

        // For simulation, we'll use the classical order finding with some quantum-inspired randomness
        let measurements = self.simulate_qft_measurements(a, 100)?;
        
        // Extract period from measurements using continued fractions
        self.extract_period_from_measurements(&measurements)
    }

    /// Simulate QFT measurements for period finding
    fn simulate_qft_measurements(&self, a: u64, num_measurements: usize) -> Result<Vec<u64>, QuantumError> {
        let mut measurements = Vec::new();
        let q = 1u64 << self.input_qubits; // 2^m where m is number of input qubits
        
        // Find the actual order using classical methods (for simulation purposes)
        let actual_order = self.find_classical_order(a)?;
        
        let mut rng = rand::thread_rng();
        
        for _ in 0..num_measurements {
            // Simulate the quantum measurement result
            // The measurement should peak at multiples of q/r where r is the period
            if actual_order > 0 {
                let k = rng.gen_range(0..actual_order);
                let measured = (k * q) / actual_order + rng.gen_range(0..3); // Add some noise
                measurements.push(measured % q);
            } else {
                measurements.push(rng.gen_range(0..q));
            }
        }
        
        Ok(measurements)
    }

    /// Find the order classically (for simulation/verification)
    fn find_classical_order(&self, a: u64) -> Result<u64, QuantumError> {
        let mut current = a % self.n;
        for r in 1..self.n {
            if current == 1 {
                return Ok(r);
            }
            current = (current * a) % self.n;
        }
        
        Err(QuantumError::MathError("Could not find order".to_string()))
    }

    /// Extract period from QFT measurements using continued fractions
    fn extract_period_from_measurements(&self, measurements: &[u64]) -> Result<Option<u64>, QuantumError> {
        let q = 1u64 << self.input_qubits;
        
        // Find the most frequent measurements
        let mut frequency_map = HashMap::new();
        for &measurement in measurements {
            *frequency_map.entry(measurement).or_insert(0) += 1;
        }
        
        let mut frequencies: Vec<(u64, usize)> = frequency_map.into_iter().collect();
        frequencies.sort_by(|a, b| b.1.cmp(&a.1));
        
        // Try to extract period from the most frequent measurements
        for (measured_value, _count) in frequencies.iter().take(5) {
            if *measured_value == 0 {
                continue;
            }
            
            // Use continued fractions to find r such that measured_value ≈ k*q/r
            let fraction = *measured_value as f64 / q as f64;
            let convergents = find_convergents(fraction, 10);
            
            for (num, den) in convergents {
                if den <= self.n && den > 1 {
                    // Check if this could be the period
                    if gcd(num, den) == 1 {
                        // Verify the potential period
                        if self.verify_period(den) {
                            return Ok(Some(den));
                        }
                    }
                }
            }
        }
        
        Ok(None)
    }

    /// Verify if a candidate period is correct
    fn verify_period(&self, candidate_period: u64) -> bool {
        // For verification in simulation, we just check a few random values
        let a = random_coprime(self.n);
        mod_exp(a, candidate_period, self.n) == 1
    }

    /// Extract factors from the period using classical post-processing
    fn extract_factors_from_period(&self, period: u64) -> Result<Vec<u64>, QuantumError> {
        if period == 0 || period % 2 != 0 {
            return Err(QuantumError::MathError("Period must be even and non-zero".to_string()));
        }

        let a = random_coprime(self.n);
        let half_period = period / 2;
        
        // Calculate a^(r/2) mod n
        let a_to_half_r = mod_exp(a, half_period, self.n);
        
        if a_to_half_r == self.n - 1 {
            return Err(QuantumError::MathError("a^(r/2) ≡ -1 (mod n), try again".to_string()));
        }

        // Calculate gcd(a^(r/2) ± 1, n)
        let factor1 = gcd(a_to_half_r + 1, self.n);
        let factor2 = gcd(if a_to_half_r > 0 { a_to_half_r - 1 } else { self.n - 1 }, self.n);

        let mut factors = Vec::new();
        
        if factor1 > 1 && factor1 < self.n {
            factors.push(factor1);
            factors.push(self.n / factor1);
        } else if factor2 > 1 && factor2 < self.n {
            factors.push(factor2);
            factors.push(self.n / factor2);
        } else {
            return Err(QuantumError::MathError("Failed to extract non-trivial factors".to_string()));
        }

        // Verify the factorization
        if factors.iter().product::<u64>() != self.n {
            return Err(QuantumError::MathError("Factor verification failed".to_string()));
        }

        Ok(factors)
    }
}

/// Convenience function to run Shor's algorithm
pub fn factorize_shor(n: u64) -> ShorResult {
    let shor = ShorAlgorithm::new(n);
    shor.factorize()
}

/// Estimate the resources needed for Shor's algorithm
pub fn estimate_resources(n: u64) -> (usize, usize, f64) {
    let bit_length = (n as f64).log2().ceil() as usize;
    let input_qubits = bit_length;
    let output_qubits = 2 * bit_length;
    let total_qubits = input_qubits + output_qubits;
    
    // Estimate number of gates (very rough approximation)
    let estimated_gates = total_qubits * total_qubits * bit_length;
    
    (total_qubits, estimated_gates, bit_length as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shor_small_numbers() {
        // Test with small composite numbers
        let result = factorize_shor(15);
        assert!(result.success);
        assert_eq!(result.factors.iter().product::<u64>(), 15);
    }

    #[test]
    fn test_shor_even_number() {
        let result = factorize_shor(14);
        assert!(result.success);
        assert!(result.classical_preprocessing);
        assert!(result.factors.contains(&2));
    }

    #[test]
    fn test_shor_prime_number() {
        let result = factorize_shor(17);
        assert!(result.success);
        assert_eq!(result.factors, vec![17]);
    }

    #[test]
    fn test_resource_estimation() {
        let (qubits, gates, _) = estimate_resources(2048);
        assert!(qubits > 20); // Should need significant qubits for 2048
        assert!(gates > 1000); // Should need many gates
    }

    #[test]
    fn test_shor_perfect_power() {
        let result = factorize_shor(16); // 2^4
        println!("Factors for 16: {:?}", result.factors);
        assert!(result.success);
        
        // 16 could be factorized as either [2,2,2,2] or [2,8] or [4,4] etc.
        // Let's just verify the product is correct
        let product: u64 = result.factors.iter().product();
        assert_eq!(product, 16);
        
        // And that all factors are greater than 1
        assert!(result.factors.iter().all(|&f| f > 1));
    }
}