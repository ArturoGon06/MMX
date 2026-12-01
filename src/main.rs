use std::result;
use mmx::matrix::{read_nums, mx_org, mx_sub, mx_add, mx_mul, mx_req};
fn main() {
    let mx_a: Vec<f64> = vec![
        124.1, 452.7, -32.5, 87.2,
        649.2, 952.4, 12.8, -45.6,
        23.4, -872.1, 472.9, 231.4,
        -56.7, 98.2, 345.6, 0.0,
        782.3, 14.5, -123.9, 567.8,
        9.1, 234.5, 67.8, -901.2,
    ];

    let result = mx_req(5, 5, mx_a);

    match result {
        Ok(result) => read_nums(&result),
        Err(err) => println!("{err}"),
    }
}