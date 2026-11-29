use mmx::matrix::{Matrix, read_nums};
fn main() {
    let matrix = Matrix {
        nums: vec![42, -7, 81, 12, 95, 3, 16, 28, 64, 11, 90, 2],
        rows: 3,
        cols: 4,
    };
    read_nums(&matrix)
}