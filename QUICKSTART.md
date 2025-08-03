# Quick Start Guide

## 🚀 Running the Demos

### Shor's Algorithm Demo
```bash
cargo run --bin shor_demo
```
Interactive demo for integer factorization. Try factorizing numbers like 15, 21, 35, 77, etc.

### Grover's Algorithm Demo
```bash
cargo run --bin grover_demo
```
Interactive demo for quantum search. Search for specific states in quantum databases.

### Comprehensive Demo
```bash
cargo run --bin comprehensive_demo
```
Complete interactive experience with both algorithms, tutorials, and educational content.

## 🧪 Testing

```bash
# Run all tests
cargo test

# Run specific test modules
cargo test grover
cargo test shor
```

## 📊 Benchmarking

```bash
cargo bench
```

## 🎯 Quick Examples

### Example 1: Factor a Number
```rust
use quantum_computing_demo::algorithms::shor::factorize_shor;

let result = factorize_shor(15);
println!("Factors: {:?}", result.factors); // [3, 5]
```

### Example 2: Quantum Search
```rust
use quantum_computing_demo::algorithms::grover::grover_search;

let result = grover_search(3, vec![5]).unwrap();
println!("Found: {:?}", result.found_states); // [5]
```

### Example 3: Create Bell State
```rust
use quantum_computing_demo::quantum::QuantumCircuit;

let circuit = QuantumCircuit::bell_state();
let state = circuit.run().unwrap();
println!("{}", state); // Shows entangled state
```

## 📚 What's Included

✅ **Complete Quantum Simulation Framework**
- Qubit and quantum state representation
- Full set of quantum gates (H, X, Y, Z, CNOT, Toffoli, etc.)
- Quantum circuit construction and execution

✅ **Shor's Algorithm Implementation**
- Classical preprocessing for easy cases
- Quantum period finding simulation
- Factor extraction from periods
- Comprehensive error handling

✅ **Grover's Algorithm Implementation**
- Configurable oracles for different search problems
- Optimal iteration calculation
- Amplitude amplification framework
- Performance analysis tools

✅ **Educational Content**
- Interactive demos with explanations
- Algorithm comparisons and analysis
- Cryptography impact discussions
- Performance benchmarking

✅ **Professional Code Quality**
- Comprehensive test suite
- Performance benchmarks
- Full documentation
- Error handling and validation

## 🎓 Educational Value

This implementation demonstrates:
- **Quantum Advantage**: Both algorithms show significant speedups
- **Algorithm Structure**: Clear separation of quantum and classical parts
- **Practical Applications**: Real-world relevance to cryptography and search
- **Implementation Details**: How quantum algorithms work in practice

## 💡 Key Features

- **From Scratch Implementation**: No external quantum libraries
- **Educational Focus**: Extensive comments and explanations
- **Interactive Demos**: Hands-on experience with quantum algorithms
- **Performance Analysis**: Benchmarking and complexity comparisons
- **Comprehensive Testing**: Validates correctness of implementations

## 🔬 Technical Highlights

- **Shor's Algorithm**: Exponential speedup for factorization (threatens RSA)
- **Grover's Algorithm**: Quadratic speedup for search (optimal for unstructured search)
- **Quantum Simulation**: Accurate simulation of quantum mechanical effects
- **Mathematical Rigor**: Proper implementation of quantum gates and measurements

This is a complete, educational implementation that demonstrates the theoretical foundations and practical implications of quantum computing.