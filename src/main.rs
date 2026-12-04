// use mmx::matrix::{mx_print, mx_org, mx_sub, mx_add, mx_mul, mx_req,};
use mmx::rng::{mx_rngu, mx_seed, mx_rngf, mx_rngfn, State};
use mmx::plot::{plt_hist};
fn main(){
    let mut data: Vec<f64> = vec![0.0f64; 1000000];
    let mut state = State { init: 2, inc: 1 };
    mx_seed(&mut state,42, 54);
    for i in 0..data.len() {
        data[i] = mx_rngf(&mut state);
    }
    match plt_hist(&data) {
        Ok(()) => println!(),
        Err(e) => println!("plt data corrupted: {}", e),
    }
}


/*
fn main() {
    let mut state = State { init: 2, inc: 1, };
    mx_seed(&mut state, 42, 54);
    for _i in 0..10 {
        let roll = mx_rngfn(&mut state);
        println!("Roll: {roll}");
    }
}
*/

/* fn main() {
    let mx_a: Vec<f64> = vec![
        124.1, 452.7, -32.5, 87.2,
        649.2, 952.4, 12.8, -45.6,
        23.4, -872.1, 472.9, 231.4,
        -56.7, 98.2, 345.6, 0.0,
        782.3, 14.5, -123.9, 567.8,
        9.1, 234.5, 67.8, -901.2,
    ];

    let result = mx_req(8, 3, mx_a);

    match result {
        Ok(result) => mx_print(&result),
        Err(err) => println!("{err}"),
    }
}
*/

/* fn main() {
    let mx_a: Vec<f64> = vec![
        124.1, 452.7, -32.5, 87.2,
    ];
    let mx_b: Vec<f64> = vec![
        124.1, 452.7, -32.5, 87.2,
    ];
    let mx_a = mx_org(mx_a);
    let mx_b = mx_org(mx_b);

    let mx_c = mx_mul(&mx_b, &mx_a);
    match mx_c {
        Ok(result) => mx_print(&result),
        Err(err) => println!("{err}"),
    }
}
 */