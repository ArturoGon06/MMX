fn main() {
struct Matrix {
    rows: usize,
    cols: usize,
    nums: Vec<i32>,
    }
    let matrix = Matrix {
        nums: vec![42, -7, 81, 12, 95, 3, 16, 28, 64, 11, 90, 2],
        rows: 3,
        cols: 4,
    };
    for i in 0..matrix.rows{
        for j in 0..matrix.cols{
            print!("{} ", matrix.nums[i * matrix.cols + j]);
        }
        println!(" ");
    }
}