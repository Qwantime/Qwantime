use std::process::Command;

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_phosphor"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn terminal_restores_the_drawing() {
    let output = run(&[]);
    assert!(output.status.success());
    let art = String::from_utf8(output.stdout).unwrap();
    assert_eq!(art.lines().count(), 46);
    assert!(art.lines().all(|line| line.is_ascii() && line.len() <= 106));
    let middle = art.lines().nth(22).unwrap();
    assert!(!middle[..34].trim().is_empty());
    assert!(middle[34..68].trim().is_empty());
    assert!(!middle[68..].trim().is_empty());
}

#[test]
fn readme_uses_the_current_render() {
    let output = run(&["--svg"]);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        include_str!("../screen.svg")
    );
}

#[test]
fn unknown_options_do_not_generate_a_picture() {
    let output = run(&["--sv"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8(output.stderr).unwrap().contains("--svg"));
}

#[test]
fn both_grids_keep_the_ring_open() {
    let svg = include_str!("../screen.svg");
    for name in ["full", "compact"] {
        let (_, grid) = svg.split_once(&format!(r#"<g id="{name}""#)).unwrap();
        let (grid, _) = grid.split_once("</g>").unwrap();
        assert!(!grid.contains('@'));
        assert!(grid.contains("url(#metal)"));
        assert!(grid.contains(&"\u{a0}".repeat(24)));
    }
}

#[test]
fn extra_options_are_rejected_before_drawing() {
    let output = run(&["--svg", "unexpected"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}
