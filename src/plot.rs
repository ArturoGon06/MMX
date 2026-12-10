use std::process::{Command};
use crate::error::MXError;
use crate::matrix::{mx_min_max, Matrix};

pub struct Histogram {
    pub min: f64,
    pub max: f64,
    pub bins: Vec<usize>,
}

fn terminal_cols() -> Result<usize, String> {
    let t_cols = Command::new("tput")
        .arg("cols")
        .stdin(std::process::Stdio::inherit())
        .output()
        .map_err(|e| format!("tput cols failed: {e}"))?
        .stdout;
    let t_cols = String::from_utf8(t_cols)
        .map_err(|e| format!("tput cols failed: {e}"))?;
    let t_cols = t_cols.trim_end();
    let t_cols = t_cols.parse::<usize>()
        .map_err(|e| format!("tput cols failed: {e}"))?;
    Ok(t_cols)
}

fn terminal_rows() -> Result<usize, String> {
    let t_rows = Command::new("tput")
        .arg("lines")
        .stdin(std::process::Stdio::inherit())
        .output()
        .map_err(|e| format!("tput rows failed: {e}"))?
        .stdout;
    let t_rows = String::from_utf8(t_rows)
        .map_err(|e| format!("tput rows failed: {e}"))?;
    let t_rows = t_rows.trim_end();
    let t_rows = t_rows.parse::<usize>()
        .map_err(|e| format!("tput rows failed: {e}"))?;
    Ok(t_rows)
}

pub fn plt_hist(data: &[f64]) -> Result<(), String> {
    if data.is_empty() {
        return Err("No data to plot".to_string());
    }
    let sample: usize = data.len();
    let rows: usize = terminal_rows()?.saturating_sub(5);
    let cols: usize = terminal_cols()?;
    if cols == 0 || rows == 0 {
        return Err("terminal too small to plot".to_string());
    }
    // get x range
    let mut x_min = f64::INFINITY;
    let mut x_max = f64::NEG_INFINITY;
    for i in 0..sample {
        let val: f64 = data[i];
        if val < x_min {
            x_min = val;
        }
        if val > x_max {
            x_max = val;
        }
    }
    // bucket count
    let mut buckets: Vec<usize> = vec![0; cols];
    let mut bucket_max = 0;
    for i in 0..sample {
        let bucket_ix = (data[i] - x_min) / (x_max - x_min) * cols as f64;
        let bucket_ix = (bucket_ix as usize).min(cols - 1);
        buckets[bucket_ix] += 1;
        if buckets[bucket_ix] > bucket_max {
            bucket_max = buckets[bucket_ix];
        }
    }
    println!();
    // blocks
    let blocks: [char; 9] = [' ', '\u{2581}', '\u{2582}', '\u{2583}', '\u{2584}', '\u{2585}', '\u{2586}', '\u{2587}', '\u{2588}', ];

    // scale height
    let sub_height = blocks.len() - 1;
    for i in 0..cols {
        buckets[i] = (buckets[i] * rows * sub_height) / bucket_max;
    }
    println!();
    // plotting
    for i in 0..rows {
        let height: usize = (rows - 1 - i) * sub_height;
        for j in 0..cols {
            let blocks_ix = buckets[j].saturating_sub(height).min(sub_height);
            print!("{}", blocks[blocks_ix]);
        }
        println!()
    }
    Ok(())
}

pub fn plt_hmap(matrix: &Matrix) -> Result<Matrix, MXError> {
    let (min, max) = mx_min_max(matrix)?;
    if min == max {
        Err(MXError::ZeroRange)?;
    }
    let mut mx = matrix.clone();
    let range = max - min;
    if !range.is_finite() {
        return Err(MXError::OverFlow);
    }
    for i in 0..matrix.nums.len() {
        let x = matrix.nums[i];
        let result = (x - min) / (range);
        mx.nums[i] = result;
    }
    Ok(mx)
}
pub fn plt_shist(min: f64, max: f64, bins: usize) -> Result<Histogram, MXError> {
    let range = max - min;
    if !min.is_finite() || !max.is_finite() {
        return Err(MXError::NonFiniteValue);
    }
    if max <= min {
        return Err(MXError::InvalidRange);
    }
    if !range.is_finite() {
        return Err(MXError::OverFlow);
    }
    if bins == 0 {
        return Err(MXError::InvalidData);
    }
    let hist = Histogram{
        min,
        max,
        bins: vec![0; bins],
    };
    Ok(hist)
}
pub fn plt_shist_add(histogram: &mut Histogram, nums: f64) -> Result<(), MXError> {
    if !nums.is_finite() {
        return Err(MXError::NonFiniteValue);
    }
    if nums < histogram.min || nums > histogram.max {
        return Err(MXError::InvalidData);
    }
    let mut ix = ((nums - histogram.min) / (histogram.max - histogram.min) * histogram.bins.len() as f64) as usize;
    if ix == histogram.bins.len() {
        ix = histogram.bins.len() - 1;
    }
    histogram.bins[ix] = histogram.bins[ix].checked_add(1).ok_or(MXError::OverFlow)?;
    Ok(())
}

pub fn plt_shist_reset(histogram: &mut Histogram) {
    histogram.bins.fill(0);
}

