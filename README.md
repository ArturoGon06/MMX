# MMX — Multiplication MatriX

A personal numerical computing library written in Rust, built from scratch to learn the mathematics and systems programming behind neural networks. MMX is intended to serve as a foundation for future neural-network projects rather than as a general-purpose replacement for established numerical libraries.

## Modules

| Module | Purpose |
| --- | --- |
| `matrix` | Matrix construction, addition, subtraction, multiplication, transposition, inspection and mutation. |
| `tensor` | N-dimensional tensors, strides, coordinate access, reshape and elementwise arithmetic. |
| `rng` | Seeded PCG-style pseudorandom generation, uniform samples, approximate normal samples, Ziggurat sampling and descriptive statistics. |
| `plot` | Terminal histograms, streaming histogram counters and heatmap normalization. |
| `error` | Shared `MXError` error type. |

## Local usage

Add MMX to another Rust project's `Cargo.toml` using the path to your local checkout:

```toml
[dependencies]
mmx = { path = "../../libs/mmx" }
```

Adjust the path to match your directory structure. Publishing to crates.io is not required. The library source uses the Rust standard library; terminal histogram rendering additionally requires `tput` and a suitable terminal. Use a recent stable Rust toolchain (the matrix module uses `usize::isqrt`).

## Examples

### Matrices

```rust
use mmx::{error::MXError, matrix::*};

fn main() -> Result<(), MXError> {
    let a = mx_req(2, 2, vec![1., 2., 3., 4.])?;
    let b = mx_id(2, 2)?;
    let c = mx_mul(&a, &b)?;
    mx_print(&c, 2);
    Ok(())
}
```

Matrices store `f64` values in a flat vector. Transposition swaps dimensions and strides without moving the underlying data. `nums()` exposes the physical storage order, not necessarily the logical row-major order after transposition. Use `mx_set` for logical coordinate mutation.

### Tensors

```rust
use mmx::{error::MXError, tensor::*};

fn main() -> Result<(), MXError> {
    let mut t = ten_new(vec![2, 2], vec![1., 2., 3., 4.])?;
    ten_set(&mut t, &[1, 0], 9.)?;
    assert_eq!(ten_get(&t, &[1, 0])?, 9.);
    let flat = ten_shape(&t, &[4])?;
    assert_eq!(flat.data(), &[1., 2., 9., 4.]);
    Ok(())
}
```

Tensor arithmetic is elementwise and requires matching shapes. Reshaping copies the data. Coordinates are zero-based.

### Random sampling and statistics

```rust
use mmx::{error::MXError, rng::*};

fn main() -> Result<(), MXError> {
    let mut state = State { init: 0, inc: 1 };
    rng_seed(&mut state, 42, 54);
    let layers = rng_zigg_new();
    let data: Vec<f64> = (0..10_000)
        .map(|_| rng_zigg(&mut state, &layers))
        .collect();
    let stats = rng_stat(&data)?;
    println!("Mean: {}", stats.mean);
    Ok(())
}
```

`rng_f` returns uniform values in `[0, 1)`. `rng_fn` approximates a standard normal distribution using a sum of uniform samples. `rng_zigg` uses precomputed layers for rejection sampling. `rng_stat` returns population variance, standard deviation, mean, extrema and excess kurtosis, and also prints a summary. The generators are not intended for cryptographic use.

### Streaming histograms

```rust
use mmx::{error::MXError, plot::*};

fn main() -> Result<(), MXError> {
    let mut h = plt_shist(0., 10., 5)?;
    for x in [0., 2., 4., 6., 8., 10.] {
        plt_shist_add(&mut h, x)?;
    }
    assert_eq!(h.bins(), &[1, 1, 1, 1, 2]);
    plt_shist_reset(&mut h);
    Ok(())
}
```

`plt_hist` draws a histogram using Unicode blocks and terminal dimensions. `plt_hmap` returns a normalized matrix with values in `[0, 1]` for valid nonconstant finite input; it does not render an image.

## Testing

```sh
cargo test
cargo test --release
```

The regression suite in `tests/regression.rs` covers matrices, tensors, RNG, statistics through sampled data, and plotting. To run the terminal-dependent smoke test from a suitable terminal:

```sh
cargo test --test regression terminal_histogram_smoke -- --ignored --nocapture
```

If the local checkout includes `src/bin/stress.rs`, run `cargo run --release --bin stress` for larger workloads.

## Scope and limitations

MMX is a learning project under active development. APIs may change as real applications expose new requirements. Not every arithmetic path rejects non-finite values or overflow; matrix and tensor validation currently differ. There is no automatic differentiation, GPU acceleration or broadcasting in the current implementation. Terminal rendering and histogram calculation are currently combined in `plt_hist`.

## Algorithm acknowledgments

The uniform generator follows the PCG XSH-RR approach; normal sampling includes a sum-of-uniforms approximation and a layered rejection sampler inspired by the Ziggurat method. The project is also informed by Richard's C programming demonstrations. Exact tutorial links can be added when available.
