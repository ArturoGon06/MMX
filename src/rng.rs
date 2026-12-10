use crate::error::MXError;
const MAX_INV: f64 = 1.0 / (u32::MAX as f64 + 1.0);
const X_LIM: f64 = 8.0;
const Y_LIM: f64 = 1.0;
const SEARCH_ROUNDS: u32 = 32;
const LAYER_BITS: usize = 8;
pub const LAYER_COUNT: usize = 1 << LAYER_BITS;
const LAY_MASK: usize = LAYER_COUNT - 1;

pub struct State {
    pub init: u64,
    pub inc: u64,
}

pub struct Stats {
    pub mean: f64,
    pub std: f64,
    pub var: f64,
    pub x_min: f64,
    pub x_max: f64,
    pub kurt: f64,
}

pub struct Layers {
    lay_xs: [f64; LAYER_COUNT + 1],
    lay_ys: [f64; LAYER_COUNT + 1],
}

impl Layers {
    pub fn lay_xs(&self) -> &[f64] {
        &self.lay_xs
    }

    pub fn lay_ys(&self) -> &[f64] {
        &self.lay_ys
    }
}

pub fn rng_seed(state: &mut State, seed: u64, seq: u64) {
    state.init = 0;
    state.inc = (seq << 1) | 1;
    rng_u(state);
    state.init = seed.wrapping_add(state.init);
    rng_u(state);
}

pub fn rng_u(state: &mut State) -> u32 {
    let oldstate = state.init;
    state.init = oldstate
        .wrapping_mul(6364136223846793005)
        .wrapping_add(state.inc | 1);
    let xorgshifted = (((oldstate >> 18) ^ oldstate) >> 27) as u32;
    let rot = (oldstate >> 59) as u32;
    xorgshifted.rotate_right(rot)
}

pub fn rng_f(state: &mut State) -> f64 {
    rng_u(state) as f64 * MAX_INV
}

pub fn rng_fn(state: &mut State, rounds: usize) -> Result<f64, MXError> {
    let mut result: f64 = 0.0;
    if rounds == 0 {
        return Err(MXError::InvalidRange);
    }
    for _i in 0..rounds {
        result += rng_f(state);
    }
    // centering the theoretical mean
    result -= rounds as f64 * 0.5;
    // scaling the theoretical standard deviation
    let std_dev = (rounds as f64 / 12.0).sqrt();

    Ok(result / std_dev)
}
fn prob_dens(x: f64) -> f64 {
    let x = (-0.5 * x * x).exp();
    x
}
fn prob_dense_inv(y: f64) -> f64 {
    let y = (-2.0 * y.ln()).sqrt();
    y
}

pub fn rng_zigg(state: &mut State, layer: &Layers) -> f64 {
    loop {
        let roll = rng_u(state);
        let lay_ix = (roll >> 1) as usize & LAY_MASK;
        let x = (roll >> 9) as f64 / 8388608.0 * layer.lay_xs[lay_ix];

        let lay_h = layer.lay_ys[lay_ix + 1] - layer.lay_ys[lay_ix];
        let y = layer.lay_ys[lay_ix] + rng_f(state) * lay_h;

        if y < prob_dens(x) {
            if roll & 1 == 0 {
                return x;
            } else {
                return -x;
            }
        }
    }
}

fn calc_layer(layer: &mut Layers) {
    layer.lay_ys[0] = 0.0;
    layer.lay_xs[0] = X_LIM;
    let mut area_min = 0.0;
    let mut area_max = X_LIM * Y_LIM / LAYER_COUNT as f64;
    for _i in 0..SEARCH_ROUNDS {
        let area = (area_min + area_max) * 0.5;
        // figure out if area is too big or too small
        let mut final_height = 0.0;
        for j in 0..LAYER_COUNT {
            let lay_width = layer.lay_xs[j];
            let lay_height = area / lay_width;
            layer.lay_ys[j + 1] = layer.lay_ys[j] + lay_height;
            final_height = layer.lay_ys[j + 1];
            if final_height > Y_LIM {
                break;
            }
            let x = prob_dense_inv(layer.lay_ys[j + 1]);
            layer.lay_xs[j + 1] = x.min(X_LIM);
        }
        // updates area bounds
        if final_height > Y_LIM {
            area_max = area;
        } else {
            area_min = area;
        }
    }
    // final pass with an area that's never too small
    for j in 0..LAYER_COUNT {
        let lay_height = area_max / layer.lay_xs[j];
        let y = layer.lay_ys[j] + lay_height;
        layer.lay_ys[j + 1] = y.min(Y_LIM);
        let x = prob_dense_inv(layer.lay_ys[j + 1]);
        layer.lay_xs[j + 1] = x.min(X_LIM);
    }
}

pub fn rng_zigg_new() -> Layers {
    let mut layer = Layers {
        lay_xs: [0.0; LAYER_COUNT + 1],
        lay_ys: [0.0; LAYER_COUNT + 1],
    };
    calc_layer(&mut layer);
    layer
}

pub fn rng_stat(data: &[f64]) -> Result<Stats, MXError> {
    if data.is_empty() {
        return Err(MXError::EmptyData);
    }
    for num in data {
        if !num.is_finite() {
            return Err(MXError::NonFiniteValue);
        }
    }
    // mean x_min/x_max calc
    let mut mean = 0.0;
    let mut x_min: f64 = data[0];
    let mut x_max: f64 = data[0];
    for i in 0..data.len() {
        mean += data[i];
        if data[i] < x_min {
            x_min = data[i];
        }
        if data[i] > x_max {
            x_max = data[i];
        }
    }
    mean /= data.len() as f64;
    // var, kurt, std calc
    let mut var: f64 = 0.0;
    let mut kurt = 0.0;
    for j in 0..data.len() {
        let dev: f64 = data[j] - mean;
        let dev_sq = dev * dev;
        var += dev_sq; // simply squared
        kurt += dev_sq * dev_sq; // to the power of 4
    }
    var /= data.len() as f64;
    if var == 0.0 {
        return Err(MXError::ZeroRange);
    }
    kurt /= data.len() as f64;
    let product = var * var;
    if !product.is_finite() {
        return Err(MXError::OverFlow);
    }
    if product == 0.0 {
        return Err(MXError::ZeroRange);
    }
    kurt = kurt / product - 3.0;
    let std = var.sqrt();
    if !var.is_finite() || !std.is_finite() || !kurt.is_finite() || !mean.is_finite() {
        return Err(MXError::OverFlow);
    }
    println!(
        "Range is: [{x_min:.1}, {x_max:.1}] | Mean: {mean:.3} | Std: {std:.3} | Var: {var:.3} | Kurt: {kurt:.3}"
    );
    let stats = Stats {
        mean,
        std,
        var,
        x_max,
        x_min,
        kurt,
    };
    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_rng_deterministic() {
        let mut state_a = State { init: 2, inc: 1 };
        rng_seed(&mut state_a, 42, 54);
        let mut state_b = State { init: 2, inc: 1 };
        rng_seed(&mut state_b, 42, 54);
        for _i in 0..100 {
            assert_eq!(rng_f(&mut state_a), rng_f(&mut state_b));
        }
    }

    #[test]
    fn test_rng_f_range() {
        let mut state = State { init: 2, inc: 1 };
        rng_seed(&mut state, 42, 54);
        for _i in 0..10_000 {
            let num = rng_f(&mut state);
            assert!(num >= 0.0 && num <= 1.0);
        }
    }

    #[test]
    fn test_rng_different_seeds() {
        let mut state_a = State { init: 2, inc: 1 };
        rng_seed(&mut state_a, 42, 54);
        let mut state_b = State { init: 2, inc: 1 };
        rng_seed(&mut state_b, 24, 54);
        for _i in 0..100 {
            assert_ne!(rng_f(&mut state_a), rng_f(&mut state_b));
        }
    }

    #[test]
    fn test_rng_fn_mean() {
        let mut state = State { init: 2, inc: 1 };
        rng_seed(&mut state, 42, 54);
        let mut sum = 0.0;
        for _i in 0..10_000 {
            sum += rng_fn(&mut state, 12).unwrap();
        }
        let mean = sum / 10_000.0;
        assert!(mean >= -0.05 && mean <= 0.05);
    }

    #[test]
    fn test_rng_fn_variance() {
        let mut state = State { init: 2, inc: 1 };
        rng_seed(&mut state, 42, 54);
        let mut sum = 0.0;
        for _i in 0..10_000 {
            sum += rng_fn(&mut state, 12).unwrap().powi(2);
        }
        let variance = sum / 10_000.0;
        println!("Variance: {}", variance);
        assert!(variance >= 0.95 && variance <= 1.05);
    }

    #[test]
    fn test_rng_stat_valid() {
        let stats = rng_stat(&[1.0, 2.0, 3.0]).unwrap();

        assert_eq!(stats.mean, 2.0);
        assert_eq!(stats.x_min, 1.0);
        assert_eq!(stats.x_max, 3.0);
        assert!((stats.var - 2.0 / 3.0).abs() < 1e-10);
        assert!((stats.std - (2.0_f64 / 3.0).sqrt()).abs() < 1e-10);
        assert!((stats.kurt + 1.5).abs() < 1e-10);
    }

    #[test]
    fn test_rng_stat_empty() {
        assert!(matches!(rng_stat(&[]), Err(MXError::EmptyData)));
    }

    #[test]
    fn test_rng_stat_non_finite() {
        for num in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(matches!(
                rng_stat(&[1.0, num, 3.0]),
                Err(MXError::NonFiniteValue)
            ));
        }
    }

    #[test]
    fn test_rng_stat_zero_variance() {
        assert!(matches!(
            rng_stat(&[5.0, 5.0, 5.0]),
            Err(MXError::ZeroRange)
        ));

        assert!(matches!(rng_stat(&[5.0]), Err(MXError::ZeroRange)));
    }

    #[test]
    fn test_rng_stat_overflow() {
        assert!(matches!(
            rng_stat(&[f64::MAX, f64::MAX]),
            Err(MXError::OverFlow)
        ));

        assert!(matches!(rng_stat(&[-1e100, 1e100]), Err(MXError::OverFlow)));
    }

    #[test]
    fn test_rng_stat_underflow() {
        assert!(matches!(
            rng_stat(&[-1e-100, 1e-100]),
            Err(MXError::ZeroRange)
        ));
    }
}
