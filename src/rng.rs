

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
    result
}