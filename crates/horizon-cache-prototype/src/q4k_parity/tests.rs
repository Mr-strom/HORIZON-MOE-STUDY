use super::*;
#[test]
fn native_q4k_parity_and_separate_quantization_loss() {
    let r = run().unwrap();
    assert_eq!(r["rows"].as_array().unwrap().len(), 12);
    assert_eq!(r["cpu_graph_calls"], 36);
    let mut nonzero_loss = false;
    for row in r["rows"].as_array().unwrap() {
        for v in row["comparison_a_cache_parity"].as_array().unwrap() {
            assert_eq!(v["error"]["within_parity_tolerance"], true);
        }
        assert_eq!(row["candidate_q4k"]["metrics"]["weight_type"], Q4_K);
        assert_eq!(row["reference_q4k"]["metrics"]["weight_type"], Q4_K);
        for v in row["comparison_b_quantized_execution_difference"]
            .as_array()
            .unwrap()
        {
            nonzero_loss |= v["error"]["max_absolute_error"].as_f64().unwrap() > 0.0;
        }
    }
    assert!(nonzero_loss);
    assert_eq!(r["contexts_modules_and_handles_closed"], true);
}
#[test]
fn invalid_route_shape_and_result_rejected() {
    for ids in [vec![-1, 1], vec![4, 1], vec![1, 1], vec![0, 1, 2, 3]] {
        let mut f = fixtures().remove(0);
        f.ids = ids;
        assert!(f.validate().is_err());
    }
    let mut f = fixtures().remove(0);
    f.x.pop();
    assert!(f.validate().is_err());
    assert!(errors(&[0.0], &[f32::NAN]).is_err());
    assert!(errors(&[0.0], &[]).is_err());
    assert_eq!(
        errors(&[1.0], &[1.1]).unwrap()["within_parity_tolerance"],
        false
    );
}
#[test]
fn native_quantization_is_repeatable_and_multiblock() {
    let api = Api::load().unwrap();
    let native = Native::new(&api).unwrap();
    assert_eq!(native.metadata["block_values"], 256);
    assert_eq!(native.metadata["block_bytes"], 144);
    assert_eq!(native.metadata["cpu_dot_activation_type"], 15);
    let input: Vec<f32> = (0..OUTPUT)
        .flat_map(|row| (0..INPUT).map(move |col| weight(0, 0, row, col)))
        .collect();
    let a = native.quantize(&input).unwrap();
    let b = native.quantize(&input).unwrap();
    assert_eq!(a.bytes, b.bytes);
    assert_eq!(a.bytes.len(), PROJECTION_BYTES);
    assert_ne!(
        &a.bytes[..BLOCK_BYTES],
        &a.bytes[BLOCK_BYTES..2 * BLOCK_BYTES]
    );
    assert!(a.dequantized.iter().all(|v| v.is_finite()));
    assert!(
        errors(&input, &a.dequantized).unwrap()["rmse"]
            .as_f64()
            .unwrap()
            > 0.0
    );
    assert!(native.quantize(&input[..input.len() - 1]).is_err());
    let mut bad = input;
    bad[0] = f32::NAN;
    assert!(native.quantize(&bad).is_err());
    drop(native);
    api.close().unwrap();
}
#[test]
fn invalid_native_modes_dimensions_and_values_stop_at_rust_boundary() {
    let api = Api::load().unwrap();
    let native = Native::new(&api).unwrap();
    let ds = Dataset::new(&native).unwrap();
    let f = fixtures().remove(0);
    let flag = AtomicBool::new(false);
    assert!(native.compute(&ds, &f, None, 13, 1, &flag).is_err());
    assert!(native.compute(&ds, &f, None, Q4_K, 0, &flag).is_err());
    let mut invalid = f.clone();
    invalid.ids[0] = -1;
    assert!(native.compute(&ds, &invalid, None, Q4_K, 1, &flag).is_err());
    let mut invalid = f.clone();
    invalid.weights[0] = f32::NAN;
    assert!(native.compute(&ds, &invalid, None, Q4_K, 1, &flag).is_err());
    let mut invalid = f;
    invalid.x.pop();
    assert!(native.compute(&ds, &invalid, None, Q4_K, 1, &flag).is_err());
    let mut invalid = fixtures().remove(4);
    invalid.ids = vec![0, 1, 2, 3];
    assert!(invalid.validate().is_err());
    assert_eq!(api.calls(), 0);
    drop(ds);
    drop(native);
    api.close().unwrap();
}
