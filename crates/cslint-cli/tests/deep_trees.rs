//! Generated code can nest far deeper than anything written by hand.
use std::process::Command;

#[test]
fn long_call_chains_do_not_exhaust_the_stack() {
    let dir = std::env::temp_dir().join(format!("cslint-deep-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("Chain.cs");
    let chain = ".Add()\n".repeat(5000);
    std::fs::write(&file, format!("class C {{ C Add() => this; C M() {{ return this{chain}; }} }}\n")).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_csharp-lint")).arg(&file).output().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(output.status.code().is_some_and(|c| c == 0 || c == 1), "{}", String::from_utf8_lossy(&output.stderr));
}
