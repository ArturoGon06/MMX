use crate::error::MXError;
use crate::rng::{State, rng_fn};

#[derive(Clone)]
pub struct Matrix {
    rows: usize,
    cols: usize,
    nums: Vec<f64>,
    row_stride: usize,
    col_stride: usize,
}

impl Matrix {
    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cols(&self) -> usize {
        self.cols
    }
    pub fn nums(&self) -> &[f64] {
        &self.nums
    }
    pub fn row_stride(&self) -> usize {
        self.row_stride
    }

    pub fn col_stride(&self) -> usize {
        self.col_stride
    }
}

pub(crate) fn mx_set_raw(matrix: &mut Matrix, ix: usize, value: f64) -> Result<(), MXError> {
    if ix >= matrix.nums.len() {
        return Err(MXError::InvalidRange);
    }
    if !value.is_finite() {
        return Err(MXError::NonFiniteValue);
    }
    matrix.nums[ix] = value;
    Ok(())
}
fn mx_ix(row_ix: usize, col_ix: usize, matrix: &Matrix) -> usize {
    let mx_ix: usize = row_ix * matrix.row_stride + col_ix * matrix.col_stride;
    mx_ix
}

fn mx_get(row_ix: usize, col_ix: usize, matrix: &Matrix) -> f64 {
    let mx_ix = mx_ix(row_ix, col_ix, matrix);
    matrix.nums[mx_ix]
}

pub fn mx_print(matrix: &Matrix, precision: usize) {
    let mut length = 0;
    for i in &matrix.nums {
        let len = format!("{:.precision$}", i).len();
        if len > length {
            length = len;
        }
    }
    for i in 0..matrix.rows {
        for j in 0..matrix.cols {
            let ix = mx_ix(i, j, matrix);
            print!("{:>length$.precision$} ", matrix.nums[ix]);
        }
        println!(" ");
    }
}
/// Creates a matrix from a vector of float ints,
/// automatically choosing dimensions closest to a square.
pub fn mx_org(nums: Vec<f64>) -> Matrix {
    let vec_len = nums.len();
    let mut rows = 0;
    let mut cols = vec_len;
    for i in 1..=vec_len.isqrt() {
        if vec_len % i > 0 {
            continue;
        }
        let potential_cols = vec_len / i;
        rows = i;
        cols = potential_cols;
    }
    let matrix = Matrix {
        nums,
        rows,
        cols,
        row_stride: cols,
        col_stride: 1,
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
pub fn mx_mul(mx_a: &Matrix, mx_b: &Matrix) -> Result<Matrix, MXError> {
    if mx_a.cols != mx_b.rows {
        return Err(MXError::InvalidDimension);
    }
    let nums = mx_a.rows.checked_mul(mx_b.cols).ok_or(MXError::OverFlow)?;
    let mut nums_c: Vec<f64> = vec![0.0; nums];
    let rows_c = mx_a.rows;
    let cols_c = mx_b.cols;
    // i is rows of mx_a and result of mx_c
    for i in 0..rows_c {
        // k is columns of mx_a and the rows of mx_b.
        for k in 0..mx_a.cols {
            // j is columns mx_b and result of mx_c
            for j in 0..cols_c {
                nums_c[i * cols_c + j] += mx_get(i, k, mx_a) * mx_get(k, j, mx_b)
            }
        }
    }
    let mx_c = Matrix {
        nums: nums_c,
        rows: mx_a.rows,
        cols: mx_b.cols,
        row_stride: cols_c,
        col_stride: 1,
    };
    Ok(mx_c)
}

pub fn mx_add(mx_a: &Matrix, mx_b: &Matrix) -> Result<Matrix, MXError> {
    if mx_a.rows != mx_b.rows || mx_a.cols != mx_b.cols {
        return Err(MXError::InvalidDimension);
    }
    let mut nums_c: Vec<f64> = Vec::with_capacity(mx_a.nums.len());
    for i in 0..mx_a.rows {
        for j in 0..mx_b.cols {
            let sum: f64 = mx_get(i, j, mx_a) + mx_get(i, j, mx_b);
            nums_c.push(sum);
        }
    }
    let mx_c = Matrix {
        nums: nums_c,
        rows: mx_a.rows,
        cols: mx_b.cols,
        row_stride: mx_a.cols,
        col_stride: 1,
    };
    Ok(mx_c)
}

pub fn mx_sub(mx_a: &Matrix, mx_b: &Matrix) -> Result<Matrix, MXError> {
    if mx_a.rows != mx_b.rows || mx_a.cols != mx_b.cols {
        return Err(MXError::InvalidDimension);
    }
    let mut nums_c: Vec<f64> = Vec::with_capacity(mx_a.nums.len());
    for i in 0..mx_a.rows {
        for j in 0..mx_b.cols {
            let sum: f64 = mx_get(i, j, mx_a) - mx_get(i, j, mx_b);
            nums_c.push(sum);
        }
    }
    let mx_c = Matrix {
        nums: nums_c,
        rows: mx_a.rows,
        cols: mx_b.cols,
        row_stride: mx_a.cols,
        col_stride: 1,
    };
    Ok(mx_c)
}

pub fn mx_req(rows: usize, cols: usize, nums: Vec<f64>) -> Result<Matrix, MXError> {
    let product = rows.checked_mul(cols).ok_or(MXError::OverFlow)?;
    if product != nums.len() {
        return Err(MXError::InvalidElementCount);
    }
    for num in &nums {
        if !num.is_finite() {
            return Err(MXError::NonFiniteValue);
        }
    }
    let mx = Matrix {
        rows,
        cols,
        nums,
        row_stride: cols,
        col_stride: 1,
    };
    Ok(mx)
}

pub fn mx_rand(rows: usize, cols: usize, state: &mut State) -> Result<Matrix, MXError> {
    let nums = rows.checked_mul(cols).ok_or(MXError::OverFlow)?;
    let mut mx_a: Vec<f64> = vec![];
    for _i in 0..nums {
        mx_a.push(rng_fn(state, 12)?);
    }
    mx_req(rows, cols, mx_a)
}

pub fn mx_zero(rows: usize, cols: usize) -> Result<Matrix, MXError> {
    let nums = rows.checked_mul(cols).ok_or(MXError::OverFlow)?;
    let mx_a: Vec<f64> = vec![0.0; nums];
    mx_req(rows, cols, mx_a)
}

pub fn mx_id(rows: usize, cols: usize) -> Result<Matrix, MXError> {
    if rows != cols {
        return Err(MXError::InvalidDimension);
    }
    let mut mx_a = mx_zero(rows, cols)?;
    let steps = cols + 1;
    for i in 0..cols {
        let mx_ix = i * steps;
        mx_a.nums[mx_ix] = 1.0;
    }
    Ok(mx_a)
}

pub fn mx_inspect(matrix: &Matrix) {
    let mi_b = (matrix.nums.len() as f64 * 8.0) / 1024.0 / 1024.0;
    println!("Number of rows: {}", matrix.rows);
    println!("Number of columns: {}", matrix.cols);
    println!("Number of elements: {}", matrix.nums.len());
    println!("Data size: {mi_b}MiB");
    match mx_min_max(matrix) {
        Ok((min, max)) => {
            println!("Min: {min} | Max: {max}")
        }
        Err(e) => println!("{e}"),
    }
}

pub fn mx_transpose(matrix: &mut Matrix) {
    std::mem::swap(&mut matrix.row_stride, &mut matrix.col_stride);
    std::mem::swap(&mut matrix.rows, &mut matrix.cols);
}

pub fn mx_min_max(matrix: &Matrix) -> Result<(f64, f64), MXError> {
    if matrix.nums.is_empty() {
        return Err(MXError::EmptyData);
    }
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    let sample = matrix.nums.len();
    for i in 0..sample {
        let val: f64 = matrix.nums[i];
        if !val.is_finite() {
            return Err(MXError::NonFiniteValue);
        }
        if val < min {
            min = val;
        }
        if val > max {
            max = val;
        }
    }
    Ok((min, max))
}

pub fn mx_set(matrix: &mut Matrix, row: usize, col: usize, value: f64) -> Result<(), MXError> {
    if row >= matrix.rows || col >= matrix.cols {
        return Err(MXError::InvalidRange);
    }
    if !value.is_finite() {
        return Err(MXError::NonFiniteValue);
    }
    let ix = mx_ix(row, col, matrix);
    matrix.nums[ix] = value;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::rng_seed;
    #[test]
    fn test_mx_mul_rectangles() -> Result<(), MXError> {
        let a = mx_req(3, 2, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0])?;
        let b = mx_req(2, 4, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0])?;
        let c = mx_mul(&a, &b)?;
        assert_eq!(c.rows, 3);
        assert_eq!(c.cols, 4);
        assert_eq!(
            c.nums,
            vec![
                11.0, 14.0, 17.0, 20.0, 23.0, 30.0, 37.0, 44.0, 35.0, 46.0, 57.0, 68.0
            ]
        );
        Ok(())
    }

    #[test]
    fn test_mx_mul_invalid_dimensions() -> Result<(), MXError> {
        let a = mx_req(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0])?;
        let b = mx_req(2, 4, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0])?;
        assert_eq!(mx_mul(&a, &b).err(), Some(MXError::InvalidDimension));
        Ok(())
    }

    #[test]
    fn test_mx_mul_square_dimensions() -> Result<(), MXError> {
        let a = mx_req(2, 2, vec![1.0, 2.0, 3.0, 4.0])?;
        let b = mx_req(2, 2, vec![1.0, 2.0, 3.0, 4.0])?;
        let c = mx_mul(&a, &b)?;
        assert_eq!(c.rows, 2);
        assert_eq!(c.cols, 2);
        assert_eq!(c.nums, vec![7.0, 10.0, 15.0, 22.0]);
        Ok(())
    }

    #[test]
    fn test_mx_add() -> Result<(), MXError> {
        let a = mx_req(2, 2, vec![2.0, 9.0, 3.0, 7.0])?;
        let b = mx_req(2, 2, vec![1.0, 2.0, 3.0, 4.0])?;
        let c = mx_add(&a, &b)?;
        assert_eq!(c.rows, 2);
        assert_eq!(c.cols, 2);
        assert_eq!(c.nums, vec![3.0, 11.0, 6.0, 11.0]);
        Ok(())
    }

    #[test]
    fn test_mx_add_invalid_dimensions() -> Result<(), MXError> {
        let a = mx_req(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0])?;
        let b = mx_req(3, 2, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0])?;
        assert_eq!(mx_add(&a, &b).err(), Some(MXError::InvalidDimension));
        Ok(())
    }

    #[test]
    fn test_mx_sub() -> Result<(), MXError> {
        let a = mx_req(2, 2, vec![2.0, 9.0, 3.0, 7.0])?;
        let b = mx_req(2, 2, vec![1.0, 2.0, 3.0, 4.0])?;
        let c = mx_sub(&a, &b)?;
        assert_eq!(c.rows, 2);
        assert_eq!(c.cols, 2);
        assert_eq!(c.nums, vec![1.0, 7.0, 0.0, 3.0]);
        Ok(())
    }

    #[test]
    fn test_mx_sub_invalid_dimensions() -> Result<(), MXError> {
        let a = mx_req(2, 3, vec![2.0, 9.0, 3.0, 7.0, 9.0, 4.0])?;
        let b = mx_req(3, 2, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0])?;
        assert_eq!(mx_sub(&a, &b).err(), Some(MXError::InvalidDimension));
        Ok(())
    }

    #[test]
    fn test_mx_req_valid() -> Result<(), MXError> {
        let a = mx_req(2, 3, vec![2.0, 9.0, 3.0, 7.0, 9.0, 4.0])?;
        assert_eq!(a.cols, 3);
        assert_eq!(a.rows, 2);
        assert_eq!(a.nums, vec![2.0, 9.0, 3.0, 7.0, 9.0, 4.0]);
        Ok(())
    }

    #[test]
    fn test_mx_req_invalid_element_count() {
        assert!(mx_req(3, 2, vec![3.0, 7.0, 9.0, 4.0]).is_err());
        assert_eq!(
            mx_req(3, 2, vec![3.0, 7.0, 9.0, 4.0]).err(),
            Some(MXError::InvalidElementCount)
        );
    }

    #[test]
    fn test_mx_org_valid() {
        let a = mx_org(vec![
            2.0, 9.0, 3.0, 7.0, 9.0, 4.0, 6.0, 8.0, 9.0, 11.0, 43.0, 7.0,
        ]);
        assert_eq!(a.rows, 3);
        assert_eq!(a.cols, 4);
        assert_eq!(
            a.nums,
            vec![2.0, 9.0, 3.0, 7.0, 9.0, 4.0, 6.0, 8.0, 9.0, 11.0, 43.0, 7.0]
        );
    }

    #[test]
    fn test_mx_org_prime() {
        let a = mx_org(vec![2.0, 9.0, 3.0, 7.0, 9.0, 4.0, 7.0]);
        assert_eq!(a.rows, 1);
        assert_eq!(a.cols, 7);
        assert_eq!(a.nums, vec![2.0, 9.0, 3.0, 7.0, 9.0, 4.0, 7.0]);
    }

    #[test]
    fn test_mx_org_zero() {
        let a = mx_org(vec![]);
        assert_eq!(a.rows, 0);
        assert_eq!(a.cols, 0);
        assert!(a.nums.is_empty());
    }

    #[test]
    fn test_mx_req_non_infinite() {
        let nan: [f64; 3] = [f64::NAN, f64::NEG_INFINITY, f64::INFINITY];
        for i in 0..nan.len() {
            let mx_a: Vec<f64> = vec![1.0, 2.0, nan[i], 4.0];
            let result = mx_req(2, 2, mx_a);
            assert_eq!(result.err(), Some(MXError::NonFiniteValue));
        }
    }

    #[test]
    fn test_mx_rand_len() -> Result<(), MXError> {
        let mut state = State { init: 2, inc: 1 };
        rng_seed(&mut state, 43, 54);
        let mx_a = mx_rand(3, 4, &mut state)?;
        assert_eq!(mx_a.rows, 3);
        assert_eq!(mx_a.cols, 4);
        assert_eq!(mx_a.nums.len(), 12);
        Ok(())
    }

    #[test]
    fn test_mx_zero() -> Result<(), MXError> {
        let mx_a = mx_zero(3, 4)?;
        assert_eq!(mx_a.rows, 3);
        assert_eq!(mx_a.cols, 4);
        assert_eq!(mx_a.nums.len(), 12);
        Ok(())
    }

    #[test]
    fn test_mx_id_valid() -> Result<(), MXError> {
        let mx_a = mx_id(3, 3)?;
        assert_eq!(mx_a.rows, 3);
        assert_eq!(mx_a.cols, 3);
        assert_eq!(mx_a.nums, vec![1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
        Ok(())
    }

    #[test]
    fn test_mx_id_invalid() -> Result<(), MXError> {
        let mx_a = mx_id(3, 4);
        assert!(mx_a.is_err());
        Ok(())
    }

    #[test]
    fn test_mx_transpose() -> Result<(), MXError> {
        let mut mx_a = mx_req(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0])?;
        mx_transpose(&mut mx_a);
        assert_eq!(mx_a.rows, 3);
        assert_eq!(mx_a.cols, 2);
        assert_eq!(mx_a.row_stride, 1);
        assert_eq!(mx_a.col_stride, 3);
        assert_eq!(mx_a.nums, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        Ok(())
    }
    #[test]
    fn test_mx_transpose_add() -> Result<(), MXError> {
        let mut mx_a = mx_req(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0])?;
        mx_transpose(&mut mx_a);
        let mut mx_b = mx_req(3, 2, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0])?;
        let mx_c = mx_add(&mut mx_a, &mut mx_b)?;
        assert_eq!(mx_c.rows, 3);
        assert_eq!(mx_c.cols, 2);
        assert_eq!(mx_c.nums, vec![2.0, 6.0, 5.0, 9.0, 8.0, 12.0]);
        Ok(())
    }
    #[test]
    fn test_mx_transpose_sub() -> Result<(), MXError> {
        let mut mx_a = mx_req(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0])?;
        mx_transpose(&mut mx_a);
        let mut mx_b = mx_req(3, 2, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0])?;
        let mx_c = mx_sub(&mut mx_a, &mut mx_b)?;
        assert_eq!(mx_c.rows, 3);
        assert_eq!(mx_c.cols, 2);
        assert_eq!(mx_c.nums, vec![0.0, 2.0, -1.0, 1.0, -2.0, 0.0]);
        Ok(())
    }

    #[test]
    fn test_mx_transpose_mul() -> Result<(), MXError> {
        let mut mx_a = mx_req(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0])?;
        mx_transpose(&mut mx_a);
        assert_eq!(mx_a.nums, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        let mx_b = mx_req(2, 2, vec![7.0, 8.0, 9.0, 10.0])?;
        let mx_c = mx_mul(&mx_a, &mx_b)?;
        assert_eq!(mx_c.rows, 3);
        assert_eq!(mx_c.cols, 2);
        assert_eq!(mx_c.nums, vec![43.0, 48.0, 59.0, 66.0, 75.0, 84.0]);
        Ok(())
    }
}
