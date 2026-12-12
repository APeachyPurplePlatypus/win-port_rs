#!/usr/bin/env python3
"""Which original routines call which, and which are ready to port next.

    python3 rust/port-plan/port_plan.py build      # write rust/port-plan/call-graph.json
    python3 rust/port-plan/port_plan.py check      # fail if call-graph.json is out of date
    python3 rust/port-plan/port_plan.py summary    # how much is ported, how much is ready
    python3 rust/port-plan/port_plan.py ready      # the routines that can be ported now

The original program is one routine per C file under src/game, src/gfx and src/platform. A
routine depends on another when the other's name appears in its body: a call, or its address
taken. That reading is slightly generous (a local variable that shares a routine's name counts),
which is the safe direction for ordering work.

A routine is "ported" when rust/rules or rust/host has a public function of the same name (in
snake case, so `ColonistIcon` is `colonist_icon`), and "ready" when
it is not ported, belongs to the game layer, and every game routine it depends on is ported.
Routines it needs from the gfx and platform layers that are not ported yet are listed beside it
as its host calls: those are what the Rust host layer has to offer before the routine can run.
"""
import json
import re
import sys
from pathlib import Path

REPOSITORY_ROOT = Path(__file__).resolve().parents[2]
ORIGINAL_SOURCE = REPOSITORY_ROOT / "src"
RUST_SOURCES = (REPOSITORY_ROOT / "rust" / "rules" / "src", REPOSITORY_ROOT / "rust" / "host" / "src")
CALL_GRAPH_FILE = Path(__file__).resolve().parent / "call-graph.json"

LAYERS = ("game", "gfx", "platform")
RULES_LAYER = "game"
ORIGINAL_SOURCE_ENCODING = "latin-1"

BLOCK_COMMENT = re.compile(r"/\*.*?\*/", re.S)
LINE_COMMENT = re.compile(r"//[^\n]*")
STRING_LITERAL = re.compile(r'"(\\.|[^"\\])*"')
CHARACTER_LITERAL = re.compile(r"'(\\.|[^'\\])*'")
# A routine's body opens with a brace alone at the start of a line, or closing its signature.
BODY_START = re.compile(r"^\{|\)[^;{}]*\{\s*$", re.M)
IDENTIFIER = re.compile(r"\b[A-Za-z_]\w*\b")
METHOD_CALL = re.compile(r"(?:->|\.)\s*([A-Za-z_]\w*)\s*\(")
WORD_START_INSIDE_NAME = re.compile(r"(?<=[a-z0-9])(?=[A-Z])")
RUST_PUBLIC_FUNCTION = re.compile(r"^\s*pub fn ([a-z_][a-z0-9_]*)", re.M)


def find_original_routines():
    """Every routine's layer and source file, by routine name."""
    routines = {}
    for layer in LAYERS:
        for source_file in sorted((ORIGINAL_SOURCE / layer).glob("*.c")):
            routines[source_file.stem] = {"layer": layer, "file": source_file}
    return routines


def strip_comments_and_literals(source_text):
    source_text = BLOCK_COMMENT.sub(" ", source_text)
    source_text = LINE_COMMENT.sub(" ", source_text)
    source_text = STRING_LITERAL.sub('""', source_text)
    return CHARACTER_LITERAL.sub("' '", source_text)


def read_routine_body(source_file):
    """The routine's code from its opening brace on, or None for a file that only declares."""
    code = strip_comments_and_literals(source_file.read_text(encoding=ORIGINAL_SOURCE_ENCODING))
    body_start = BODY_START.search(code)
    return code[body_start.start():] if body_start else None


def index_methods_by_name(routine_names):
    """Routines named Class_Method, by Method: how a C++ call `object->Method(` is resolved."""
    routines_by_method = {}
    for routine_name in routine_names:
        _class_name, separator, method_name = routine_name.partition("_")
        if separator:
            routines_by_method.setdefault(method_name, set()).add(routine_name)
    return routines_by_method


def find_dependencies(routine_name, body, routine_names, routines_by_method):
    named_directly = {name for name in IDENTIFIER.findall(body) if name in routine_names}
    called_as_methods = set()
    for method_name in METHOD_CALL.findall(body):
        called_as_methods |= routines_by_method.get(method_name, set())
    return sorted((named_directly | called_as_methods) - {routine_name})


def build_call_graph():
    routines = find_original_routines()
    routine_names = set(routines)
    routines_by_method = index_methods_by_name(routine_names)
    call_graph = {}
    for routine_name, routine in sorted(routines.items()):
        body = read_routine_body(routine["file"])
        call_graph[routine_name] = {
            "layer": routine["layer"],
            "has_body": body is not None,
            "depends_on": find_dependencies(routine_name, body or "", routine_names, routines_by_method),
        }
    return call_graph


def render_call_graph(call_graph):
    return json.dumps(call_graph, indent=1, sort_keys=True) + "\n"


def load_call_graph():
    if not CALL_GRAPH_FILE.exists():
        sys.exit(f"{CALL_GRAPH_FILE.name} is missing: run `port_plan.py build` first")
    return json.loads(CALL_GRAPH_FILE.read_text())


def rust_name_of(original_name):
    """The snake-case name a routine has in Rust: `ColonistIcon` is `colonist_icon`."""
    return WORD_START_INSIDE_NAME.sub("_", original_name).lower()


def find_ported_routines(call_graph):
    """Original routine names that rust/rules or rust/host implements as public functions."""
    rust_function_names = set()
    for rust_source in RUST_SOURCES:
        for rust_file in sorted(rust_source.rglob("*.rs")):
            rust_function_names.update(RUST_PUBLIC_FUNCTION.findall(rust_file.read_text()))
    return {name for name in call_graph if rust_name_of(name) in rust_function_names}


def find_ready_routines(call_graph, ported_routines):
    """Unported game routines whose game-layer dependencies are all ported, with their host calls."""
    ready_routines = {}
    for routine_name, routine in call_graph.items():
        if routine["layer"] != RULES_LAYER or not routine["has_body"] or routine_name in ported_routines:
            continue
        rules_dependencies = [name for name in routine["depends_on"] if call_graph[name]["layer"] == RULES_LAYER]
        if all(name in ported_routines for name in rules_dependencies):
            ready_routines[routine_name] = [
                name
                for name in routine["depends_on"]
                if call_graph[name]["layer"] != RULES_LAYER and name not in ported_routines
            ]
    return ready_routines


def count_dependents(call_graph):
    dependent_counts = dict.fromkeys(call_graph, 0)
    for routine in call_graph.values():
        for dependency in routine["depends_on"]:
            dependent_counts[dependency] += 1
    return dependent_counts


def build_command():
    CALL_GRAPH_FILE.write_text(render_call_graph(build_call_graph()))
    print(f"wrote {CALL_GRAPH_FILE.relative_to(REPOSITORY_ROOT)}")


def check_command():
    if not CALL_GRAPH_FILE.exists() or CALL_GRAPH_FILE.read_text() != render_call_graph(build_call_graph()):
        sys.exit(f"{CALL_GRAPH_FILE.name} is out of date: run `port_plan.py build` and commit the result")
    print(f"{CALL_GRAPH_FILE.name} is up to date")


def summary_command():
    call_graph = load_call_graph()
    ported_routines = find_ported_routines(call_graph)
    ready_routines = find_ready_routines(call_graph, ported_routines)
    for layer in LAYERS:
        layer_routines = [name for name, routine in call_graph.items() if routine["layer"] == layer]
        layer_ported = sum(1 for name in layer_routines if name in ported_routines)
        print(f"{layer:9} {len(layer_routines):5} routines, {layer_ported:5} ported")
    print(f"ported    {len(ported_routines):5}")
    print(f"ready     {len(ready_routines):5}  (game routines with nothing unported beneath them)")
    without_host_calls = sum(1 for host_calls in ready_routines.values() if not host_calls)
    print(f"  of which {without_host_calls} need nothing from the host layer")


def ready_command():
    """Ready routines, the ones most other routines wait on first."""
    call_graph = load_call_graph()
    ready_routines = find_ready_routines(call_graph, find_ported_routines(call_graph))
    dependent_counts = count_dependents(call_graph)
    most_needed_first = sorted(ready_routines, key=lambda name: (-dependent_counts[name], name))
    for routine_name in most_needed_first:
        host_calls = ready_routines[routine_name]
        host_note = f"  host: {', '.join(host_calls)}" if host_calls else ""
        print(f"{dependent_counts[routine_name]:4} wait on  {routine_name}{host_note}")


COMMANDS = {
    "build": build_command,
    "check": check_command,
    "summary": summary_command,
    "ready": ready_command,
}


def main(arguments):
    if len(arguments) != 1 or arguments[0] not in COMMANDS:
        sys.exit(f"usage: port_plan.py {{{'|'.join(COMMANDS)}}}")
    COMMANDS[arguments[0]]()


if __name__ == "__main__":
    main(sys.argv[1:])
