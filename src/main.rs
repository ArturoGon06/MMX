use mmx::matrix::{read_nums, mx_org, mmx};
fn main() {
    let mx_a = vec![11, 1, 2, 6];
    let mx_b = vec![9, 1, 3, 4];
    let matrix_a = mx_org(mx_a);
    let matrix_b = mx_org(mx_b);
    let mx_c = mmx(&matrix_a, &matrix_b);

    match mx_c {
        Ok(mx_c) => read_nums(&mx_c),
        Err(err) => println!("No Workie"),
    }
}