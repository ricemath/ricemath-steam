//! The C bulk call: bits equal to `call_batch`, name to id, bad rows, call errors, four threads.

#[cfg(test)]
mod tests {

    use core::ffi::c_char;
    use ricemath_steam::bulk::{FUNCTIONS, call_batch, find};
    use ricemath_steam_capi::{
        RM_STEAM_BULK_LENGTH_MISMATCH, RM_STEAM_BULK_NULL_POINTER, RM_STEAM_BULK_OK,
        RM_STEAM_BULK_UNKNOWN_FUNCTION, RM_STEAM_BULK_UNKNOWN_NAME, rm_steam_call_batch,
        rm_steam_function_count, rm_steam_function_id, rm_steam_function_shape,
    };

    /// Reference rows: a grid of values per input name; some rows are outside the ranges.
    fn column(name: &str) -> Vec<f64> {
        match name {
            "p" => vec![0.1, 1.0, 3.0, 25.0, 0.0005, 80.0, 10.0, 0.5],
            "t" => vec![300.0, 450.0, 500.0, 650.0, 1200.0, 373.15, 620.0, 280.0],
            "rho" => vec![1.0, 998.0, 0.5, 322.0, 600.0, 10.0, 0.0, 1100.0],
            "v" => vec![0.001, 0.5, 1.0, 0.01, 0.1, 3.0, 0.002, 0.0003],
            "u" | "h" => vec![100.0, 500.0, 1500.0, 2600.0, 2800.0, 3400.0, 300.0, 4000.0],
            "s" => vec![0.5, 1.5, 3.0, 6.0, 7.0, 8.5, 5.0, 2.0],
            "x" => vec![0.0, 0.3, 0.5, 1.0, 0.9, 0.1, 0.7, 0.2],
            "wavelength" => vec![0.589, 0.5, 0.7, 0.4, 0.6, 0.55, 0.65, 0.45],
            other => panic!("no column for {other}"),
        }
    }

    fn bits(v: &[f64]) -> Vec<u64> {
        v.iter().map(|x| x.to_bits()).collect()
    }

    /// Calls the C export on the row range `from..to` of the columns of function `id`.
    fn c_call(
        id: i32,
        cols: &[Vec<f64>],
        n_out: usize,
        from: usize,
        to: usize,
    ) -> (Vec<Vec<f64>>, Vec<i32>, i32) {
        let rows = to - from;
        let ptrs: Vec<*const f64> = cols.iter().map(|c| c[from..to].as_ptr()).collect();
        let lens = vec![rows; cols.len()];
        let mut outs = vec![vec![0.0_f64; rows]; n_out];
        let out_ptrs: Vec<*mut f64> = outs.iter_mut().map(Vec::as_mut_ptr).collect();
        let mut status = vec![-1_i32; rows];
        // SAFETY: the arrays have one entry for each input and output; each buffer holds `rows` values.
        let r = unsafe {
            rm_steam_call_batch(
                id,
                rows,
                ptrs.as_ptr(),
                lens.as_ptr(),
                out_ptrs.as_ptr(),
                status.as_mut_ptr(),
            )
        };
        (outs, status, r)
    }

    fn rust_call(id: u16, cols: &[Vec<f64>], n_out: usize) -> (Vec<Vec<f64>>, Vec<i32>) {
        let n = cols[0].len();
        let ins: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let mut outs = vec![vec![0.0_f64; n]; n_out];
        let mut status = vec![-1; n];
        let mut views: Vec<&mut [f64]> = outs.iter_mut().map(Vec::as_mut_slice).collect();
        call_batch(id, &ins, &mut views, &mut status).unwrap();
        (outs, status)
    }

    #[test]
    fn every_function_has_the_bits_of_the_rust_call() {
        // Given every function of the table, when the C call runs the reference rows, then the bits equal call_batch.
        assert_eq!(
            usize::try_from(rm_steam_function_count()).unwrap(),
            FUNCTIONS.len()
        );
        for f in FUNCTIONS {
            let cols: Vec<Vec<f64>> = f.inputs.iter().map(|n| column(n)).collect();
            let n = cols[0].len();
            let (outs, status, r) = c_call(i32::from(f.id), &cols, f.outputs.len(), 0, n);
            assert_eq!(r, RM_STEAM_BULK_OK, "{}", f.name);
            let (want, want_status) = rust_call(f.id, &cols, f.outputs.len());
            assert_eq!(status, want_status, "{}", f.name);
            for (a, b) in outs.iter().zip(&want) {
                let (a, b) = (bits(a), bits(b));
                for (x, y) in a.iter().zip(&b) {
                    let nan = f64::from_bits(*x).is_nan() && f64::from_bits(*y).is_nan();
                    assert!(nan || x == y, "{}", f.name);
                }
            }
        }
    }

    #[test]
    fn name_to_id_finds_each_name_and_an_unknown_name_gives_minus_four() {
        // Given a name of the table, when rm_steam_function_id runs, then it gives its id; else -4.
        for f in FUNCTIONS {
            let name = format!("{}\0", f.name);
            // SAFETY: `name` is NUL-terminated.
            let got = unsafe { rm_steam_function_id(name.as_ptr().cast::<c_char>()) };
            assert_eq!(got, i32::from(f.id));
            assert_eq!(find(f.name).map(|g| g.id), Some(f.id));
        }
        // SAFETY: the string is NUL-terminated.
        let unknown = unsafe { rm_steam_function_id(c"no_such_function".as_ptr()) };
        assert_eq!(unknown, RM_STEAM_BULK_UNKNOWN_NAME);
        assert_eq!(unknown, -4);
        // SAFETY: a null name is allowed.
        let got = unsafe { rm_steam_function_id(core::ptr::null()) };
        assert_eq!(got, RM_STEAM_BULK_NULL_POINTER);
        let (mut a, mut b) = (0_usize, 0_usize);
        // SAFETY: both pointers are valid.
        let got = unsafe { rm_steam_function_shape(2, &raw mut a, &raw mut b) };
        assert_eq!(got, RM_STEAM_BULK_OK);
        assert_eq!(
            (a, b),
            (FUNCTIONS[2].inputs.len(), FUNCTIONS[2].outputs.len())
        );
        // SAFETY: both pointers are valid.
        let got = unsafe { rm_steam_function_shape(9999, &raw mut a, &raw mut b) };
        assert_eq!(got, RM_STEAM_BULK_UNKNOWN_FUNCTION);
    }

    #[test]
    fn a_bad_row_has_nan_and_a_status_and_the_others_keep_their_bits() {
        // Given a column with one bad row, when the C call runs, then that row has NaN and a status other than 0.
        let id = find("saturation_pressure").unwrap().id;
        let t = vec![300.0, f64::NAN, 500.0, -5.0, 600.0];
        let (outs, status, r) = c_call(i32::from(id), std::slice::from_ref(&t), 1, 0, 5);
        assert_eq!(r, 0);
        for i in 0..5 {
            match ricemath_steam::saturation_pressure(t[i]) {
                Ok(v) => assert_eq!((status[i], outs[0][i].to_bits()), (0, v.to_bits())),
                Err(_) => assert!(status[i] != 0 && outs[0][i].is_nan(), "row {i}"),
            }
        }
        assert!(status.iter().any(|s| *s != 0));
    }

    #[test]
    fn a_call_error_is_found_before_a_value_is_written() {
        // Given an unknown id and a wrong length, when the C call runs, then it returns an error and writes nothing.
        let t = vec![300.0, 400.0, 500.0];
        let (outs, status, r) = c_call(9999, std::slice::from_ref(&t), 1, 0, 3);
        assert_eq!(r, RM_STEAM_BULK_UNKNOWN_FUNCTION);
        assert!(outs[0].iter().all(|v| *v == 0.0) && status == [-1, -1, -1]);
        let id = i32::from(find("saturation_pressure").unwrap().id);
        let ptrs = [t.as_ptr()];
        let lens = [2_usize];
        let mut out = [7.0_f64; 3];
        let out_ptrs = [out.as_mut_ptr()];
        let mut st = [-1_i32; 3];
        // SAFETY: the arrays have one entry each; the buffers hold the stated lengths.
        let r = unsafe {
            rm_steam_call_batch(
                id,
                3,
                ptrs.as_ptr(),
                lens.as_ptr(),
                out_ptrs.as_ptr(),
                st.as_mut_ptr(),
            )
        };
        assert_eq!(r, RM_STEAM_BULK_LENGTH_MISMATCH);
        assert!(out.iter().all(|v| v.to_bits() == 7.0_f64.to_bits()) && st == [-1; 3]);
    }

    #[test]
    fn an_input_of_length_one_is_used_for_every_row() {
        // Given a length-1 input, when the C call runs, then every row uses it.
        let id = i32::from(find("viscosity").unwrap().id);
        let t = vec![300.0, 350.0, 400.0];
        let rho = [998.0_f64];
        let ptrs = [rho.as_ptr(), t.as_ptr()];
        let lens = [1_usize, 3];
        let mut out = [0.0_f64; 3];
        let out_ptrs = [out.as_mut_ptr()];
        let mut st = [-1_i32; 3];
        // SAFETY: the arrays have one entry each; the buffers hold the stated lengths.
        let r = unsafe {
            rm_steam_call_batch(
                id,
                3,
                ptrs.as_ptr(),
                lens.as_ptr(),
                out_ptrs.as_ptr(),
                st.as_mut_ptr(),
            )
        };
        assert_eq!(r, 0);
        for i in 0..3 {
            let want = ricemath_steam::viscosity(998.0_f64, t[i]).unwrap();
            assert_eq!(out[i].to_bits(), want.to_bits());
        }
    }

    #[test]
    fn four_threads_on_four_parts_equal_one_call_bit_for_bit() {
        // Given the rows cut into four parts on four threads, when joined, then they equal one call.
        let f = find("state_pt").unwrap();
        let n = 64;
        let p: Vec<f64> = (0..n).map(|i| 0.01 + 0.5 * f64::from(i)).collect();
        let t: Vec<f64> = (0..n).map(|i| 280.0 + 11.0 * f64::from(i)).collect();
        let cols = vec![p, t];
        let id = i32::from(f.id);
        let k = f.outputs.len();
        let (whole, whole_status, r) = c_call(id, &cols, k, 0, 64);
        assert_eq!(r, 0);
        let joined: Vec<_> = std::thread::scope(|s| {
            let handles: Vec<_> = (0..4)
                .map(|part| {
                    let cols = &cols;
                    s.spawn(move || c_call(id, cols, k, part * 16, part * 16 + 16))
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        for (field, whole_field) in whole.iter().enumerate() {
            let mut parts = Vec::new();
            for (o, _, r) in &joined {
                assert_eq!(*r, 0);
                parts.extend_from_slice(&o[field]);
            }
            let same = parts
                .iter()
                .zip(whole_field)
                .all(|(a, b)| a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()));
            assert!(same, "field {field}");
        }
        let parts_status: Vec<i32> = joined.iter().flat_map(|(_, s, _)| s.clone()).collect();
        assert_eq!(parts_status, whole_status);
        assert!(whole_whole_status.contains(&0));
    }
}
