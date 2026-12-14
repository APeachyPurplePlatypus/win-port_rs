//! Builds the oracles: 32-bit C programs that run the original routines.
//!
//! An oracle is made of groups. A group is `NAME.c` in the oracle's groups directory, which
//! holds the runners for some original routines, and `NAME.routines` beside it, which lists
//! the original routines to link for it, one name a line. Adding a group means adding those
//! two files and nothing else: this script finds every group, links the routines they list,
//! and writes the table the oracle looks runners up in.
//!
//! A group whose routines include some that only a C++ compiler builds (those that reach into
//! the base of a window object) lists them in `NAME.cxx_routines` instead.
//!
//! A routine that the shared stand-ins already define, for the routines that call it, is
//! listed in `NAME.renamed_routines` as `routine new_name`, and built under the new name. A
//! routine whose calls to such a routine must reach the original instead is listed in
//! `NAME.redirected_routines` as `routine called new_name`, a line for each routine it calls
//! so, and built calling `new_name`, whichever compiler builds it.
//!
//! The game's groups stand in for the drawing library's routines, so the drawing library's
//! own groups are built into an oracle of their own.

use std::collections::BTreeSet;
use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const ORACLE_DIRECTORY: &str = "oracle";
const SHARED_ORACLE_SOURCES: [&str; 2] = ["oracle/oracle_main.c", "oracle/host_stubs.c"];
/// The layers of the original program a listed routine may come from, searched in this order.
const ORIGINAL_LAYERS: [&str; 3] = ["game", "gfx", "platform"];
/// The C port's definitions of the game's globals.
const GLOBALS_SOURCE: &str = "src/gen/globals.c";
/// What marks a declaration as a C routine's in a file written for the C++ compiler.
const C_LINKAGE_MARK: &str = "extern \"C\"";
/// Globals that live inside another global: `name container offset` on each line.
const GLOBAL_ALIASES: &str = "src/gen/aliases.txt";

/// One oracle program: where its groups are, what it is called, and the variable that tells
/// the tests where it is.
struct OracleProgram {
    groups_directory: &'static str,
    program_name: &'static str,
    location_variable: &'static str,
}

const ORACLE_PROGRAMS: [OracleProgram; 2] = [
    OracleProgram {
        groups_directory: "oracle/groups",
        program_name: "oracle",
        location_variable: "ORIGINAL_ORACLE",
    },
    OracleProgram {
        groups_directory: "oracle/drawing_groups",
        program_name: "drawing_oracle",
        location_variable: "ORIGINAL_DRAWING_ORACLE",
    },
];

fn main() {
    let repository_root = repository_root();
    let output_directory = PathBuf::from(env::var("OUT_DIR").expect("cargo sets OUT_DIR"));
    println!("cargo:rerun-if-changed={ORACLE_DIRECTORY}");
    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=CXX");
    for program in &ORACLE_PROGRAMS {
        let location = build_oracle_program(&repository_root, &output_directory, program);
        println!(
            "cargo:rustc-env={}={}",
            program.location_variable,
            location.display()
        );
    }
}

/// Builds one oracle program from its groups, and gives where it is.
fn build_oracle_program(
    repository_root: &Path,
    output_directory: &Path,
    program: &OracleProgram,
) -> PathBuf {
    let groups_directory = Path::new(program.groups_directory);
    let group_names = find_group_names(groups_directory);

    let group_table = output_directory.join(format!("{}_group_table.c", program.program_name));
    fs::write(&group_table, render_group_table(&group_names))
        .unwrap_or_else(|error| panic!("could not write {}: {error}", group_table.display()));

    let mut sources: Vec<PathBuf> = SHARED_ORACLE_SOURCES.iter().map(PathBuf::from).collect();
    sources.push(repository_root.join(GLOBALS_SOURCE));
    for group_name in &group_names {
        sources.push(groups_directory.join(format!("{group_name}.c")));
    }
    for source in &sources {
        println!("cargo:rerun-if-changed={}", source.display());
    }
    // Written by this script on every run, so it is not among the files that start one.
    sources.push(group_table);
    for routine in routines_listed_by(groups_directory, &group_names) {
        let original = find_original_routine(repository_root, &routine);
        println!("cargo:rerun-if-changed={}", original.display());
        sources.push(c_source_of(&original, output_directory));
    }
    for (routine, new_name) in renamed_routines_listed_by(groups_directory, &group_names) {
        let original = find_original_routine(repository_root, &routine);
        println!("cargo:rerun-if-changed={}", original.display());
        sources.push(c_source_naming(
            &original,
            &[(&routine, &new_name)],
            &new_name,
            output_directory,
        ));
    }
    let redirected_routines = redirected_routines_listed_by(groups_directory, &group_names);
    let cxx_routines = cxx_routines_listed_by(groups_directory, &group_names);
    let redirected_c_routines: BTreeSet<&String> = redirected_routines
        .iter()
        .map(|(routine, _, _)| routine)
        .filter(|routine| !cxx_routines.contains(*routine))
        .collect();
    for routine in redirected_c_routines {
        let original = find_original_routine(repository_root, routine);
        println!("cargo:rerun-if-changed={}", original.display());
        sources.push(c_source_naming(
            &original,
            &redirections_of(&redirected_routines, routine),
            routine,
            output_directory,
        ));
    }
    for routine in &cxx_routines {
        let original = find_original_routine(repository_root, routine);
        println!("cargo:rerun-if-changed={}", original.display());
        sources.push(compile_cxx_routine(
            repository_root,
            &original,
            &redirections_of(&redirected_routines, routine),
            output_directory,
        ));
    }

    let oracle_program = output_directory.join(program.program_name);
    compile_oracle(repository_root, &sources, &oracle_program);
    oracle_program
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
fn find_group_names(groups_directory: &Path) -> Vec<String> {
    let entries = fs::read_dir(groups_directory)
        .unwrap_or_else(|error| panic!("could not list {}: {error}", groups_directory.display()));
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
fn routines_listed_by(groups_directory: &Path, group_names: &[String]) -> BTreeSet<String> {
    let mut routines = BTreeSet::new();
    for group_name in group_names {
        let list = groups_directory.join(format!("{group_name}.routines"));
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
fn cxx_routines_listed_by(groups_directory: &Path, group_names: &[String]) -> BTreeSet<String> {
    let mut routines = BTreeSet::new();
    for group_name in group_names {
        let list = groups_directory.join(format!("{group_name}.cxx_routines"));
        if !list.exists() {
            continue;
        }
        let listed = fs::read_to_string(&list)
            .unwrap_or_else(|error| panic!("could not read {}: {error}", list.display()));
        routines.extend(names_listed_in(&listed));
    }
    routines
}

/// Every original routine the groups list as built under another name, with that name. A
/// group need not have such a list.
fn renamed_routines_listed_by(
    groups_directory: &Path,
    group_names: &[String],
) -> BTreeSet<(String, String)> {
    lines_listed_by(groups_directory, group_names, "renamed_routines")
        .into_iter()
        .map(
            |(list, line)| match line.split_whitespace().collect::<Vec<_>>()[..] {
                [routine, new_name] => (routine.to_string(), new_name.to_string()),
                _ => panic!(
                    "{}: expected `routine new_name`, found `{line}`",
                    list.display()
                ),
            },
        )
        .collect()
}

/// Every original routine the groups list as built with its calls to another routine sent to
/// a new name, with the routine called and that name. A group need not have such a list.
fn redirected_routines_listed_by(
    groups_directory: &Path,
    group_names: &[String],
) -> BTreeSet<(String, String, String)> {
    lines_listed_by(groups_directory, group_names, "redirected_routines")
        .into_iter()
        .map(
            |(list, line)| match line.split_whitespace().collect::<Vec<_>>()[..] {
                [routine, called, new_name] => (
                    routine.to_string(),
                    called.to_string(),
                    new_name.to_string(),
                ),
                _ => panic!(
                    "{}: expected `routine called new_name`, found `{line}`",
                    list.display()
                ),
            },
        )
        .collect()
}

/// Each line of the groups' lists with the given extension, with the list it is in.
fn lines_listed_by(
    groups_directory: &Path,
    group_names: &[String],
    extension: &str,
) -> Vec<(PathBuf, String)> {
    group_names
        .iter()
        .map(|group_name| groups_directory.join(format!("{group_name}.{extension}")))
        .filter(|list| list.exists())
        .flat_map(|list| {
            let listed = fs::read_to_string(&list)
                .unwrap_or_else(|error| panic!("could not read {}: {error}", list.display()));
            names_listed_in(&listed)
                .map(|line| (list.clone(), line))
                .collect::<Vec<_>>()
        })
        .collect()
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

/// A copy of an original routine, as `c_source_of` gives it, named `copy_name`, in which
/// `name` stands for `stands_for`.
/// The calls of `routine` that the redirected routines send elsewhere, each with the name
/// it is sent to.
fn redirections_of<'a>(
    redirected_routines: &'a BTreeSet<(String, String, String)>,
    routine: &str,
) -> Vec<(&'a str, &'a str)> {
    redirected_routines
        .iter()
        .filter(|(redirected, _, _)| redirected == routine)
        .map(|(_, called, new_name)| (called.as_str(), new_name.as_str()))
        .collect()
}

fn c_source_naming(
    original: &Path,
    names: &[(&str, &str)],
    copy_name: &str,
    output_directory: &Path,
) -> PathBuf {
    let text = fs::read_to_string(original)
        .unwrap_or_else(|error| panic!("could not read {}: {error}", original.display()));
    let copy = output_directory.join(format!("{copy_name}.c"));
    let definitions: String = names
        .iter()
        .map(|(name, stands_for)| format!("#define {name} {stands_for}\n"))
        .collect();
    let renamed = format!(
        "{definitions}#line 1 \"{}\"\n{}",
        original.display(),
        text.replace(C_LINKAGE_MARK, "extern")
    );
    fs::write(&copy, renamed)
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

/// Compiles an original routine that only a C++ compiler builds, each of its calls to a
/// routine of `redirections` sent to the new name given with it, and gives the object file
/// to link into the oracle.
fn compile_cxx_routine(
    repository_root: &Path,
    original: &Path,
    redirections: &[(&str, &str)],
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
        .args(
            redirections
                .iter()
                .map(|(called, new_name)| format!("-D{called}={new_name}")),
        )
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
