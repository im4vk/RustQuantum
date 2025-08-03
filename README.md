# Quantum Computing Algorithms in Rust

A comprehensive implementation of famous quantum algorithms from scratch, including Shor's algorithm for integer factorization and Grover's algorithm for unstructured search.

## Features

- **Complete Quantum Simulation Framework**: Custom implementation of qubits, quantum gates, and circuits
- **Shor's Algorithm**: Full implementation for integer factorization using quantum period finding
- **Grover's Algorithm**: Quantum search algorithm for unstructured databases
- **Comprehensive Demos**: Interactive examples demonstrating both algorithms
- **Performance Benchmarks**: Detailed analysis of algorithm performance

## Algorithms Implemented

### Shor's Algorithm
Shor's algorithm is a quantum algorithm for efficiently factoring large integers, which has significant implications for cryptography. Our implementation includes:

- Quantum Fourier Transform (QFT)
- Period finding using quantum phase estimation
- Classical post-processing for factor extraction
- Support for arbitrary integer factorization

### Grover's Algorithm
Grover's algorithm provides a quadratic speedup for searching unsorted databases. Features:

- Grover diffusion operator
- Oracle implementation for various search problems
- Optimal iteration calculation
- Amplitude amplification framework

## Project Structure

```
QuantumComputing/
├── src/
│   ├── lib.rs                    # Main library exports
│   ├── quantum/                  # Quantum simulation framework
│   │   ├── mod.rs
│   │   ├── qubit.rs             # Qubit representation and operations
│   │   ├── gates.rs             # Quantum gate implementations
│   │   ├── circuit.rs           # Quantum circuit simulation
│   │   └── utils.rs             # Utility functions
│   ├── algorithms/               # Algorithm implementations
│   │   ├── mod.rs
│   │   ├── shor.rs              # Shor's algorithm
│   │   └── grover.rs            # Grover's algorithm
│   ├── math/                     # Mathematical utilities
│   │   ├── mod.rs
│   │   ├── number_theory.rs     # Number theory functions
│   │   └── fourier.rs           # Fourier transform implementations
│   └── bin/                      # Demo executables
│       ├── shor_demo.rs
│       ├── grover_demo.rs
│       └── comprehensive_demo.rs
├── tests/                        # Unit and integration tests
├── benches/                      # Performance benchmarks
├── examples/                     # Usage examples
└── docs/                         # Documentation
```

## Usage

### Running Demos

```bash
# Run Shor's algorithm demo
cargo run --bin shor_demo

# Run Grover's algorithm demo  
cargo run --bin grover_demo

# Run comprehensive demo with both algorithms
cargo run --bin comprehensive_demo
```

### Running Tests

```bash
cargo test
```

### Running Benchmarks

```bash
cargo bench
```

## Algorithm Details

### Shor's Algorithm Implementation

Our implementation follows the standard approach:

1. **Classical preprocessing**: Check for trivial factors
2. **Quantum period finding**: Use quantum phase estimation to find the period
3. **Classical post-processing**: Extract factors from the period

### Grover's Algorithm Implementation

The implementation includes:

1. **State initialization**: Prepare uniform superposition
2. **Oracle application**: Mark target states
3. **Diffusion operator**: Amplify marked amplitudes
4. **Iteration optimization**: Calculate optimal number of iterations

## Mathematical Background

Both algorithms rely on fundamental quantum mechanical principles:

- **Superposition**: Qubits can exist in multiple states simultaneously
- **Entanglement**: Quantum correlations between qubits
- **Interference**: Constructive and destructive amplitude interference
- **Measurement**: Probabilistic collapse to classical states

## Performance Characteristics

- **Shor's Algorithm**: Exponential speedup over classical factoring
- **Grover's Algorithm**: Quadratic speedup over classical search
- **Memory Usage**: Exponential in number of qubits (inherent to quantum simulation)
- **Parallelization**: Leverages Rust's rayon for parallel computation where applicable

## Dependencies

- `num-complex`: Complex number arithmetic for quantum amplitudes
- `num-traits`: Generic numeric traits
- `rand`: Random number generation for measurement simulation
- `rayon`: Data parallelism for performance optimization

## License

This project is intended for educational and research purposes.