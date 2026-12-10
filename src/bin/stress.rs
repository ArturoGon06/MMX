use mmx::{matrix::*, plot::*, rng::*, tensor::*};
use std::{
    hint::black_box,
    panic::{AssertUnwindSafe, catch_unwind},
    time::Instant,
};

type TestResult = Result<(), Box<dyn std::error::Error>>;
fn timed<T>(name: &str, f: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let result = black_box(f());
    println!("  {name}: {:.3} ms", start.elapsed().as_secs_f64() * 1000.0);
    result
}
fn check(name: &str, f: impl FnOnce() -> TestResult) -> bool {
    println!("\n=== {name} ===");
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(())) => {
            println!("PASS");
            true
        }
        Ok(Err(e)) => {
            println!("FAIL: {e}");
            false
        }
        Err(_) => {
            println!("FAIL: panic/assertion");
            false
        }
    }
}
fn main() {
    println!(
        "MMX v0.1.0 baseline | release={} | usize={} bits",
        !cfg!(debug_assertions),
        usize::BITS
    );
    let mut results = Vec::new();
    results.push(check("Matrix multiplication", || {
        for n in [128usize, 256, 512, 1024] {
            let a = mx_req(n, n, (0..n * n).map(|i| (i % 13) as f64 - 6.0).collect())?;
            let b = mx_req(n, n, (0..n * n).map(|i| (i % 7) as f64 - 3.0).collect())?;
            let c = timed(&format!("{n} x {n}"), || {
                mx_mul(black_box(&a), black_box(&b))
            })?;
            assert_eq!((c.rows(), c.cols()), (n, n));
            for i in 0..n {
                for j in 0..n {
                    if n <= 128 || (i * n + j) % 997 == 0 || (i == n - 1 && j == n - 1) {
                        let expected: f64 = (0..n)
                            .map(|k| a.nums()[i * n + k] * b.nums()[k * n + j])
                            .sum();
                        assert_eq!(c.nums()[i * n + j], expected);
                    }
                }
            }
        }
        Ok(())
    }));
    results.push(check("Transpose and matrix arithmetic", || {
        let mut a = mx_req(2, 3, vec![1., 2., 3., 4., 5., 6.])?;
        let ptr = a.nums().as_ptr();
        timed("1M transposes", || {
            for _ in 0..1_000_000 {
                mx_transpose(black_box(&mut a));
            }
        });
        assert_eq!(
            (a.rows(), a.cols(), a.row_stride(), a.col_stride()),
            (2, 3, 3, 1)
        );
        assert_eq!(a.nums().as_ptr(), ptr);
        mx_transpose(&mut a);
        let b = mx_req(3, 2, vec![1., 4., 2., 5., 3., 6.])?;
        assert_eq!(mx_add(&a, &b)?.nums(), vec![2., 8., 4., 10., 6., 12.]);
        assert_eq!(mx_sub(&a, &b)?.nums(), vec![0.; 6]);
        let c = mx_req(2, 2, vec![1., 2., 3., 4.])?;
        assert_eq!(mx_mul(&a, &c)?.nums(), vec![13., 18., 17., 24., 21., 30.]);
        Ok(())
    }));
    results.push(check("Tensor arithmetic and access", || {
        let n = 2_000_000usize;
        let mut a = ten_new(vec![100, 100, 200], vec![6.; n])?;
        let b = ten_new(vec![100, 100, 200], vec![2.; n])?;
        for (name, op, expected) in [
            (
                "add",
                ten_add as fn(&Tensor, &Tensor) -> Result<Tensor, mmx::error::MXError>,
                8.,
            ),
            ("sub", ten_sub, 4.),
            ("mul", ten_mul, 12.),
            ("div", ten_div, 3.),
        ] {
            let c = timed(name, || op(black_box(&a), black_box(&b)))?;
            assert_eq!(c.data().len(), n);
            assert!(c.data().iter().all(|&x| x == expected));
        }
        timed("1M indexed reads", || -> TestResult {
            for i in 0..1_000_000 {
                let cord = [i / 20000, (i / 200) % 100, i % 200];
                assert_eq!(ten_get(black_box(&a), black_box(&cord))?, 6.);
            }
            Ok(())
        })?;
        timed("1M indexed writes", || -> TestResult {
            for i in 0..1_000_000 {
                let cord = [i / 20000, (i / 200) % 100, i % 200];
                ten_set(black_box(&mut a), black_box(&cord), 7.)?;
            }
            Ok(())
        })?;
        assert!(a.data()[..1_000_000].iter().all(|&x| x == 7.));
        assert!(a.data()[1_000_000..].iter().all(|&x| x == 6.));
        let c = timed("reshape", || ten_shape(&a, &[2000, 1000]))?;
        assert_eq!(c.data(), a.data());
        Ok(())
    }));
    results.push(check("Uniform RNG", || {
        let mut s = State { init: 0, inc: 1 };
        rng_seed(&mut s, 42, 54);
        let n = 10_000_000;
        let mean = timed("10M uniform samples", || {
            let mut sum = 0.;
            for _ in 0..n {
                let x = rng_f(black_box(&mut s));
                assert!((0.0..1.0).contains(&x));
                sum += x;
            }
            sum / n as f64
        });
        println!("  mean={mean:.8}");
        assert!((mean - 0.5).abs() < 0.001);
        Ok(())
    }));
    results.push(check("Ziggurat and statistics", || {
        let mut s = State { init: 0, inc: 1 };
        rng_seed(&mut s, 42, 54);
        let l = timed("layer initialization", || rng_zigg_new());
        let data: Vec<f64> = timed("10M normal samples", || {
            (0..10_000_000)
                .map(|_| rng_zigg(black_box(&mut s), black_box(&l)))
                .collect()
        });
        assert!(data.iter().all(|x| x.is_finite()));
        let st = timed("statistics", || rng_stat(&data))?;
        println!(
            "  mean={:.8} variance={:.8} excess kurtosis={:.8}",
            st.mean, st.var, st.kurt
        );
        assert!(st.mean.abs() < 0.003 && (st.var - 1.).abs() < 0.005 && st.kurt.abs() < 0.02);
        Ok(())
    }));
    results.push(check("Streaming histogram", || {
        let mut h = plt_shist(0., 100., 100)?;
        timed("10M insertions", || -> TestResult {
            for i in 0..10_000_000 {
                plt_shist_add(black_box(&mut h), (i % 100) as f64 + 0.5)?;
            }
            Ok(())
        })?;
        assert!(h.bins().iter().all(|&x| x == 100_000));
        plt_shist_add(&mut h, 100.)?;
        assert_eq!(h.bins()[99], 100_001);
        plt_shist_reset(&mut h);
        assert_eq!(h.bins(), vec![0; 100]);
        println!(
            "  counter storage: {} bytes",
            h.bins().len() * size_of::<usize>()
        );
        Ok(())
    }));
    results.push(check("Heatmap", || {
        let n = 2048usize;
        let a = mx_req(n, n, (0..n * n).map(|i| i as f64).collect())?;
        let b = timed("2048 x 2048 normalization", || plt_hmap(&a))?;
        assert_eq!(b.nums().len(), n * n);
        assert!(
            b.nums()
                .iter()
                .enumerate()
                .all(|(i, &x)| x == i as f64 / (n * n - 1) as f64)
        );
        assert_eq!(a.nums()[n * n - 1], (n * n - 1) as f64);
        Ok(())
    }));
    results.push(check("Invalid inputs", || {
        assert!(mx_req(2, 2, vec![1.]).is_err());
        assert!(mx_req(1, 1, vec![f64::NAN]).is_err());
        assert!(ten_new(vec![usize::MAX, 2], vec![]).is_err());
        let a = ten_new(vec![1], vec![1.])?;
        let b = ten_new(vec![1], vec![0.])?;
        assert!(ten_get(&a, &[1]).is_err());
        assert!(ten_div(&a, &b).is_err());
        assert!(plt_hmap(&mx_req(1, 2, vec![-f64::MAX, f64::MAX])?).is_err());
        assert!(plt_hmap(&mx_req(1, 2, vec![1., 1.])?).is_err());
        assert!(plt_shist(0., 1., 0).is_err());
        let mut h = plt_shist(0., 1., 2)?;
        for x in [-1., 2., f64::NAN, f64::INFINITY] {
            assert!(plt_shist_add(&mut h, x).is_err());
        }
        Ok(())
    }));
    results.push(check("Known issue: matrix dimension overflow", || {
        assert!(
            mx_req(usize::MAX / 2 + 1, 2, vec![]).is_err(),
            "wrapped dimensions accepted"
        );
        Ok(())
    }));
    let passed = results.iter().filter(|&&x| x).count();
    println!("\nSUMMARY: {passed}/{} groups passed", results.len());
    if passed != results.len() {
        std::process::exit(1);
    }
}
