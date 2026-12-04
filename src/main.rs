use std::time::Instant;
use mmx::matrix::{mx_print, mx_org, mx_sub, mx_add, mx_mul, mx_req,};
 use mmx::rng::{mx_rngu, mx_seed, mx_rngf, mx_rngfn, State};
// use mmx::plot::{plt_hist};

/*fn main(){
    let mut data = vec![0.0f64; 1_000_000];
    let mut state = State { init: 2, inc: 1 };
    mx_seed(&mut state,42, 54);
    for i in 0...data.len() {
        data[i] = mx_rngf(&mut state).sqrt();
    }
    match plt_hist(&data) {
        Ok(()) => println!(),
        Err(e) => println!("plt data corrupted: {}", e),
    }
} */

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

 fn main() {
     let mut state = State { init: 2, inc: 1 };
     mx_seed(&mut state, 43, 54);
     let size: usize  = 1024 * 1024;

    let mut mx_a: Vec<f64> = Vec::with_capacity(size);
     for _ in 0..size {
         mx_a.push(mx_rngfn(&mut state));
     }
    let mut mx_b: Vec<f64> = Vec::with_capacity(size);
     for _ in 0..size {
         mx_b.push(mx_rngfn(&mut state));
     }

    let mx_a = mx_org(mx_a);
    let mx_b = mx_org(mx_b);
     let start = Instant::now();
    let mx_c = mx_mul(&mx_b, &mx_a).unwrap();
     std::hint::black_box(&mx_c);
    println!("Time elapsed {:?}", start.elapsed());
}