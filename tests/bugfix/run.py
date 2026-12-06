#!/usr/bin/env python3
"""The bug-fix test: the routines the port fixes, run with the fixes and without.

    python3 tests/bugfix/run.py       # exits 0 when both runs pass

Compiles tests/bugfix/test_bugfix.c with the game's own source for the routines under test,
as a 32-bit program of the machine's own compiler ($CC, default cc; it needs -m32 support),
and runs it twice: as built, and with PORT_ORIGINAL_BUGS=1, where every scenario must show the
1995 behaviour. It needs no game files, no Windows toolchain and no Wine.
"""
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
OUT = os.path.join(ROOT, "build", "bugfix")
UNDER_TEST = ["make_fake_unit", "make_fake_type", "blow_fake_unit", "set_owner", "put_down_unit",
              "pick_up_unit", "delete_unit", "use_tools", "get_defense", "get_combat",
              "perform_orders_route", "in_port"]


def main():
    os.makedirs(OUT, exist_ok=True)
    sources = [os.path.join(ROOT, "tests", "bugfix", "test_bugfix.c"),
               os.path.join(ROOT, "src", "host", "bugfix.c")]
    sources += [os.path.join(ROOT, "src", "game", name + ".c") for name in UNDER_TEST]
    exe = os.path.join(OUT, "test_bugfix")
    subprocess.run([os.environ.get("CC", "cc"), "-m32", "-std=gnu99", "-O0", "-w",
                    "-D__stdcall=", "-D__cdecl=",    # the header's Windows calling conventions
                    "-I", os.path.join(ROOT, "include", "gen"), "-I", os.path.join(ROOT, "include")]
                   + sources + ["-o", exe], check=True)
    bad = 0
    for original in ("", "1"):
        env = dict(os.environ)
        env.pop("PORT_ORIGINAL_BUGS", None)
        if original:
            env["PORT_ORIGINAL_BUGS"] = original
        bad += subprocess.run([exe], env=env).returncode != 0
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
