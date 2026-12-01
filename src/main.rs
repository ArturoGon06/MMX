use mmx::matrix::{read_nums, mx_org, mmx};
fn main() {
    let mx_a = vec![
        12, 45, 23, 67, 89,
        34, 56, 78, 90, 11,
        98, 76, 54, 32, 10,
        15, 25, 35, 45, 55,
        91, 82, 73, 64, 95,
    ];
    let mx_b = vec![
        21, 43, 65, 87, 19,
        32, 54, 76, 98, 20,
        13, 24, 35, 46, 57,
        68, 79, 81, 92, 14,
        95, 84, 73, 62, 51,
    ];
    let matrix_a = mx_org(mx_a);
    let matrix_b = mx_org(mx_b);
    let mx_c = mmx(&matrix_a, &matrix_b);

    match mx_c {
        Ok(mx_c) => read_nums(&mx_c),
        Err(err) => println!("{err}"),
    }
}