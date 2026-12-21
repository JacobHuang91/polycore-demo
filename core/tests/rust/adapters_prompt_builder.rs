//! Runs core/tests/fixtures/adapters/prompt_builder.json against the Rust core.

mod fixture;

use tac_core::adapters::prompt_builder::{build, compose, parse_input};

#[test]
fn fixtures() {
    for case in fixture::load("adapters/prompt_builder.json") {
        let input = parse_input(&case["input"].to_string()).expect("input parses");
        let name = &case["name"];
        match case["fn"].as_str().unwrap() {
            "build" => assert_eq!(
                build(&input).as_deref(),
                case["expected"].as_str(),
                "{name}"
            ),
            "compose" => assert_eq!(
                compose(fixture::opt_str(&case["system_prompt"]), &input),
                case["expected"].as_str().unwrap(),
                "{name}"
            ),
            other => panic!("unknown fn {other}"),
        }
    }
}
