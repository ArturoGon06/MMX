use mmx::{error::MXError, matrix::*, plot::*, rng::*, tensor::*};

#[test]
fn matrix_dimension_overflow() {
    assert_eq!(mx_req(usize::MAX, 2, vec![]).err(), Some(MXError::OverFlow));
}

#[test]
fn matrix_set_transposed() {
    let mut m = mx_req(2, 3, vec![1., 2., 3., 4., 5., 6.]).unwrap();
    mx_transpose(&mut m);
    mx_set(&mut m, 2, 1, 99.).unwrap();
    assert_eq!(m.nums(), &[1., 2., 3., 4., 5., 99.]);
    assert_eq!(mx_set(&mut m, 3, 0, 1.), Err(MXError::InvalidRange));
    assert_eq!(mx_set(&mut m, 0, 2, 1.), Err(MXError::InvalidRange));
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(mx_set(&mut m, 0, 0, x), Err(MXError::NonFiniteValue));
    }
    assert_eq!(m.nums(), &[1., 2., 3., 4., 5., 99.]);
}

#[test]
fn matrix_sub_shape_mismatch() {
    let a = mx_zero(2, 3).unwrap();
    let b = mx_zero(3, 2).unwrap();
    assert_eq!(mx_sub(&a, &b).err(), Some(MXError::InvalidDimension));
}

#[test]
fn matrix_min_max() {
    assert_eq!(mx_min_max(&mx_org(vec![-4., -1., -9.])), Ok((-9., -1.)));
    assert_eq!(mx_min_max(&mx_org(vec![])), Err(MXError::EmptyData));
    assert_eq!(
        mx_min_max(&mx_org(vec![f64::NAN])),
        Err(MXError::NonFiniteValue)
    );
}

#[test]
fn tensor_constructor_and_strides() {
    assert_eq!(
        ten_stride(&[3, 2, 5, 4, 6]).unwrap(),
        vec![240, 120, 24, 6, 1]
    );
    assert_eq!(ten_stride(&[usize::MAX, 2]).err(), Some(MXError::OverFlow));
    assert_eq!(
        ten_new(vec![usize::MAX, 2], vec![]).err(),
        Some(MXError::OverFlow)
    );
    assert_eq!(
        ten_new(vec![2, 2], vec![1.]).err(),
        Some(MXError::InvalidElementCount)
    );
}

#[test]
fn tensor_coordinates() {
    let mut t = ten_new(vec![2, 3, 4], (0..24).map(|x| x as f64).collect()).unwrap();
    assert_eq!(ten_get(&t, &[1, 2, 3]), Ok(23.));
    ten_set(&mut t, &[1, 2, 3], 99.).unwrap();
    assert_eq!(ten_get(&t, &[1, 2, 3]), Ok(99.));
    assert_eq!(ten_get(&t, &[1, 2]), Err(MXError::InvalidDimension));
    assert_eq!(ten_get(&t, &[2, 0, 0]), Err(MXError::InvalidData));
    assert_eq!(ten_set(&mut t, &[0, 3, 0], 5.), Err(MXError::InvalidData));
    assert_eq!(t.data()[23], 99.);
}

#[test]
fn tensor_arithmetic() {
    let a = ten_new(vec![2], vec![6., -8.]).unwrap();
    let b = ten_new(vec![2], vec![2., 4.]).unwrap();
    assert_eq!(ten_add(&a, &b).unwrap().data(), &[8., -4.]);
    assert_eq!(ten_sub(&a, &b).unwrap().data(), &[4., -12.]);
    assert_eq!(ten_mul(&a, &b).unwrap().data(), &[12., -32.]);
    assert_eq!(ten_div(&a, &b).unwrap().data(), &[3., -2.]);
    let c = ten_new(vec![1, 2], vec![2., 4.]).unwrap();
    for op in [ten_add, ten_sub, ten_mul, ten_div] {
        assert_eq!(op(&a, &c).err(), Some(MXError::InvalidDimension));
    }
    let z = ten_new(vec![2], vec![1., -0.]).unwrap();
    assert_eq!(ten_div(&a, &z).err(), Some(MXError::InvalidOpt));
}

#[test]
fn tensor_reshape_and_scalar() {
    let t = ten_new(vec![2, 2], vec![1., 2., 3., 4.]).unwrap();
    let mut r = ten_shape(&t, &[4]).unwrap();
    assert_eq!(r.shape(), &[4]);
    assert_eq!(r.data(), t.data());
    ten_set(&mut r, &[0], 9.).unwrap();
    assert_eq!(t.data()[0], 1.);
    assert_eq!(
        ten_shape(&t, &[3]).err(),
        Some(MXError::InvalidElementCount)
    );
    let scalar = ten_new(vec![], vec![7.]).unwrap();
    assert_eq!(ten_get(&scalar, &[]), Ok(7.));
    let empty = ten_new(vec![0, 2], vec![]).unwrap();
    assert_eq!(ten_get(&empty, &[0, 0]), Err(MXError::InvalidData));
}

fn seeded() -> State {
    let mut s = State { init: 0, inc: 1 };
    rng_seed(&mut s, 42, 54);
    s
}

#[test]
fn rng_zero_rounds_and_uniform_bounds() {
    let mut s = seeded();
    let before = s.init;
    assert_eq!(rng_fn(&mut s, 0), Err(MXError::InvalidRange));
    assert_eq!(s.init, before);
    for _ in 0..10_000 {
        assert!((0.0..1.0).contains(&rng_f(&mut s)));
    }
}

#[test]
fn ziggurat_layers_and_distribution() {
    let l = rng_zigg_new();
    assert_eq!(l.lay_xs().len(), LAYER_COUNT + 1);
    assert_eq!(l.lay_ys().len(), LAYER_COUNT + 1);
    assert!(l.lay_xs().iter().chain(l.lay_ys()).all(|x| x.is_finite()));
    assert!(l.lay_xs().windows(2).all(|w| w[0] >= w[1]));
    assert!(l.lay_ys().windows(2).all(|w| w[0] <= w[1]));
    let mut s = seeded();
    let mut other = seeded();
    let samples: Vec<_> = (0..100_000)
        .map(|_| {
            let x = rng_zigg(&mut s, &l);
            assert_eq!(x, rng_zigg(&mut other, &l));
            assert!(x.is_finite());
            x
        })
        .collect();
    let stats = rng_stat(&samples).unwrap();
    assert!(stats.mean.abs() < 0.03);
    assert!((stats.var - 1.).abs() < 0.05);
    assert!(stats.kurt.abs() < 0.15);
}

#[test]
fn heatmap_values_and_layout() {
    let mut m = mx_req(2, 3, vec![-2., 0., 2., 4., 6., 8.]).unwrap();
    mx_transpose(&mut m);
    let h = plt_hmap(&m).unwrap();
    assert_eq!((h.rows(), h.cols()), (3, 2));
    assert_eq!((h.row_stride(), h.col_stride()), (1, 3));
    for (actual, expected) in h.nums().iter().zip([0., 0.2, 0.4, 0.6, 0.8, 1.]) {
        assert!((actual - expected).abs() < 1e-12);
    }
    assert_eq!(m.nums(), &[-2., 0., 2., 4., 6., 8.]);
}

#[test]
fn heatmap_errors() {
    assert_eq!(plt_hmap(&mx_org(vec![])).err(), Some(MXError::EmptyData));
    assert_eq!(
        plt_hmap(&mx_org(vec![2., 2.])).err(),
        Some(MXError::ZeroRange)
    );
    assert_eq!(
        plt_hmap(&mx_org(vec![-f64::MAX, f64::MAX])).err(),
        Some(MXError::OverFlow)
    );
    assert_eq!(
        plt_hmap(&mx_org(vec![f64::NAN])).err(),
        Some(MXError::NonFiniteValue)
    );
}

#[test]
fn streaming_histogram_boundaries_and_reset() {
    let mut h = plt_shist(-2., 2., 4).unwrap();
    assert_eq!((h.min(), h.max()), (-2., 2.));
    assert_eq!(h.bins(), &[0, 0, 0, 0]);
    for x in [-2., -1.5, -1., 0., 1., 2.] {
        plt_shist_add(&mut h, x).unwrap();
    }
    assert_eq!(h.bins(), &[2, 1, 1, 2]);
    for x in [-3., 3.] {
        assert_eq!(plt_shist_add(&mut h, x), Err(MXError::InvalidData));
    }
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(plt_shist_add(&mut h, x), Err(MXError::NonFiniteValue));
    }
    assert_eq!(h.bins(), &[2, 1, 1, 2]);
    plt_shist_reset(&mut h);
    assert_eq!(h.bins(), &[0, 0, 0, 0]);
}

#[test]
fn streaming_histogram_invalid_initialization() {
    assert_eq!(plt_shist(0., 1., 0).err(), Some(MXError::InvalidData));
    assert_eq!(plt_shist(1., 1., 4).err(), Some(MXError::InvalidRange));
    assert_eq!(plt_shist(2., 1., 4).err(), Some(MXError::InvalidRange));
    assert_eq!(
        plt_shist(f64::NAN, 1., 4).err(),
        Some(MXError::NonFiniteValue)
    );
    assert_eq!(
        plt_shist(0., f64::INFINITY, 4).err(),
        Some(MXError::NonFiniteValue)
    );
    assert_eq!(
        plt_shist(-f64::MAX, f64::MAX, 4).err(),
        Some(MXError::OverFlow)
    );
}

#[test]
fn terminal_histogram_empty() {
    assert_eq!(plt_hist(&[]), Err(MXError::InvalidData));
}

// Requires a working terminal and tput. Run explicitly from a terminal.
#[test]
#[ignore]
fn terminal_histogram_smoke() {
    assert_eq!(plt_hist(&[1., 2., 3., 4.]), Ok(()));
    assert_eq!(plt_hist(&[1., 1.]), Err(MXError::ZeroRange));
    assert_eq!(plt_hist(&[1., f64::NAN]), Err(MXError::NonFiniteValue));
    assert_eq!(plt_hist(&[-f64::MAX, f64::MAX]), Err(MXError::OverFlow));
}
