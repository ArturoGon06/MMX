use mmx::matrix::{read_nums, mx_org, mx_sub, mx_add, mx_mul};
fn main() {
    let mx_a: Vec<f64> = vec![
        124.1, 452.7,
        649.2, 952.4,
    ];
    let mx_b: Vec<f64> = vec![
       234.3, 872.1,
       472.9, 231.4,
    ];
    let matrix_a = mx_org(mx_a);
    let matrix_b = mx_org(mx_b);
    let mx_c = mx_sub(&matrix_a, &matrix_b);

    match mx_c {
        Ok(mx_c) => read_nums(&mx_c),
        Err(err) => println!("{err}"),
    }
}