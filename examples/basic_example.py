#!/usr/bin/env python3
"""
Basic usage examples for the Quantum Computing Demo in Rust

This Python script demonstrates how to call the Rust quantum computing
library from Python using subprocess calls.
"""

import subprocess
import json
import sys

def run_rust_demo(demo_name, *args):
    """Run a Rust demo binary and return the output"""
    try:
        cmd = ["cargo", "run", "--bin", demo_name] + list(args)
        result = subprocess.run(cmd, capture_output=True, text=True, cwd="../")
        return result.stdout, result.stderr, result.returncode
    except Exception as e:
        return "", str(e), 1

def main():
    print("🐍 Python Interface to Rust Quantum Computing Demo")
    print("===================================================")
    
    # Example 1: Run Shor's algorithm demo
    print("\n📊 Running Shor's Algorithm Demo:")
    print("----------------------------------")
    stdout, stderr, code = run_rust_demo("shor_demo")
    if code == 0:
        print("✅ Shor demo completed successfully")
        # Print first few lines of output
        lines = stdout.split('\n')
        for line in lines[:10]:
            if line.strip():
                print(f"   {line}")
        if len(lines) > 10:
            print(f"   ... ({len(lines)-10} more lines)")
    else:
        print(f"❌ Error running Shor demo: {stderr}")
    
    # Example 2: Run Grover's algorithm demo
    print("\n🔍 Running Grover's Algorithm Demo:")
    print("-----------------------------------")
    stdout, stderr, code = run_rust_demo("grover_demo")
    if code == 0:
        print("✅ Grover demo completed successfully")
        lines = stdout.split('\n')
        for line in lines[:10]:
            if line.strip():
                print(f"   {line}")
        if len(lines) > 10:
            print(f"   ... ({len(lines)-10} more lines)")
    else:
        print(f"❌ Error running Grover demo: {stderr}")
    
    # Example 3: Test the library compilation
    print("\n🔧 Testing Library Compilation:")
    print("-------------------------------")
    stdout, stderr, code = run_rust_demo("comprehensive_demo")
    if code == 0:
        print("✅ Comprehensive demo is available")
        print("   Run 'cargo run --bin comprehensive_demo' for interactive experience")
    else:
        print(f"❌ Compilation issues: {stderr}")
    
    # Example 4: Run tests
    print("\n🧪 Running Tests:")
    print("-----------------")
    try:
        result = subprocess.run(["cargo", "test"], 
                              capture_output=True, text=True, cwd="../")
        if result.returncode == 0:
            print("✅ All tests passed!")
            # Count test results
            lines = result.stdout.split('\n')
            for line in lines:
                if "test result:" in line:
                    print(f"   {line}")
        else:
            print(f"❌ Some tests failed:")
            print(f"   {result.stderr}")
    except Exception as e:
        print(f"❌ Error running tests: {e}")
    
    print("\n🎯 Usage Instructions:")
    print("======================")
    print("To run the demos interactively:")
    print("  cd QuantumComputing")
    print("  cargo run --bin shor_demo")
    print("  cargo run --bin grover_demo") 
    print("  cargo run --bin comprehensive_demo")
    print()
    print("To run benchmarks:")
    print("  cargo bench")
    print()
    print("To run tests:")
    print("  cargo test")
    print()
    print("🔬 This demonstrates that quantum algorithms can be")
    print("   implemented from scratch and provide significant")
    print("   theoretical speedups for specific problem classes!")

if __name__ == "__main__":
    main()