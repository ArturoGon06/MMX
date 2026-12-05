const MAX_INV: f64 = 1.0 / (u32::MAX as f64 + 1.0);

pub struct State {
    pub init: u64,
    pub inc: u64,
}

pub fn mx_seed(state: &mut State, seed: u64, seq: u64) {
    state.init = 0;
    state.inc = (seq << 1) | 1;
    mx_rngu(state);
    state.init = seed.wrapping_add(state.init);
    mx_rngu(state);
}


pub fn mx_rngu(state: &mut State) -> u32 {
    let oldstate = state.init;
    state.init = oldstate.wrapping_mul(6364136223846793005).wrapping_add(state.inc | 1);
    let xorgshifted  = (((oldstate >> 18) ^ oldstate) >> 27) as u32;
    let rot = (oldstate >> 59) as u32;
    xorgshifted.rotate_right(rot)
}

pub fn mx_rngf(state: &mut State) -> f64 {
    mx_rngu(state) as f64 * MAX_INV
}

pub fn mx_rngfn (state: &mut State) -> f64 {
    let rounds = 5;
    let mut result: f64 = 0.0;
    for _i in 0..rounds {
        result += mx_rngf(state);
    }
    // centering the theoretical mean
    result -= rounds as f64 * 0.5;
    // scaling the theoretical standard deviation
    let std_dev = (rounds as f64 / 12.0).sqrt();

    result / std_dev
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_mx_rng_deterministic() {
        let mut state_a = State { init: 2, inc: 1 };
        mx_seed(&mut state_a, 42, 54);
        let mut state_b = State { init: 2, inc: 1 };
        mx_seed( & mut state_b,42, 54);
        for _i in 0..100 {
            assert_eq!(mx_rngf(&mut state_a), mx_rngf(&mut state_b));
        }
    }

    #[test]
    fn test_mx_rngf_range() {
        let mut state = State { init: 2, inc: 1 };
        mx_seed(&mut state, 42, 54);
        for _i in 0..10_000 {
            let num = mx_rngf(&mut state);
                assert!(num >= 0.0 && num <= 1.0);
        }
    }

    #[test]
    fn test_mx_rng_different_seeds() {
        let mut state_a = State { init: 2, inc: 1 };
        mx_seed(&mut state_a, 42, 54);
        let mut state_b = State { init: 2, inc: 1 };
        mx_seed( & mut state_b,24, 54);
        for _i in 0..100 {
            assert_ne!(mx_rngf(&mut state_a), mx_rngf(&mut state_b));
        }
    }

    #[test]
    fn test_mx_rngfn_mean() {
        let mut state = State { init: 2, inc: 1 };
        mx_seed(&mut state, 42, 54);
        let mut sum = 0.0;
        for _i in 0..10_000 {
            sum += mx_rngfn(&mut state);
        }
        let mean = sum / 10_000.0;
        assert!(mean >= -0.05 && mean <= 0.5);
    }

    #[test]
    fn test_mx_rngfn_variance() {
        let mut state = State { init: 2, inc: 1 };
        mx_seed(&mut state, 42, 54);
        let mut sum = 0.0;
        for _i in 0..10_000 {
            sum += mx_rngfn(&mut state).powi(2);
        }
        let variance = sum / 10_000.0;
        println!("Variance: {}", variance);
        assert!(variance >= 0.95 && variance <= 1.05);

    }
}