//! The Python `steam_state` over the C library: `python/tests/test_whole_state.py` and the bits of
//! the Rust result.

use std::io;
use std::path::PathBuf;
use std::process::Command;
#[path = "support/library.rs"]
mod library;
use library::library;

use ricemath_steam::whole_task::steam_state;

fn setup() -> io::Result<Option<(PathBuf, PathBuf)>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let lib = library(&root, "libricemath_steam_capi.so")?;
    let have_pytest = Command::new("python3")
        .args(["-c", "import pytest"])
        .status()
        .is_ok_and(|s| s.success());
    Ok(if have_pytest { Some((root, lib)) } else { None })
}

/// Given the C library of this build, when the Python tests of `steam_state` run, then they pass.
#[test]
fn python_whole_state_tests_pass() {
    let Some((root, lib)) = setup().expect("C library build succeeds") else {
        return;
    };
    let done = Command::new("python3")
        .args([
            "-m",
            "pytest",
            "-q",
            "-p",
            "no:cacheprovider",
            "tests/test_whole_state.py",
        ])
        .current_dir(root.join("python"))
        .env("RICEMATH_STEAM_LIB", &lib)
        .output()
        .expect("python3 starts");
    let text = String::from_utf8_lossy(&done.stdout);
    assert!(done.status.success(), "{text}");
}

/// Given the points of the task, when Python and Rust run, then each number has the same bits.
#[test]
fn python_numbers_have_the_bits_of_rust() {
    let Some((root, lib)) = setup().expect("C library build succeeds") else {
        return;
    };
    let script = "import struct, sys\nimport pyrmathsteam as s\n\
        for p, t in [(1.0, 300.0), (1.0, 573.15), (25.0, 650.0), (0.101325, 373.15)]:\n\
        \x20   r = s.steam_state(p=p, t=t)\n\
        \x20   v = [r.state.rho, r.state.h, r.state.s, r.state.cp, r.state.w, r.viscosity,\n\
        \x20        r.saturation_temperature, r.saturation_pressure, r.difference_to_saturation,\n\
        \x20        r.thermal_conductivity]\n\
        \x20   print(' '.join('none' if x is None else str(struct.unpack('<Q', struct.pack('<d', x))[0]) for x in v))\n";
    let done = Command::new("python3")
        .args(["-c", script])
        .current_dir(root.join("python"))
        .env("RICEMATH_STEAM_LIB", &lib)
        .output()
        .expect("python3 starts");
    let text = String::from_utf8_lossy(&done.stdout).into_owned();
    assert!(
        done.status.success(),
        "{}",
        String::from_utf8_lossy(&done.stderr)
    );
    let bits = |x: Option<f64>| x.map_or_else(|| "none".to_string(), |v| v.to_bits().to_string());
    for (line, (p, t)) in text.lines().zip([
        (1.0, 300.0),
        (1.0, 573.15),
        (25.0, 650.0),
        (0.101_325, 373.15),
    ]) {
        let r = steam_state(p, t).expect("a valid point");
        let want = [
            Some(r.state.rho),
            Some(r.state.h),
            Some(r.state.s),
            Some(r.state.cp),
            Some(r.state.w),
            Some(r.viscosity),
            r.saturation_temperature,
            r.saturation_pressure,
            r.difference_to_saturation,
            r.thermal_conductivity,
        ]
        .map(bits)
        .join(" ");
        assert_eq!(line, want, "at ({p}, {t})");
    }
    assert_eq!(text.lines().count(), 4);
}
