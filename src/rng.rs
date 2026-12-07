use crate::error::MXError;
const MAX_INV: f64 = 1.0 / (u32::MAX as f64 + 1.0);
const CUTOFF: f64 = 1.0;
const LAYER_COUNT: usize = 2;
const X_LIM: f64 = 8.0;
const Y_LIM: f64 = 1.0;
const SEARCH_ROUNDS: u32 = 32;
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

struct Idk {
    lay_xs: f64 = [0.0f64; LAYER_COUNT + 1];
    lay_ys: f64 = [0.0f64; LAYER_COUNT + 1];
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
    state.init = oldstate.wrapping_mul(6364136223846793005).wrapping_add(state.inc | 1);
    let xorgshifted  = (((oldstate >> 18) ^ oldstate) >> 27) as u32;
    let rot = (oldstate >> 59) as u32;
    xorgshifted.rotate_right(rot)
}

pub fn rng_f(state: &mut State) -> f64 {
    rng_u(state) as f64 * MAX_INV
}

pub fn rng_fn(state: &mut State, rounds: usize) -> f64 {
    let mut result: f64 = 0.0;
    for _i in 0..rounds {
        result += rng_f(state);
    }
    // centering the theoretical mean
    result -= rounds as f64 * 0.5;
    // scaling the theoretical standard deviation
    let std_dev = (rounds as f64 / 12.0).sqrt();

    result / std_dev
}
fn prob_dens(x: f64) -> f64 {
    let x = 1.0 - x;
    x
}

pub fn rng_fn_new(state: &mut State) -> f64 {

    lay_xs[0] = X_LIM;

    loop {
        let lay_ix = (rng_u(state)) as usize  % LAYER_COUNT;
        let x = rng_f(state) * lay_xs[lay_ix];

        let lay_h = lay_ys[lay_ix + 1] - lay_ys[lay_ix];
        let y = lay_ys[lay_ix] + rng_f(state) * lay_h;

        if y < prob_dens(x) {
            return x;
        }
    }
}
pub fn rng_stat(data: &[f64]) -> Result<Stats, MXError> {
    if data.is_empty() {
        return Err(MXError::EmptyData);
    }
    // mean x_min/x_max calc
    let mut mean  = 0.0;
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
    kurt /= data.len() as f64;
    var /= data.len() as f64;
    let std = var.sqrt();
    println!("Range is: [{x_min:.1}, {x_max:.1}] | Mean: {mean:.3} | Std: {std:.3} | Var: {var:.3} | Kurt: {kurt:.3}");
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
            sum += rng_fn(&mut state, 12);
        }
        let mean = sum / 10_000.0;
        assert!(mean >= -0.05 && mean <= 0.5);
    }

    #[test]
    fn test_rng_fn_variance() {
        let mut state = State { init: 2, inc: 1 };
        rng_seed(&mut state, 42, 54);
        let mut sum = 0.0;
        for _i in 0..10_000 {
            sum += rng_fn(&mut state, 12).powi(2);
        }
        let variance = sum / 10_000.0;
        println!("Variance: {}", variance);
        assert!(variance >= 0.95 && variance <= 1.05);
    }
}