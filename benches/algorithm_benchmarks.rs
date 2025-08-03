//! Performance benchmarks for quantum algorithms

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use quantum_computing_demo::algorithms::shor::{factorize_shor};
use quantum_computing_demo::algorithms::grover::{grover_search, create_predicate_oracle, GroverAlgorithm};
use quantum_computing_demo::quantum::{QuantumCircuit, QuantumState};

fn bench_shor_factorization(c: &mut Criterion) {
    let mut group = c.benchmark_group("shor_factorization");
    
    let test_numbers = vec![15, 21, 35, 77, 91, 143];
    
    for n in test_numbers {
        group.bench_with_input(BenchmarkId::new("shor", n), &n, |b, &n| {
            b.iter(|| factorize_shor(black_box(n)))
        });
    }
    
    group.finish();
}

fn bench_grover_search(c: &mut Criterion) {
    let mut group = c.benchmark_group("grover_search");
    
    // Test different qubit sizes and target counts
    let test_cases = vec![
        (3, 1), // 8 items, 1 target
        (4, 1), // 16 items, 1 target
        (4, 2), // 16 items, 2 targets
        (5, 1), // 32 items, 1 target
        (5, 4), // 32 items, 4 targets
    ];
    
    for (qubits, num_targets) in test_cases {
        let targets: Vec<usize> = (0..num_targets).collect();
        let id = format!("{}q_{}t", qubits, num_targets);
        
        group.bench_with_input(BenchmarkId::new("grover", id), &(qubits, targets), |b, (qubits, targets)| {
            b.iter(|| grover_search(black_box(*qubits), black_box(targets.clone())))
        });
    }
    
    group.finish();
}

fn bench_grover_predicate(c: &mut Criterion) {
    let mut group = c.benchmark_group("grover_predicate");
    
    for qubits in [3, 4, 5] {
        group.bench_with_input(BenchmarkId::new("even_numbers", qubits), &qubits, |b, &qubits| {
            b.iter(|| {
                let oracle = create_predicate_oracle(black_box(qubits), |x| x % 2 == 0);
                let grover = GroverAlgorithm::new(oracle);
                grover.search()
            })
        });
        
        group.bench_with_input(BenchmarkId::new("prime_numbers", qubits), &qubits, |b, &qubits| {
            b.iter(|| {
                let oracle = create_predicate_oracle(black_box(qubits), |x| is_prime_simple(x));
                let grover = GroverAlgorithm::new(oracle);
                grover.search()
            })
        });
    }
    
    group.finish();
}

fn bench_quantum_circuits(c: &mut Criterion) {
    let mut group = c.benchmark_group("quantum_circuits");
    
    for qubits in [2, 3, 4, 5] {
        group.bench_with_input(BenchmarkId::new("bell_state", qubits), &qubits, |b, _qubits| {
            b.iter(|| {
                let circuit = QuantumCircuit::bell_state();
                circuit.run()
            })
        });
        
        group.bench_with_input(BenchmarkId::new("ghz_state", qubits), &qubits, |b, qubits| {
            b.iter(|| {
                let circuit = QuantumCircuit::ghz_state(black_box(*qubits));
                circuit.run()
            })
        });
        
        group.bench_with_input(BenchmarkId::new("superposition", qubits), &qubits, |b, qubits| {
            b.iter(|| {
                QuantumState::uniform_superposition(black_box(*qubits))
            })
        });
    }
    
    group.finish();
}

fn bench_quantum_state_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("quantum_state_ops");
    
    for qubits in [2, 3, 4, 5, 6] {
        let _num_states = 1 << qubits;
        
        group.bench_with_input(BenchmarkId::new("state_creation", qubits), &qubits, |b, qubits| {
            b.iter(|| QuantumState::new(black_box(*qubits)))
        });
        
        group.bench_with_input(BenchmarkId::new("state_normalization", qubits), &qubits, |b, qubits| {
            b.iter(|| {
                let mut state = QuantumState::new(black_box(*qubits));
                state.normalize();
            })
        });
        
        group.bench_with_input(BenchmarkId::new("state_measurement", qubits), &qubits, |b, qubits| {
            b.iter(|| {
                let mut state = QuantumState::uniform_superposition(black_box(*qubits));
                state.measure()
            })
        });
    }
    
    group.finish();
}

fn bench_quantum_gates(c: &mut Criterion) {
    use quantum_computing_demo::quantum::gates::*;
    
    let mut group = c.benchmark_group("quantum_gates");
    
    for qubits in [3, 4, 5] {
        let _state = QuantumState::uniform_superposition(qubits);
        
        group.bench_with_input(BenchmarkId::new("hadamard", qubits), &qubits, |b, qubits| {
            b.iter(|| {
                let mut state = QuantumState::uniform_superposition(*qubits);
                let gate = Hadamard::new(0);
                gate.apply(&mut state)
            })
        });
        
        group.bench_with_input(BenchmarkId::new("cnot", qubits), &qubits, |b, qubits| {
            b.iter(|| {
                let mut state = QuantumState::uniform_superposition(*qubits);
                let gate = CNOT::new(0, 1);
                gate.apply(&mut state)
            })
        });
        
        if qubits >= 3 {
            group.bench_with_input(BenchmarkId::new("toffoli", qubits), &qubits, |b, qubits| {
                b.iter(|| {
                    let mut state = QuantumState::uniform_superposition(*qubits);
                    let gate = Toffoli::new(0, 1, 2);
                    gate.apply(&mut state)
                })
            });
        }
    }
    
    group.finish();
}

fn bench_mathematical_operations(c: &mut Criterion) {
    use quantum_computing_demo::math::*;
    
    let mut group = c.benchmark_group("math_operations");
    
    group.bench_function("gcd", |b| {
        b.iter(|| gcd(black_box(12345), black_box(67890)))
    });
    
    group.bench_function("mod_exp", |b| {
        b.iter(|| mod_exp(black_box(2), black_box(100), black_box(1000)))
    });
    
    group.bench_function("is_prime", |b| {
        b.iter(|| is_prime(black_box(982451653), black_box(10)))
    });
    
    group.bench_function("find_order", |b| {
        b.iter(|| find_order_classical(black_box(3), black_box(7)))
    });
    
    group.finish();
}

// Helper function for benchmarks
fn is_prime_simple(n: usize) -> bool {
    if n < 2 { return false; }
    if n == 2 { return true; }
    if n % 2 == 0 { return false; }
    
    for i in (3..=(n as f64).sqrt() as usize).step_by(2) {
        if n % i == 0 { return false; }
    }
    true
}

criterion_group!(
    benches,
    bench_shor_factorization,
    bench_grover_search,
    bench_grover_predicate,
    bench_quantum_circuits,
    bench_quantum_state_operations,
    bench_quantum_gates,
    bench_mathematical_operations
);
criterion_main!(benches);