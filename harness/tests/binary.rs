//! What the binary prints and returns, through `harness::execute`.

mod support;

use harness::GameChart;
use harness::exit;

use support::holders;

/// Runs `execute` with six holders; returns the code, stdout and stderr.
fn execute(args: &[&str]) -> (u8, String, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = harness::execute::<GameChart, _, _, _, _>(args.iter().copied(), holders, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).expect("utf-8"),
        String::from_utf8(err).expect("utf-8"),
    )
}

#[test]
fn help_prints_the_usage() {
    let (code, out, err) = execute(&["--help"]);
    assert_eq!(code, exit::OK);
    assert!(out.starts_with("usage: rustdoit-harness"));
    assert!(err.is_empty());
}

#[test]
fn a_bad_command_line_plays_nothing() {
    let (code, out, err) = execute(&["--rounds", "many"]);
    assert_eq!(code, exit::BAD_COMMAND_LINE);
    assert!(out.is_empty());
    assert!(err.contains("invalid value `many` for `--rounds`"));
    assert!(err.contains("usage:"));
}

#[test]
fn a_world_that_cannot_be_generated_is_reported() {
    let (code, out, err) = execute(&["--radius", "2"]);
    assert_eq!(code, exit::START_FAILED);
    assert!(out.is_empty());
    assert!(err.contains("generation failed"), "stderr: {err}");
}

#[test]
fn a_game_prints_its_outcome() {
    let (code, out, err) = execute(&["--rounds", "3", "--deadline", "100", "--seed", "7"]);
    assert_eq!(code, exit::OK, "stderr: {err}");
    assert!(out.starts_with("Some(RoundCap"), "stdout: {out}");
}
