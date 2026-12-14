use std::process::Command;

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_enigma-demo"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn encrypt_and_decrypt_from_cli() {
    let result = run(&["encrypt", "--text", "hello world"]);
    assert!(result.status.success());
    assert_eq!(String::from_utf8(result.stdout).unwrap(), "ILBDAAMTAZ\n");
    let result = run(&["encrypt", "--text", "ILBDAAMTAZ"]);
    assert!(result.status.success());
    assert_eq!(String::from_utf8(result.stdout).unwrap(), "HELLOWORLD\n");
}

#[test]
fn cli_errors_are_actionable() {
    for (args, expected) in [
        (vec!["encrypt"], "--text is required"),
        (vec!["encrypt", "--text"], "Missing value"),
        (
            vec!["encrypt", "--text", "HI", "--text", "BYE"],
            "Duplicate option",
        ),
        (vec!["crack", "--rotors", "I-II-III"], "Unknown option"),
        (vec!["demo", "--threads", "0"], "between 1 and 60"),
        (vec!["demo", "--text", "HELLOWORLD"], "crib must match"),
        (vec!["bench", "--runs", "0"], "between 1 and 1000"),
        (
            vec!["crack", "--text", "ABC", "--crib", "A"],
            "cannot encrypt a letter as itself",
        ),
    ] {
        let result = run(&args);
        assert!(!result.status.success(), "{args:?}");
        assert!(
            String::from_utf8_lossy(&result.stderr).contains(expected),
            "{args:?}: {:?}",
            result.stderr
        );
    }
}

#[test]
fn demo_and_csv_benchmark_verify_recovery() {
    let result = run(&["demo", "--threads", "2"]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let text = String::from_utf8(result.stdout).unwrap();
    assert!(text.contains("1054560 candidates"));
    assert!(text.contains("V-II-IV"));
    assert!(text.contains("MCK"));
    assert!(text.contains("Recovered the entire original message"));
    let result = run(&["bench", "--threads", "2", "--runs", "2", "--csv"]);
    assert!(result.status.success());
    let text = String::from_utf8(result.stdout).unwrap();
    assert_eq!(text.lines().count(), 3);
    assert!(text.starts_with("cpu,profile,threads,run,candidates,elapsed_ms,matches\n"));
}
