use std::{env, path::PathBuf, process::Command};

fn main() {
    let dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed=src/core");
    println!("cargo:rerun-if-changed=package.blood");
    assert!(
        Command::new("blood")
            .args(["build", "vault", "--emit", "staticlib", "--emit-header"])
            .arg(dir.join("vault.h"))
            .arg("-o")
            .arg(dir.join("libvault_core.a"))
            .status()
            .expect("Install Blood")
            .success()
    );
    println!("cargo:rustc-link-search=native={}", dir.display());
    println!("cargo:rustc-link-lib=static=vault_core");
}
