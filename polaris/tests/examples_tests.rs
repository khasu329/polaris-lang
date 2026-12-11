// Integration tests for the shipped .pol programs:
// `sample.pol` (README Quick Start) and the programs under `examples/`
// (README sections 3-8). These tests keep the README's documented
// examples honest: if an example's behavior drifts from what the
// README states, a test here fails.

use polaris::{run_source, run_source_with_modules};
use std::fs;
use std::path::PathBuf;

fn read_program(rel_path: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel_path);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {}: {}", path.display(), e))
}

fn run_example(rel_path: &str) -> String {
    let src = read_program(rel_path);
    run_source(&src, "").unwrap_or_else(|e| panic!("{} failed to run:\n{}", rel_path, e))
}

#[test]
fn sample_pol_sorts_input() {
    // README section 1: printf "5 5 3 1 4 2\n" | cargo run -- sample.pol
    let src = read_program("sample.pol");
    let out = run_source(&src, "5 5 3 1 4 2").unwrap();
    assert_eq!(out.trim(), "1 2 3 4 5");
}

#[test]
fn example_control_flow() {
    // README section 3: for-loop sum is 8; while loop prints 0..4.
    let out = run_example("examples/control_flow.pol");
    assert_eq!(out.trim(), "8\n0\n1\n2\n3\n4");
}

#[test]
fn example_dynamic_arrays() {
    // README section 4: len after pop is 3; pushed row prints 1 2 3 4.
    let out = run_example("examples/dynamic_arrays.pol");
    assert_eq!(out.trim(), "3\n1 2 3 4");
}

#[test]
fn example_slice_views() {
    // README section 4: writing through a slice view updates the row.
    let out = run_example("examples/slice_views.pol");
    assert_eq!(out.trim(), "10 200 30 40\n200 30 40");
}

#[test]
fn example_references() {
    // README section 5: add_ten writes through &int; &arr[1] alias works.
    let out = run_example("examples/references.pol");
    assert_eq!(out.trim(), "15\n1 99 3");
}

#[test]
fn example_classes() {
    // README section 6: inc returns 15; drop runs at scope exit.
    let out = run_example("examples/classes.pol");
    assert_eq!(out.trim(), "15\nCounter dropped at 15");
}

#[test]
fn example_generics() {
    // README section 7: swap (inferred + explicit) and Box<T>.
    let out = run_example("examples/generics.pol");
    assert_eq!(out.trim(), "1 2 42 polaris");
}

#[test]
fn example_modules() {
    // README section 8: import math; double(3) is 6 and SCALE is 2.
    let main_src = read_program("examples/modules/main.pol");
    let math_src = read_program("examples/modules/math.pol");
    let out = run_source_with_modules(&main_src, "", vec![("math.pol", &math_src)]).unwrap();
    assert_eq!(out.trim(), "6 2");
}
