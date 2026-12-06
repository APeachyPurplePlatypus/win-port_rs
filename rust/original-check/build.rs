//! Builds the oracle: a 32-bit C program that runs the original routines.

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The original routines the oracle can run. Each is one file of the C reconstruction.
const ORIGINAL_ROUTINES: [&str; 22] = [
    "use_tools",
    "set_owner",
    "next_unit",
    "top_unit",
    "bottom_unit",
    "on_map",
    "rand_range",
    "random_reseed",
    "randmize",
    "random_activate",
    "map_index_in_range",
    "set_colony",
    "set_tribe",
    "set_village",
    "set_europe",
    "boycott",
    "has_father",
    "get_treaty",
    "pissed",
    "get_cargo",
    "get_cargo_amount",
    "piss_factor",
];

fn main() {
    let repository_root = repository_root();
    let oracle_source = Path::new("oracle").join("oracle.c");
    let oracle_program =
        PathBuf::from(env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("oracle");

    let mut sources = vec![oracle_source.clone()];
    for routine in ORIGINAL_ROUTINES {
        sources.push(
            repository_root
                .join("src")
                .join("game")
                .join(format!("{routine}.c")),
        );
    }
    for source in &sources {
        println!("cargo:rerun-if-changed={}", source.display());
    }
    println!("cargo:rerun-if-env-changed=CC");

    compile_oracle(&repository_root, &sources, &oracle_program);
    println!(
        "cargo:rustc-env=ORIGINAL_ORACLE={}",
        oracle_program.display()
    );
}

fn repository_root() -> PathBuf {
    let crate_directory =
        PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR"));
    crate_directory
        .parent()
        .and_then(Path::parent)
        .expect("this crate sits two directories below the repository root")
        .to_path_buf()
}

fn compile_oracle(repository_root: &Path, sources: &[PathBuf], oracle_program: &Path) {
    let compiler = env::var("CC").unwrap_or_else(|_| "cc".to_string());
    let include_directory = repository_root.join("include");
    let status = Command::new(&compiler)
        // The game's records have their 1995 sizes only in a 32-bit build.
        .arg("-m32")
        .args(["-std=gnu99", "-O0", "-w"])
        // The shared header names Windows calling conventions this compiler does not have.
        .args(["-D__stdcall=", "-D__cdecl="])
        .arg("-I")
        .arg(include_directory.join("gen"))
        .arg("-I")
        .arg(&include_directory)
        .args(sources)
        .arg("-o")
        .arg(oracle_program)
        .status()
        .unwrap_or_else(|error| panic!("could not start the C compiler `{compiler}`: {error}"));
    assert!(
        status.success(),
        "`{compiler} -m32` could not build the oracle ({status}). The comparison with the original \
         needs a C compiler that can build 32-bit programs; set CC to one."
    );
}
