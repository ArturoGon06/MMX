pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub nums: Vec<i32>,
}

pub fn read_nums(matrix: &Matrix) {
    for i in 0..matrix.rows{
        for j in 0..matrix.cols{
            print!("{:>3} ", matrix.nums[i * matrix.cols + j]);
        }
        println!(" ");
    }
}
/// Creates a matrix from a vector of integers,
/// automatically choosing dimensions closest to a square.
pub fn mx_org (nums: Vec<i32>) -> Matrix {
    let vec_len = nums.len();
    let mut rows = 1;
    let mut cols = vec_len;
    for i in 1..=vec_len{
        if vec_len % i > 0 {
            continue;
        }
        let potential_cols = vec_len / i;
        if i > potential_cols {
            break;
        }
        rows = i;
        cols = potential_cols;
    };
    let matrix = Matrix {
        nums,
        rows,
        cols,
    };
    return matrix;
}