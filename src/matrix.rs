pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub nums: Vec<i32>,
}

pub fn read_nums(matrix: &Matrix) {
    for i in 0..matrix.rows{
        for j in 0..matrix.cols{
            print!("{} ", matrix.nums[i * matrix.cols + j]);
        }
        println!(" ");
    }
}
