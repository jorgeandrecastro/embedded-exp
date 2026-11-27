# embedded-exp

[![Crates.io](https://img.shields.io/crates/v/embedded-exp.svg)](https://crates.io/crates/embedded-exp)

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg)](https://opensource.org/licenses/MIT)
[![docs.rs](https://docs.rs/embedded-exp/badge.svg)](https://docs.rs/embedded-exp)
**Ultra-fast and deterministic Q15 fixed-point exponential for embedded systems.**

---

## Update Version 0.3.0
Added `#![forbid(unsafe_code)]` for improved reliability.
Version 0.2.0 used `opt-level = 3`, but that could cause problems on a Pico 2040.

## ⚠️ Disclaimer: Domain of definition

This crate is optimized for the **signed Q15** format (range `[-1.0, 1.0[`).
Due to the mathematical constraints of this format:
- **Negative inputs (x < 0)**: Maximum precision (< 10 ULP). Ideal for activation functions (sigmoid, softmax) and signal decay.
- **Positive inputs (x \geq 0)**: Since e^x immediately exceeds 1.0, the function **always saturates at `i16::MAX`** (0.9999...).

## 🚀 Why embedded-exp?

In the embedded (`no_std`) world, calculating the exponential is often either too expensive (floating-point/libm) or inaccurate. `embedded-exp` offers a **purely integer** approach optimized for processors without a floating-point unit (FPU), such as the RP2040 (Cortex-M0+), while also performing well on the RP2350 (Cortex-M33).

### Key features:
* **Critical performance**: Zero divisions. Uses reciprocal multiplication for substantial cycle savings.
* **Determinism**: Constant execution time, essential for real-time kernels (RTOS).
* **Minimal footprint**: No dependencies, no giant lookup table (LUT), just pure mathematics.
* **Precision**: Maximum error < 10 ULP across the entire useful range.

## 📊 Algorithm

The crate uses **range reduction** combined with a **fourth-degree Taylor polynomial approximation**:
1. `x = n·ln(2) + r`
2. `e^x = 2^n · e^r` (the factor 2^n is handled by a simple bit shift).
3. `e^r` is calculated using Taylor expansion over the interval [0, \ln(2)[.

## 🛠 Usage

Add this to your `Cargo.toml`:

```toml
[dependencies]
embedded-exp = "0.4"
```

Simple example:

```rust
use embedded_exp::exp_q15;

fn main() {
    // exp(-0.5) in Q15
    // -0.5 as a real value = -16384 in Q15 (i16)
    let result = exp_q15(-16384);
    
    // Result: ~19874 (approximately 0.6065 as a real value)
    println!("Q15 result: {}", result);
}
```
## 🛡️ License

Licensed under either of:

    MIT license (http://opensource.org/licenses/MIT)

    Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0)

at your option.

## 🦅 About

Developed by Jorge Andre Castro.