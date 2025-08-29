use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=Nargo.toml");
    println!("cargo:rerun-if-changed=src/main.nr");

    let status = Command::new("nargo")
        .arg("compile")
        .status()
        .expect("Failed to run nargo compile");

    if !status.success() {
        panic!("nargo compile failed");
    }
}
