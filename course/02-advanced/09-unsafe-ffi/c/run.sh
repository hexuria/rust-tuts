#!/bin/sh
# Builds and runs the two C interop demos of the unsafe/FFI lesson (sections 6 and 7).
# Needs a C compiler (`cc`) and `ar`. Build output goes to a temporary directory.
# Usage, from anywhere: sh course/02-advanced/09-unsafe-ffi/c/run.sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
out=$(mktemp -d "${TMPDIR:-/tmp}/unsafe-ffi.XXXXXX")
trap 'rm -rf "$out"' EXIT
cd "$out"

echo "== Section 6: Rust calls C (geom.c as a static library)"
cc -c -O2 "$here/geom.c" -o geom.o
ar rcs libgeom.a geom.o
rustc --edition 2024 -L . -o s6_link "$here/s6_link.rs"
./s6_link

echo "== Section 7: C calls Rust (the counter library as a static library)"
# The example file also has a Rust `main` for `cargo run`; in a static library
# it is just an unused function, hence -A dead_code.
rustc --edition 2024 --crate-type staticlib --crate-name counter -O -A dead_code \
    -o libcounter.a "$here/../examples/s07_counter_ffi.rs"
cc "$here/s7_counter_main.c" -L. -lcounter -o counter_c
./counter_c
