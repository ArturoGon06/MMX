
pub struct State {
    pub init: u64,
    pub inc: u64,
}

pub fn mx_rngu(state: &mut State) -> u32 {
    let oldstate = state.init;
    state.init = oldstate.wrapping_mul(6364136223846793005).wrapping_add(state.inc | 1);
    let xorgshifted  = (((oldstate >> 18) ^ oldstate) >> 27) as u32;
    let rot = (oldstate >> 59) as u32;
    xorgshifted.rotate_right(rot)
}

pub fn mx_rngf(state: &mut State) -> f64 {
    //
}