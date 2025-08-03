//! Number theory functions for Shor's algorithm
//!
//! This module implements classical number theory functions needed
//! for Shor's algorithm and related cryptographic applications.

use crate::QuantumError;
use rand::Rng;

/// Calculate the greatest common divisor using Euclidean algorithm
pub fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let temp = b;
        b = a % b;
        a = temp;
    }
    a
}

/// Calculate the least common multiple
pub fn lcm(a: u64, b: u64) -> u64 {
    if a == 0 || b == 0 {
        0
    } else {
        (a / gcd(a, b)) * b
    }
}

/// Extended Euclidean algorithm: returns (gcd, x, y) such that ax + by = gcd(a, b)
pub fn extended_gcd(a: i64, b: i64) -> (i64, i64, i64) {
    if a == 0 {
        return (b, 0, 1);
    }
    
    let (gcd, x1, y1) = extended_gcd(b % a, a);
    let x = y1 - (b / a) * x1;
    let y = x1;
    
    (gcd, x, y)
}

/// Calculate modular multiplicative inverse: a^(-1) mod m
pub fn mod_inverse(a: u64, m: u64) -> Result<u64, QuantumError> {
    let (g, x, _) = extended_gcd(a as i64, m as i64);
    
    if g != 1 {
        return Err(QuantumError::MathError(
            format!("Modular inverse of {} mod {} does not exist", a, m)
        ));
    }
    
    Ok(((x % m as i64 + m as i64) % m as i64) as u64)
}

/// Fast modular exponentiation: (base^exp) mod modulus
pub fn mod_exp(mut base: u64, mut exp: u64, modulus: u64) -> u64 {
    if modulus == 1 { return 0; }
    
    let mut result = 1;
    base %= modulus;
    
    while exp > 0 {
        if exp & 1 == 1 {
            result = (result * base) % modulus;
        }
        exp >>= 1;
        base = (base * base) % modulus;
    }
    
    result
}

/// Check if a number is prime using Miller-Rabin test
pub fn is_prime(n: u64, iterations: usize) -> bool {
    if n < 2 { return false; }
    if n == 2 || n == 3 { return true; }
    if n % 2 == 0 { return false; }
    
    // Write n-1 as d * 2^r
    let mut d = n - 1;
    let mut r = 0;
    while d % 2 == 0 {
        d /= 2;
        r += 1;
    }
    
    let mut rng = rand::thread_rng();
    
    'outer: for _ in 0..iterations {
        let a = rng.gen_range(2..n-1);
        let mut x = mod_exp(a, d, n);
        
        if x == 1 || x == n - 1 {
            continue;
        }
        
        for _ in 0..r-1 {
            x = mod_exp(x, 2, n);
            if x == n - 1 {
                continue 'outer;
            }
        }
        
        return false;
    }
    
    true
}

/// Find the order of an element a modulo n (smallest r such that a^r ≡ 1 mod n)
pub fn find_order_classical(a: u64, n: u64) -> Option<u64> {
    if gcd(a, n) != 1 {
        return None;
    }
    
    let mut current = a % n;
    for r in 1..n {
        if current == 1 {
            return Some(r);
        }
        current = (current * a) % n;
    }
    
    None
}

/// Trial division to find small factors
pub fn trial_division(n: u64, limit: u64) -> Vec<u64> {
    let mut factors = Vec::new();
    let mut num = n;
    
    // Check for factor 2
    while num % 2 == 0 {
        factors.push(2);
        num /= 2;
    }
    
    // Check odd factors up to limit
    let mut factor = 3;
    while factor * factor <= num && factor <= limit {
        while num % factor == 0 {
            factors.push(factor);
            num /= factor;
        }
        factor += 2;
    }
    
    if num > 1 && num != n {
        factors.push(num);
    }
    
    factors
}

/// Classical factorization using various methods
pub fn classical_factorize(n: u64) -> Vec<u64> {
    if n <= 1 { return vec![]; }
    if is_prime(n, 20) { return vec![n]; }
    
    // Try trial division first
    let factors = trial_division(n, 10000);
    if !factors.is_empty() && factors.iter().product::<u64>() == n {
        return factors;
    }
    
    // For larger numbers, return empty vec (would need more sophisticated methods)
    vec![]
}

/// Pollard's rho algorithm for factorization
pub fn pollards_rho(n: u64) -> Option<u64> {
    if n % 2 == 0 { return Some(2); }
    
    let mut x = 2;
    let mut y = 2;
    let mut d = 1;
    
    while d == 1 {
        x = (x * x + 1) % n;
        y = (y * y + 1) % n;
        y = (y * y + 1) % n;
        
        d = gcd(if x > y { x - y } else { y - x }, n);
    }
    
    if d != n { Some(d) } else { None }
}

/// Generate a random number coprime to n
pub fn random_coprime(n: u64) -> u64 {
    let mut rng = rand::thread_rng();
    loop {
        let a = rng.gen_range(2..n);
        if gcd(a, n) == 1 {
            return a;
        }
    }
}

/// Check if a number is a perfect power: n = a^b for some integers a, b > 1
pub fn is_perfect_power(n: u64) -> Option<(u64, u64)> {
    for b in 2..=((n as f64).log2() as u64 + 1) {
        let a = (n as f64).powf(1.0 / b as f64).round() as u64;
        if mod_exp(a, b, u64::MAX) == n {
            return Some((a, b));
        }
        // Also check a+1 and a-1 due to floating point precision
        if a > 1 && mod_exp(a - 1, b, u64::MAX) == n {
            return Some((a - 1, b));
        }
        if mod_exp(a + 1, b, u64::MAX) == n {
            return Some((a + 1, b));
        }
    }
    None
}

/// Convert a continued fraction to a rational number
pub fn continued_fraction_to_rational(cf: &[u64]) -> (u64, u64) {
    if cf.is_empty() {
        return (0, 1);
    }
    
    if cf.len() == 1 {
        return (cf[0], 1);
    }
    
    let mut num_prev = 1;
    let mut den_prev = 0;
    let mut num_curr = cf[0];
    let mut den_curr = 1;
    
    for &a in &cf[1..] {
        let num_next = a * num_curr + num_prev;
        let den_next = a * den_curr + den_prev;
        
        num_prev = num_curr;
        den_prev = den_curr;
        num_curr = num_next;
        den_curr = den_next;
    }
    
    (num_curr, den_curr)
}

/// Find convergents of a continued fraction expansion
pub fn find_convergents(x: f64, max_terms: usize) -> Vec<(u64, u64)> {
    let mut convergents = Vec::new();
    let mut cf = Vec::new();
    let mut remaining = x;
    
    for _ in 0..max_terms {
        let a = remaining.floor() as u64;
        cf.push(a);
        convergents.push(continued_fraction_to_rational(&cf));
        
        remaining -= a as f64;
        if remaining.abs() < 1e-10 {
            break;
        }
        remaining = 1.0 / remaining;
    }
    
    convergents
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gcd() {
        assert_eq!(gcd(48, 18), 6);
        assert_eq!(gcd(17, 13), 1);
        assert_eq!(gcd(0, 5), 5);
    }

    #[test]
    fn test_mod_exp() {
        assert_eq!(mod_exp(2, 10, 1000), 24);
        assert_eq!(mod_exp(3, 4, 7), 4);
    }

    #[test]
    fn test_is_prime() {
        assert!(is_prime(17, 10));
        assert!(is_prime(97, 10));
        assert!(!is_prime(15, 10));
        assert!(!is_prime(1, 10));
    }

    #[test]
    fn test_find_order() {
        assert_eq!(find_order_classical(2, 7), Some(3)); // 2^3 ≡ 1 mod 7
        assert_eq!(find_order_classical(3, 7), Some(6)); // 3^6 ≡ 1 mod 7
    }

    #[test]
    fn test_continued_fraction() {
        let cf = vec![3, 7, 15, 1];
        let (num, den) = continued_fraction_to_rational(&cf);
        let value = num as f64 / den as f64;
        // Should approximate π
        assert!((value - std::f64::consts::PI).abs() < 0.001);
    }
}