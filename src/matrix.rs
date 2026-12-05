pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub nums: Vec<f64>,
}

pub fn mx_print(matrix: &Matrix) {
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
/// Creates a matrix from a vector of float ints,
/// automatically choosing dimensions closest to a square.
pub fn mx_org (nums: Vec<f64>) -> Matrix {
    let vec_len = nums.len();
    let mut rows = 0;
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
pub fn mx_mul(mx_a: &Matrix, mx_b: &Matrix) -> Result<Matrix, String>{
    if mx_a.cols != mx_b.rows {
        return Err(String::from("Matrix dimensions do not match"));
    }
    let mut nums_c: Vec<f64> = vec!(0.0; mx_a.rows * mx_b.cols);
    let rows_c = mx_a.rows;
    let cols_c = mx_b.cols;
    for i in 0..rows_c {
        for k in 0..mx_a.cols {
            for j in 0..cols_c {
                nums_c[i * cols_c + j] += mx_a.nums[i * mx_a.cols + k] * mx_b.nums[k * mx_b.cols + j];
            }
        }
    }
    let mx_c = Matrix {
        nums: nums_c,
        rows: mx_a.rows,
        cols: mx_b.cols,
    };
    Ok(mx_c)
}

pub fn mx_add (mx_a: &Matrix, mx_b: &Matrix) -> Result<Matrix, String> {
    if mx_a.rows != mx_b.rows || mx_a.cols != mx_b.cols {
        return Err(String::from("Matrix dimensions do not match"));
    }
    let mut nums_c: Vec<f64> = Vec::with_capacity(mx_a.nums.len());
    for i in 0..mx_a.nums.len() {
        let sum: f64 = mx_a.nums[i] + mx_b.nums[i];
        nums_c.push(sum);
    }
    let mx_c = Matrix {
        nums: nums_c,
        rows: mx_a.rows,
        cols: mx_b.cols,
    };
Ok(mx_c)
}

pub fn mx_sub (mx_a: &Matrix, mx_b: &Matrix) -> Result<Matrix, String> {
    if mx_a.rows != mx_b.rows || mx_a.cols != mx_b.cols {
        return Err(String::from("Matrix dimensions do not match"));
    }
    let mut nums_c: Vec<f64> = Vec::with_capacity(mx_a.nums.len());
    for i in 0..mx_a.nums.len() {
        let sum: f64 = mx_a.nums[i] - mx_b.nums[i];
        nums_c.push(sum);
    }
    let mx_c =  Matrix {
        nums: nums_c,
        rows: mx_a.rows,
        cols: mx_b.cols,
    };
    Ok(mx_c)
}

pub fn mx_req(rows: usize, cols: usize, nums: Vec<f64>) -> Result<Matrix, String> {
    if rows * cols != nums.len() {
        return Err(String::from("Number of elements does not match requested dimensions"));
    }
    let mx = Matrix {
        rows,
        cols,
        nums,
    };
    Ok(mx)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_mx_mul_rectangles() -> Result<(), String> {
        let a = mx_req(3, 2, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0])?;
        let b = mx_req(2, 4, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0])?;
        let c = mx_mul(&a, &b)?;
        assert_eq!(c.rows, 3);
        assert_eq!(c.cols, 4);
        assert_eq!(c.nums, vec![11.0, 14.0, 17.0, 20.0, 23.0, 30.0, 37.0, 44.0, 35.0, 46.0, 57.0, 68.0]);
        Ok(())
    }

    #[test]
    fn test_mx_mul_invalid_dimensions() -> Result<(), String> {
        let a = mx_req(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0])?;
        let b = mx_req(2, 4, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0])?;
        assert!(mx_mul(&a, &b).is_err());
        Ok(())
    }

    #[test]
    fn test_mx_mul_square_dimensions() -> Result<(), String> {
        let a = mx_req(2, 2, vec![1.0, 2.0, 3.0, 4.0])?;
        let b = mx_req(2, 2, vec![1.0, 2.0, 3.0, 4.0])?;
        let c = mx_mul(&a, &b)?;
        assert_eq!(c.rows, 2);
        assert_eq!(c.cols, 2);
        assert_eq!(c.nums, vec![7.0, 10.0, 15.0, 22.0]);
        Ok(())
    }

    #[test]
    fn test_mx_add () -> Result<(), String> {
        let a = mx_req(2, 2, vec![2.0, 9.0, 3.0, 7.0])?;
        let b = mx_req(2, 2, vec![1.0, 2.0, 3.0, 4.0])?;
        let c = mx_add(&a, &b)?;
        assert_eq!(c.rows, 2);
        assert_eq!(c.cols, 2);
        assert_eq!(c.nums, vec![3.0, 11.0, 6.0, 11.0]);
        Ok(())
    }

    #[test]
    fn test_mx_add_invalid_dimensions() -> Result<(), String> {
        let a = mx_req(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0])?;
        let b = mx_req(3, 2, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0])?;
        assert!(mx_add(&a, &b).is_err());
        Ok(())
    }

    #[test]
    fn test_mx_sub() -> Result<(), String> {
        let a = mx_req(2, 2, vec![2.0, 9.0, 3.0, 7.0])?;
        let b = mx_req(2, 2, vec![1.0, 2.0, 3.0, 4.0])?;
        let c = mx_sub(&a, &b)?;
        assert_eq!(c.rows, 2);
        assert_eq!(c.cols, 2);
        assert_eq!(c.nums, vec![1.0, 7.0, 0.0, 3.0]);
        Ok(())
    }

    #[test]
    fn test_mx_sub_invalid_dimensions() -> Result<(), String> {
        let a = mx_req(2, 3, vec![2.0, 9.0, 3.0, 7.0, 9.0, 4.0])?;
        let b = mx_req(3, 2, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0])?;
        assert!(mx_sub(&a, &b).is_err());
        Ok(())
    }

    #[test]
    fn test_mx_req_valid() -> Result<(), String> {
        let a = mx_req(2, 3, vec![2.0, 9.0, 3.0, 7.0, 9.0, 4.0])?;
        assert_eq!(a.cols, 3);
        assert_eq!(a.rows, 2);
        assert_eq!(a.nums, vec![2.0, 9.0, 3.0, 7.0, 9.0, 4.0]);
        Ok(())
    }

    #[test]
    fn test_mx_req_invalid_dimensions() {
        let _a = mx_req(2, 3, vec![3.0, 7.0, 9.0, 4.0]);
        assert!(mx_req(3, 2, vec![3.0, 7.0, 9.0, 4.0]).is_err());
    }

    #[test]
    fn test_mx_org_valid() {
        let a = mx_org(vec![2.0, 9.0, 3.0, 7.0, 9.0, 4.0, 6.0, 8.0, 9.0, 11.0, 43.0, 7.0]);
        assert_eq!(a.rows, 3);
        assert_eq!(a.cols, 4);
        assert_eq!(a.nums, vec![2.0, 9.0, 3.0, 7.0, 9.0, 4.0, 6.0, 8.0, 9.0, 11.0, 43.0, 7.0]);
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
}