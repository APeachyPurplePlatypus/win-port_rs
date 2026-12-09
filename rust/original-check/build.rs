//! Builds the oracle: a 32-bit C program that runs the original routines.
//!
//! The oracle is made of groups. A group is `oracle/groups/NAME.c`, which holds the runners
//! for some original routines, and `oracle/groups/NAME.routines`, which lists the original
//! routines to link for it, one name a line. Adding a group means adding those two files and
//! nothing else: this script finds every group, links the routines they list, and writes the
//! table the oracle looks runners up in.
//!
//! A group whose routines include some that only a C++ compiler builds (those that reach into
//! the base of a window object) lists them in `oracle/groups/NAME.cxx_routines` instead.

use std::collections::BTreeSet;
use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const ORACLE_DIRECTORY: &str = "oracle";
const GROUPS_DIRECTORY: &str = "oracle/groups";
const SHARED_ORACLE_SOURCES: [&str; 2] = ["oracle/oracle_main.c", "oracle/host_stubs.c"];
/// The layers of the original program a listed routine may come from, searched in this order.
const ORIGINAL_LAYERS: [&str; 3] = ["game", "gfx", "platform"];
/// The C port's definitions of the game's globals.
const GLOBALS_SOURCE: &str = "src/gen/globals.c";
/// What marks a declaration as a C routine's in a file written for the C++ compiler.
const C_LINKAGE_MARK: &str = "extern \"C\"";
/// Globals that live inside another global: `name container offset` on each line.
const GLOBAL_ALIASES: &str = "src/gen/aliases.txt";

fn main() {
    let repository_root = repository_root();
    let output_directory = PathBuf::from(env::var("OUT_DIR").expect("cargo sets OUT_DIR"));
    let group_names = find_group_names();

    let group_table = output_directory.join("oracle_group_table.c");
    fs::write(&group_table, render_group_table(&group_names))
        .unwrap_or_else(|error| panic!("could not write {}: {error}", group_table.display()));

    let mut sources: Vec<PathBuf> = SHARED_ORACLE_SOURCES.iter().map(PathBuf::from).collect();
    sources.push(repository_root.join(GLOBALS_SOURCE));
    for group_name in &group_names {
        sources.push(Path::new(GROUPS_DIRECTORY).join(format!("{group_name}.c")));
    }

    println!("cargo:rerun-if-changed={ORACLE_DIRECTORY}");
    println!("cargo:rerun-if-env-changed=CC");
    for source in &sources {
        println!("cargo:rerun-if-changed={}", source.display());
    }
    // Written by this script on every run, so it is not among the files that start one.
    sources.push(group_table);
    for routine in routines_listed_by(&group_names) {
        let original = find_original_routine(&repository_root, &routine);
        println!("cargo:rerun-if-changed={}", original.display());
        sources.push(c_source_of(&original, &output_directory));
    }

    println!("cargo:rerun-if-env-changed=CXX");
    for routine in cxx_routines_listed_by(&group_names) {
        let original = find_original_routine(&repository_root, &routine);
        println!("cargo:rerun-if-changed={}", original.display());
        sources.push(compile_cxx_routine(
            &repository_root,
            &original,
            &output_directory,
        ));
    }

    let oracle_program = output_directory.join("oracle");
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

/// The name of every group, sorted so that the build does not depend on directory order.
fn find_group_names() -> Vec<String> {
    let entries = fs::read_dir(GROUPS_DIRECTORY)
        .unwrap_or_else(|error| panic!("could not list {GROUPS_DIRECTORY}: {error}"));
    let mut group_names: Vec<String> = entries
        .map(|entry| entry.expect("a readable directory entry").path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "c"))
        .map(|path| {
            path.file_stem()
                .expect("a file name")
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    group_names.sort();
    group_names
}

/// Every original routine the groups list, once each however many groups list it.
fn routines_listed_by(group_names: &[String]) -> BTreeSet<String> {
    let mut routines = BTreeSet::new();
    for group_name in group_names {
        let list = Path::new(GROUPS_DIRECTORY).join(format!("{group_name}.routines"));
        let listed = fs::read_to_string(&list).unwrap_or_else(|error| {
            panic!(
                "group `{group_name}` needs its routine list {}: {error}",
                list.display()
            )
        });
        routines.extend(names_listed_in(&listed));
    }
    routines
}

/// Every original routine the groups list as needing the C++ compiler. A group need not
/// have such a list.
fn cxx_routines_listed_by(group_names: &[String]) -> BTreeSet<String> {
    let mut routines = BTreeSet::new();
    for group_name in group_names {
        let list = Path::new(GROUPS_DIRECTORY).join(format!("{group_name}.cxx_routines"));
        if !list.exists() {
            continue;
        }
        let listed = fs::read_to_string(&list)
            .unwrap_or_else(|error| panic!("could not read {}: {error}", list.display()));
        routines.extend(names_listed_in(&listed));
    }
    routines
}

fn names_listed_in(list: &str) -> impl Iterator<Item = String> + '_ {
    list.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(String::from)
}

fn find_original_routine(repository_root: &Path, routine: &str) -> PathBuf {
    ORIGINAL_LAYERS
        .iter()
        .map(|layer| {
            repository_root
                .join("src")
                .join(layer)
                .join(format!("{routine}.c"))
        })
        .find(|source| source.exists())
        .unwrap_or_else(|| panic!("no original routine `{routine}` under src/{ORIGINAL_LAYERS:?}"))
}

/// The file to compile for an original routine: the routine's own file, or, when that was
/// written for the 1995 C++ compiler, a copy in which each declaration marked as a C
/// routine's is a plain C declaration.
fn c_source_of(original: &Path, output_directory: &Path) -> PathBuf {
    let text = fs::read_to_string(original)
        .unwrap_or_else(|error| panic!("could not read {}: {error}", original.display()));
    if !text.contains(C_LINKAGE_MARK) {
        return original.to_path_buf();
    }
    let copy = output_directory.join(original.file_name().expect("a file name"));
    fs::write(&copy, text.replace(C_LINKAGE_MARK, "extern"))
        .unwrap_or_else(|error| panic!("could not write {}: {error}", copy.display()));
    copy
}

fn render_group_table(group_names: &[String]) -> String {
    let mut table = String::from("#include \"oracle_support.h\"\n\n");
    for group_name in group_names {
        table += &format!("extern const struct oracle_runner {group_name}_runners[];\n");
        table += &format!("extern const unsigned {group_name}_runner_count;\n");
    }
    table += "\nconst struct oracle_group oracle_groups[] = {\n";
    for group_name in group_names {
        table += &format!("    {{ {group_name}_runners, &{group_name}_runner_count }},\n");
    }
    table += "};\n";
    table += &format!(
        "const unsigned oracle_group_count = {};\n",
        group_names.len()
    );
    table
}

/// Linker options that place each aliased global inside its container, as the C port does.
/// An alias into a container that the globals source does not define (the window objects,
/// which are C++) is left out: no routine the oracle runs may need it.
fn global_alias_options(repository_root: &Path) -> Vec<String> {
    let globals_source = read_repository_file(repository_root, GLOBALS_SOURCE);
    let aliases = read_repository_file(repository_root, GLOBAL_ALIASES);
    aliases
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            let [name, container, offset] = fields[..] else {
                panic!("{GLOBAL_ALIASES}: expected `name container offset`, found `{line}`");
            };
            (name, container, offset)
        })
        .filter(|(_name, container, _offset)| defines_global(&globals_source, container))
        .map(|(name, container, offset)| format!("-Wl,--defsym,{name}={container}+{offset}"))
        .collect()
}

fn read_repository_file(repository_root: &Path, relative_path: &str) -> String {
    let file = repository_root.join(relative_path);
    fs::read_to_string(&file)
        .unwrap_or_else(|error| panic!("could not read {}: {error}", file.display()))
}

/// Whether `global` appears in the C source as a whole identifier.
fn defines_global(c_source: &str, global: &str) -> bool {
    let is_identifier_character =
        |character: char| character.is_ascii_alphanumeric() || character == '_';
    c_source.match_indices(global).any(|(start, _)| {
        let before = c_source[..start].chars().next_back();
        let after = c_source[start + global.len()..].chars().next();
        !before.is_some_and(is_identifier_character) && !after.is_some_and(is_identifier_character)
    })
}

/// What the C and the C++ compiler are both given.
fn shared_compiler_options(repository_root: &Path) -> Vec<OsString> {
    let include_directory = repository_root.join("include");
    let mut options: Vec<OsString> = [
        // The game's records have their 1995 sizes only in a 32-bit build.
        "-m32",
        "-O0",
        "-w",
        // The shared header names Windows calling conventions these compilers do not have.
        "-D__stdcall=",
        "-D__cdecl=",
    ]
    .iter()
    .map(OsString::from)
    .collect();
    for directory in [
        PathBuf::from(ORACLE_DIRECTORY),
        include_directory.join("gen"),
        include_directory,
    ] {
        options.push("-I".into());
        options.push(directory.into());
    }
    options
}

/// Compiles an original routine that only a C++ compiler builds, and gives the object file
/// to link into the oracle.
fn compile_cxx_routine(
    repository_root: &Path,
    original: &Path,
    output_directory: &Path,
) -> PathBuf {
    let compiler = env::var("CXX").unwrap_or_else(|_| "c++".to_string());
    let object = output_directory
        .join(original.file_stem().expect("a file name"))
        .with_extension("o");
    let status = Command::new(&compiler)
        .args(["-x", "c++", "-std=gnu++03"])
        // The oracle is linked as a C program, which has no C++ runtime to call.
        .args(["-fno-exceptions", "-fno-rtti"])
        .args(shared_compiler_options(repository_root))
        .arg("-c")
        .arg(original)
        .arg("-o")
        .arg(&object)
        .status()
        .unwrap_or_else(|error| panic!("could not start the C++ compiler `{compiler}`: {error}"));
    assert!(
        status.success(),
        "`{compiler} -m32` could not build {} ({status}). The comparison with the original \
         needs a C++ compiler that can build 32-bit objects; set CXX to one.",
        original.display()
    );
    object
}

fn compile_oracle(repository_root: &Path, sources: &[PathBuf], oracle_program: &Path) {
    let compiler = env::var("CC").unwrap_or_else(|_| "cc".to_string());
    let status = Command::new(&compiler)
        .arg("-std=gnu99")
        .args(shared_compiler_options(repository_root))
        .args(sources)
        .args(global_alias_options(repository_root))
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
