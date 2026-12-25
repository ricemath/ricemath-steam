//! Given/When/Then checks of the optional uncertainty C header (feature
//! `steam_uncertain_abi`: plain header unchanged, shared layouts, notes, error numbers, archive, guardrails).

mod tool_present;

#[cfg(test)]
mod tests {
    use super::tool_present::tool_present;
    use core::mem::{offset_of, size_of};
    use ricemath_steam_capi as c;
    use std::ffi::CStr;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
    }
    fn read(rel: &str) -> String {
        fs::read_to_string(root().join(rel)).expect("file exists")
    }
    fn text(note: i32) -> String {
        // SAFETY: the function returns a static NUL-terminated string.
        unsafe { CStr::from_ptr(c::rm_steam_note_text(note)) }
            .to_str()
            .expect("ascii")
            .to_owned()
    }

    #[test]
    fn plain_header_remains_unchanged() {
        // Given the generated plain header, when checked, then it has no uncertainty declarations.
        let plain = read("capi/include/ricemath_steam.h");
        for word in ["rm_measured", "note_text", "uncertain", "INVALID_STD_DEV"] {
            assert!(!plain.contains(word), "{word}");
        }
        if !tool_present("python3", "--version") {
            return;
        }
        let status = Command::new("python3")
            .args(["-I", "tools/gen_capi.py", "--check"])
            .current_dir(root())
            .status()
            .expect("python3");
        assert!(status.success());
    }

    #[test]
    fn shared_measured_types_have_stable_layouts() {
        assert_eq!(
            (
                size_of::<c::RmMeasured>(),
                offset_of!(c::RmMeasured, std_dev)
            ),
            (16, 8)
        );
        assert_eq!(size_of::<c::RmMeasuredOut>(), 24);
        assert_eq!(offset_of!(c::RmMeasuredOut, note), 16);
        assert_eq!(
            (
                size_of::<c::RmMeasuredF32>(),
                offset_of!(c::RmMeasuredF32, std_dev)
            ),
            (8, 4)
        );
        assert_eq!(size_of::<c::RmMeasuredOutF32>(), 12);
        assert_eq!(offset_of!(c::RmMeasuredOutF32, note), 8);
        // The header and a second library header with the same guards, in both orders, C99 and C++.
        if !tool_present("cc", "--version") || !tool_present("c++", "--version") {
            return;
        }
        let dir = std::env::temp_dir().join(format!("rm_uncertain_abi_{}", std::process::id()));
        fs::create_dir_all(&dir).expect("temp dir");
        let other = "#include <stdint.h>\n#ifndef RM_MEASURED_DEFINED\n#define RM_MEASURED_DEFINED\ntypedef struct { double value, std_dev; } rm_measured;\n#endif\n#ifndef RM_MEASURED_OUT_DEFINED\n#define RM_MEASURED_OUT_DEFINED\ntypedef struct { double value, std_dev; int32_t note; } rm_measured_out;\n#endif\n#ifndef RM_MEASURED_F32_DEFINED\n#define RM_MEASURED_F32_DEFINED\ntypedef struct { float value, std_dev; } rm_measured_f32;\n#endif\n#ifndef RM_MEASURED_OUT_F32_DEFINED\n#define RM_MEASURED_OUT_F32_DEFINED\ntypedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;\n#endif\n";
        fs::write(dir.join("other.h"), other).expect("write");
        let body = "int main(void) { rm_measured a = {1.0, 2.0}; rm_measured_out b = {a.value, a.std_dev, 0}; rm_measured_f32 f = {1.0f, 2.0f}; rm_measured_out_f32 g = {f.value, f.std_dev, 0}; return (sizeof a == 16 && sizeof b == 24 && sizeof f == 8 && sizeof g == 12 && ((char *)&b.note - (char *)&b) == 16 && ((char *)&g.note - (char *)&g) == 8) ? 0 : 1; }\n";
        let inc = root().join("capi/include");
        for (compiler, std_flag, ext) in [("cc", "-std=c99", "c"), ("c++", "-std=c++11", "cpp")] {
            for (k, order) in [
                ["ricemath_steam_uncertain.h", "other.h"],
                ["other.h", "ricemath_steam_uncertain.h"],
            ]
            .iter()
            .enumerate()
            {
                let src = dir.join(format!("t_{k}.{ext}"));
                let code = format!(
                    "#include \"{}\"\n#include \"{}\"\n{body}",
                    order[0], order[1]
                );
                fs::write(&src, code).expect("write");
                let exe = dir.join("t.out");
                let out = Command::new(compiler)
                    .args([std_flag, "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
                    .arg(&inc)
                    .arg("-I")
                    .arg(&dir)
                    .arg(&src)
                    .arg("-o")
                    .arg(&exe)
                    .output()
                    .expect("compiler");
                assert!(
                    out.status.success(),
                    "{compiler} {order:?}: {}",
                    String::from_utf8_lossy(&out.stderr)
                );
                assert!(Command::new(&exe).status().expect("run").success());
            }
        }
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn decode_uncertainty_notes() {
        assert_eq!(text(0), "no note");
        assert!(text(1 + 256).starts_with("near_limit") && text(1 + 256).ends_with("position 0"));
        assert!(text(1 + 256 * 3).ends_with("position 2"));
        assert!(
            text(2 + 256 * 2).starts_with("unavailable")
                && text(2 + 256 * 2).ends_with("position 1")
        );
        assert_eq!(text(1), "near_limit: no named input");
        assert_eq!(text(2), "unavailable: no named input");
        assert_eq!(text(99), "unknown note");
        assert_ne!(text(1 + 256), text(2 + 256));
    }

    #[test]
    fn existing_error_numbers_are_preserved() {
        let kinds = [
            c::RM_STEAM_OK,
            c::RM_STEAM_INVALID_INPUT,
            c::RM_STEAM_OUT_OF_RANGE,
            c::RM_STEAM_NO_VALUE,
            c::RM_STEAM_NULL_POINTER,
            c::RM_STEAM_PANIC,
            c::RM_STEAM_UNKNOWN_ERROR,
        ];
        assert_eq!(kinds, [0, 1, 2, 3, 4, 5, 6]);
        assert_eq!(
            (
                c::RM_STEAM_INVALID_STD_DEV,
                c::RM_STEAM_UNCERTAIN_UNSUPPORTED
            ),
            (7, 8)
        );
        let name = |k: i32| {
            // SAFETY: the function returns a static NUL-terminated string.
            unsafe { CStr::from_ptr(c::rm_steam_error_kind_name(k)) }
                .to_str()
                .expect("ascii")
                .to_owned()
        };
        assert_eq!(name(7), "invalid_std_dev");
        assert_eq!(name(8), "uncertain_unsupported");
        assert_eq!(name(6), "unknown_error");
        let header = read("capi/include/ricemath_steam_uncertain.h");
        assert!(header.contains("#define RM_STEAM_INVALID_STD_DEV 7"));
        assert!(header.contains("#define RM_STEAM_UNCERTAIN_UNSUPPORTED 8"));
    }

    #[test]
    fn package_and_verify_the_optional_abi() {
        let flow = read(".github/workflows/c-release.yml");
        assert!(flow.contains("LIB_HEADER_UNCERTAIN: ricemath_steam_uncertain.h"));
        assert!(flow.contains("\"$LIB_HEADER_UNCERTAIN\" \"$package/include/\""));
        assert!(flow.contains("grep -q \"include/$LIB_HEADER_UNCERTAIN\" listing.txt"));
        // Each function declared in the optional header is an export of the library.
        let header = read("capi/include/ricemath_steam_uncertain.h");
        let declared: Vec<&str> = header
            .lines()
            .filter_map(|l| l.strip_prefix("const char *"))
            .filter_map(|l| l.split('(').next())
            .collect();
        assert_eq!(declared, ["rm_steam_note_text"]);
        assert!(read("capi/src/uncertain.rs").contains("pub extern \"C\" fn rm_steam_note_text"));
        // The binding inventories exclude the optional call with the required reason.
        let doc = read("docs/c-api.md");
        assert!(doc.contains("rm_steam_note_text") && doc.contains("uncertain call, next rows"));
    }

    #[test]
    fn abi_change_guardrails() {
        // Given the child, then it adds no migration or Petri file.
        if !tool_present("git", "--version") {
            return;
        }
        let added = Command::new("git")
            .args(["status", "--short"])
            .current_dir(root())
            .output()
            .expect("git");
        let listing = String::from_utf8_lossy(&added.stdout).into_owned();
        assert!(!listing.contains("migrations"));
        assert!(!listing.contains("petri"));
    }
}
