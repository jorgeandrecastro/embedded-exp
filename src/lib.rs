// Copyright (C) 2026 Jorge Andre Castro
//! # embedded-exp
//!
//! Q15 fixed-point exponential for embedded systems.
//!
//! ## Features
//!
//! - `#![no_std]` with no dependency on the standard library
//! - Pure integer arithmetic (no floating-point operations or `libm`)
//! - Compatible with RP2040 (Cortex-M0+) and RP2350 (Cortex-M33)
//! - Algorithm: range reduction + fourth-degree Taylor polynomial approximation
//! - **Constant** (deterministic) execution time, ideal for real-time kernels
//! - Precision < 10 ULP across the entire `[-1.0, 0[` range
//!
//! ## Q15 format
//!
//! In Q15, an `i16` represents a real number in `[-1.0, 1.0[`:
//! ```text
//! real_value = i16_value / 32768.0
//! ```
//! Examples:
//! - `0`      → 0.0
//! - `16384`  → 0.5
//! - `32767`  → ≈ 1.0
//! - `-32768` → -1.0
//!
//! ## Algorithm
//!
//! The method uses **range reduction** combined with a
//! **fourth-degree Taylor polynomial approximation**:
//!
//! 1. Decomposition: `x = n·ln(2) + r`, where `n` is an integer and `r ∈ [0, ln(2)[`
//! 2. Property: `e^x = 2^n · e^r` → `2^n` is a simple bit shift
//! 3. Approximation: `e^r ≈ 1 + r + r²/2 + r³/6 + r⁴/24`
//!    The implementation uses reciprocal multiplication to avoid costly divisions.
//!
//! The remainder `r` is always in `[0, ln(2)[ ≈ [0, 0.693[`, ensuring
//! rapid polynomial convergence. All multiplications stay within `i32`
//! bounds without risking overflow.
//!
//! ## Example
//!
//! ```rust
//! use embedded_exp::exp_q15;
//!
//! // exp(0.0) = 1.0 → not representable in signed Q15 → saturates at i16::MAX
//! assert_eq!(exp_q15(0), i16::MAX);
//!
//! // exp(-0.5) ≈ 0.6065 → ≈ 19874 in Q15
//! let res = exp_q15(-16384);
//! assert!((res as i32 - 19874).abs() < 10);
//!
//! // exp(-1.0) must be positive
//! assert!(exp_q15(-32768) > 0);
//! ```

#![no_std]
#![forbid(unsafe_code)]

/// ln(2) in Q15: 0.693147… × 32768 = 22713
const LN2_Q15: i32 = 22713;

/// 1/ln(2) in Q15: (1/0.693147…) × 32768 = 47274
const INV_LN2_Q15: i32 = 47274;

// Magic multipliers to avoid divisions (1/X * 2^15)
const INV_6_Q15: i32 = 5461;  // round(32768 / 6)
const INV_24_Q15: i32 = 1365; // round(32768 / 24)

/// Calculates the exponential of a Q15 fixed-point number.
/// Execution time is constant and deterministic.
#[inline]
pub fn exp_q15(x: i16) -> i16 {
    // e^x ≥ 1.0 for all x ≥ 0 → saturate at i16::MAX
    if x >= 0 {
        return i16::MAX;
    }

    // Protect against very small values (e^-10 is negligible in Q15).
    // -10.0 in Q15 would be -327680, but x is an i16. The full range is covered.
    let x_i32 = x as i32;

    // Step 1: Range reduction
    // n = floor(x / ln2)
    let n: i32 = (x_i32 * INV_LN2_Q15) >> 30;
    
    // r = x − n·ln(2)
    let r: i32 = x_i32 - n * LN2_Q15;

    // Step 2: Polynomial approximation of e^r over [0, ln(2)[
    // Fourth-degree Taylor: e^r ≈ 1 + r + r²/2 + r³/6 + r⁴/24
    let r2: i32 = (r * r) >> 15;
    let r3: i32 = (r2 * r) >> 15;
    let r4: i32 = (r3 * r) >> 15;

    let er: i32 = 32768                      // 1.0 en Q15
                + r                          // r
                + (r2 >> 1)                  // r²/2
                + ((r3 * INV_6_Q15) >> 15)   // r³/6
                + ((r4 * INV_24_Q15) >> 15); // r⁴/24

    // Step 3: Reconstruct e^x = 2^n · e^r
    // Since x < 0, n is always negative or zero.
    // n is the exponent of 2, so shift right by |n|.
    let result: i32 = er >> (-n);

    // Saturation and final cast
    if result >= 32767 {
        32767
    } else if result <= 0 {
        0
    } else {
        result as i16
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exp_zero_saturates() {
        // exp(0.0) = 1.0 → not representable in signed Q15 → saturation
        assert_eq!(exp_q15(0), i16::MAX);
    }

    #[test]
    fn test_exp_saturation_positive() {
        // Tout x ≥ 0 → e^x ≥ 1.0 → saturation
        assert_eq!(exp_q15(1), i16::MAX);
        assert_eq!(exp_q15(i16::MAX), i16::MAX);
    }

    #[test]
    fn test_exp_negative_eighth() {
        // exp(-0.125) ≈ 0.8825 → 0.8825 × 32768 ≈ 28917
        // x = -0.125 in Q15 → -4096
        let res = exp_q15(-4096);
        assert!((res as i32 - 28917).abs() < 10, "exp(-0.125): expected ≈28917, got {}", res);
    }

    #[test]
    fn test_exp_negative_quarter() {
        // exp(-0.25) ≈ 0.7788 → 0.7788 × 32768 ≈ 25519
        // x = -0.25 in Q15 → -8192
        let res = exp_q15(-8192);
        assert!((res as i32 - 25519).abs() < 10, "exp(-0.25): expected ≈25519, got {}", res);
    }

    #[test]
    fn test_exp_negative_half() {
        // exp(-0.5) ≈ 0.6065 → 0.6065 × 32768 ≈ 19874
        // x = -0.5 in Q15 → -16384
        let res = exp_q15(-16384);
        assert!((res as i32 - 19874).abs() < 10, "exp(-0.5): expected ≈19874, got {}", res);
    }

    #[test]
    fn test_exp_negative_one() {
        // exp(-1.0) ≈ 0.3679 → 0.3679 × 32768 ≈ 12054
        // x = -1.0 in Q15 → -32768
        let res = exp_q15(-32768);
        assert!((res as i32 - 12054).abs() < 10, "exp(-1.0): expected ≈12054, got {}", res);
    }

    #[test]
    fn test_exp_strictly_positive() {
        // exp(x) > 0 for all real x
        assert!(exp_q15(-32768) > 0);
        assert!(exp_q15(-16384) > 0);
        assert!(exp_q15(-1) > 0);
    }

    #[test]
    fn test_exp_monotone() {
        // e^x is strictly increasing
        let a = exp_q15(-32768); // exp(-1.000)
        let b = exp_q15(-28672); // exp(-0.875)
        let c = exp_q15(-24576); // exp(-0.750)
        let d = exp_q15(-16384); // exp(-0.500)
        let e = exp_q15(-8192);  // exp(-0.250)
        assert!(a < b, "exp(-1.0)={} must be < exp(-0.875)={}", a, b);
        assert!(b < c, "exp(-0.875)={} must be < exp(-0.75)={}", b, c);
        assert!(c < d, "exp(-0.75)={} must be < exp(-0.5)={}", c, d);
        assert!(d < e, "exp(-0.5)={} must be < exp(-0.25)={}", d, e);
    }
}