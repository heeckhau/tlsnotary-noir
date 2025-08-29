use std::process::Command;

fn main() {
    let status = Command::new("nargo")
        .arg("compile")
        .status()
        .expect("Failed to run nargo compile");

    if !status.success() {
        panic!("nargo compile failed");
    }
}
