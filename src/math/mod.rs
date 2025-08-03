//! Mathematical utilities for quantum algorithms
//!
//! This module provides mathematical functions needed for quantum algorithms,
//! including number theory, Fourier transforms, and other utilities.

pub mod number_theory;
pub mod fourier;

pub use number_theory::*;
pub use fourier::*;