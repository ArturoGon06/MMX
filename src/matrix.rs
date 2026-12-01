pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub nums: Vec<i32>,
}

pub fn read_nums(matrix: &Matrix) {
    let mut length = 0;
    for i in &matrix.nums {
        let len = i.to_string().len();
        if len > length {
            length = len;
        }
    }
    for i in 0..matrix.rows{
        for j in 0..matrix.cols{
            print!("{:>length$} ", matrix.nums[i * matrix.cols + j]);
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
    for i in 1..=vec_len.isqrt(){
        if vec_len % i > 0 {
            continue;
        }
        let potential_cols = vec_len / i;
        rows = i;
        cols = potential_cols;
    };
    let matrix = Matrix {
        nums,
        rows,
        cols,
    };
    matrix
}

/// 1. Check if matrices are compatible X
/// 2. Return an error if incompatible X
/// 3. Determine the result dimensions X
/// 4. Create a vector for the results X
/// 5. Perform multiplication X
/// 6. Construct the new matrix X
/// 7. Return the new matrix X
pub fn mmx(mx_a: &Matrix, mx_b: &Matrix) -> Result<Matrix, String>{
    if mx_a.cols != mx_b.rows {
        return Err(String::from("Matrix dimensions do not match"));
    }
    let mut nums_c: Vec<i32> = vec![];
    let rows_c = mx_a.rows;
    let cols_c = mx_b.cols;
    for i in 0..rows_c {
        for j in 0..cols_c {
            let mut sum = 0;
            for k in 0..mx_a.cols {
                sum += mx_a.nums[i * mx_a.cols + k] * mx_b.nums[k * mx_b.cols + j];
            }
            nums_c.push(sum);
        }
    }
    let mx_c = Matrix {
        nums: nums_c,
        rows: rows_c,
        cols: cols_c,
    };
    return Ok(mx_c);
}