//! The C examples of `docs/c-api.md` compile, run and print the text block that follows each one.

#[cfg(test)]
#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

#[cfg(test)]
#[cfg(all(unix, not(target_env = "musl")))]
mod tests {
    use super::tool_present::tool_present;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    const PAGE: &str = include_str!("../../docs/c-api.md");
    const HEADER: &str = include_str!("../include/ricemath_steam.h");

    /// A `c` block with the `text` block that follows it.
    struct Example {
        code: String,
        expected: String,
    }

    fn examples(text: &str) -> Vec<Example> {
        let mut blocks: Vec<(String, String, usize, usize)> = Vec::new();
        let lines: Vec<&str> = text.lines().collect();
        let mut i = 0;
        while i < lines.len() {
            let line = lines[i];
            if line.starts_with("```") && line != "```" {
                let end = (i + 1..lines.len()).find(|&j| lines[j] == "```").unwrap();
                blocks.push((line[3..].to_string(), lines[i + 1..end].join("\n"), i, end));
                i = end;
            }
            i += 1;
        }
        let mut found = Vec::new();
        for pair in blocks.windows(2) {
            let (first, second) = (&pair[0], &pair[1]);
            if first.0 == "c" && second.0 == "text" && second.2 == first.3 + 2 {
                found.push(Example {
                    code: first.1.clone(),
                    expected: second.1.clone(),
                });
            }
        }
        found
    }

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn library() -> PathBuf {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
        let status = Command::new(cargo)
            .args(["build", "--offline", "-p", "ricemath-steam-capi", "--lib"])
            .current_dir(root())
            .status()
            .unwrap();
        assert!(status.success(), "the C library builds");
        let lib = root().join("target/debug/libricemath_steam_capi.a");
        assert!(lib.is_file(), "the static library exists");
        lib
    }

    fn run_example(dir: &Path, lib: &Path, index: usize, code: &str) -> String {
        let source = if code.contains("int main") {
            format!("{code}\n")
        } else {
            format!(
                "#include <stdio.h>\n#include <stdint.h>\n#include \"ricemath_steam.h\"\nint main(void)\n{{\n{code}\n    return 0;\n}}\n"
            )
        };
        let file = dir.join(format!("example{index}.c"));
        let exe = dir.join(format!("example{index}"));
        fs::write(&file, source).unwrap();
        let build = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(root().join("capi/include"))
            .arg(&file)
            .arg(lib)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .output()
            .unwrap();
        assert!(
            build.status.success(),
            "example {index} compiles: {}",
            String::from_utf8_lossy(&build.stderr)
        );
        let run = Command::new(&exe).output().unwrap();
        assert!(run.status.success(), "example {index} runs");
        String::from_utf8(run.stdout)
            .unwrap()
            .trim_end()
            .to_string()
    }

    #[test]
    fn each_c_example_prints_the_text_block_after_it() {
        if !tool_present("cc", "--version") {
            return;
        }
        // Given the C examples of the page, when each is compiled and run, then its output equals the block after it.
        let all = examples(PAGE);
        assert!(all.len() >= 37, "found {} examples", all.len());
        let dir = std::env::temp_dir().join(format!("ricemath-steam-page-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let lib = library();
        for (index, example) in all.iter().enumerate() {
            let out = run_example(&dir, &lib, index, &example.code);
            assert_eq!(out, example.expected, "example {index}");
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn each_function_of_the_header_has_its_own_section() {
        // Given the header, when its f64 functions are listed, then the page has a section with each label.
        let mut names = Vec::new();
        for line in HEADER.lines() {
            let Some(rest) = line.strip_prefix("int32_t rm_steam_") else {
                continue;
            };
            let name = rest.split('(').next().unwrap();
            if name.ends_with("_f32") || name.starts_with("error_kind") || name == "version" {
                continue;
            }
            names.push(name.to_string());
        }
        assert_eq!(names.len(), 49);
        for name in names {
            let header = format!("\n### `{name}`\n");
            let start = PAGE
                .find(&header)
                .unwrap_or_else(|| panic!("section {name}"));
            let body = &PAGE[start + 4..];
            let body = &body[..body.find("\n### ").unwrap_or(body.len())];
            for label in [
                "**In plain words:**",
                "**Call:**",
                "**Inputs:**",
                "**Result:**",
                "**Errors:**",
                "**Example:**",
                "**Method:**",
            ] {
                assert!(body.contains(label), "{name} has {label}");
            }
        }
    }
}
