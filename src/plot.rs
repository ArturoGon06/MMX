use std::process::{Command};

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
