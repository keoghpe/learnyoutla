//! Embeds every file under `challenges/` into the binary, so `learnyoutla`
//! is a single self-contained executable.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn collect(dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .expect("read challenge dir")
        .map(|e| e.expect("dir entry").path())
        .collect();
    entries.sort();
    for p in entries {
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        if p.is_dir() {
            collect(&p, base, out);
        } else {
            let rel = p
                .strip_prefix(base)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            out.push((rel, p));
        }
    }
}

fn main() {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("challenges");
    println!("cargo:rerun-if-changed=challenges");

    let mut dirs: Vec<PathBuf> = fs::read_dir(&root)
        .expect("challenges/ directory")
        .filter_map(|e| {
            let p = e.unwrap().path();
            if p.is_dir() {
                Some(p)
            } else {
                None
            }
        })
        .collect();
    dirs.sort();

    let mut code = String::from("pub static EMBEDDED: &[(&str, &[(&str, &str)])] = &[\n");
    for d in dirs {
        let id = d.file_name().unwrap().to_string_lossy().to_string();
        let mut files = Vec::new();
        collect(&d, &d, &mut files);
        code += &format!("    ({:?}, &[\n", id);
        for (rel, p) in files {
            code += &format!(
                "        ({:?}, include_str!({:?})),\n",
                rel,
                p.to_string_lossy()
            );
        }
        code += "    ]),\n";
    }
    code += "];\n";

    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("challenges_gen.rs");
    fs::write(out, code).expect("write generated challenge table");
}
