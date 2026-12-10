// use mmx::error::MXError;
// use mmx::matrix::{mx_inspect, mx_req};
// use mmx::rng::{State, rng_seed, rng_stat, rng_zigg, Layers, calc_layer, LAYER_COUNT};
// use mmx::plot::{plt_shist_reset, plt_shist, plt_shist_add};
// use mmx::tensor::{ten_shape, ten_new};

fn main() {
    //
}
/*fn main() {
    let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
    let shape = vec![2, 5];
    let mut tensor = ten_new(shape, data).unwrap();
    let value = ten_get(&tensor, &[1, 4]).unwrap();
    println!("{}", value); // before the change
    ten_set(&mut tensor, &[1, 4], 99.0).unwrap();
    let value = ten_get(&tensor, &[1, 4]).unwrap();
    println!("{}", value); // after the change
}
 */

/*fn main() -> Result<(), MXError> {
    let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0];
    let shape = vec![2, 3, 4];
    let ten_a = ten_new(shape, data)?;
    let ten_b = ten_shape(&ten_a, &[usize::MAX, 2])?;
    println!("Old shape: {:?}", ten_a.shape);
    println!("New shape: {:?}", ten_b.shape);
    println!("Data: {:?}", ten_b.data);
    Ok(())
}
*/

/*fn main() -> Result<(), MXError> {
    let data = vec![-2.0, 3.0];
    let data_b = vec![4.0, -5.0];
    let shape = vec![2];
    let ten_a = ten_new(shape.clone(), data)?;
    let ten_b = ten_new(shape.clone(), data_b)?;
    let ten_c = ten_mul(&ten_a, &ten_b)?;
    println!("Ten_Div: {:?}", ten_c.data);
    Ok(())
}
 */

/*
fn main(){
    // rng gen
    let mut data = vec![0.0f64; 10_000_000];
    let mut state = State { init: 2, inc: 1 };
    let mut layer = Layers { lay_xs: [0.0f64; LAYER_COUNT + 1], lay_ys: [0.0f64; LAYER_COUNT + 1] };
    rng_seed(&mut state, 42, 54);
    calc_layer(&mut layer);
    for i in 0...data.len() {
        data[i] = rng_zigg(&mut state, &mut layer);
    }
    // actual plotting
    match plt_hist(&data) {
        Ok(()) => {},
        Err(e) => println!("plt data corrupted: {e}"),
    }
    match rng_stat(&data) {
        Ok(_stats) => {},
        Err(e) => println!("{e}"),
    }
}
*/

/*
fn main() {
    let mut state = State { init: 2, inc: 1, };
    mx_seed(&mut state, 42, 54);
    for _i in 0..10 {
        let roll = mx_rngfn(&mut state);
        println!("Roll: {roll}");
    }
}
*/

/* fn main() {
    let mx_a: Vec<f64> = vec![
        124.1, 452.7, -32.5, 87.2,
        649.2, 952.4, 12.8, -45.6,
        23.4, -872.1, 472.9, 231.4,
        -56.7, 98.2, 345.6, 0.0,
        782.3, 14.5, -123.9, 567.8,
        9.1, 234.5, 67.8, -901.2,
    ];

    let result = mx_req(8, 3, mx_a);

    match result {
        Ok(result) => mx_print(&result),
        Err(err) => println!("{err}"),
    }
}
*/

/*
fn main() -> Result<(), MXError> {
     let mut mx_a = mx_req(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0])?;
     mx_print(&mx_a, 1);
     println!();
     mx_transpose(&mut mx_a);
     mx_print(&mx_a, 1);
     Ok(())
}
 */