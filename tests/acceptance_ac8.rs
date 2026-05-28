// ALLOW-BLOCK: test files use unwrap()/[..] freely; src/ stays strict.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing, clippy::missing_panics_doc, clippy::missing_docs_in_private_items, clippy::doc_markdown, clippy::missing_const_for_fn, clippy::print_stderr)]

//! AC8: `install.sh` is idempotent. Running it twice produces
//! identical `~/.config/systemd/user/` contents and the second run
//! exits 0. Tested in a sandboxed $HOME.

mod common;

use std::path::PathBuf;
use std::process::Command;

fn install_sh() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("install.sh")
}

#[test]
fn ac8_install_sh_is_idempotent() {
    let work = common::tmp_dir("ac8");
    let home = work.join("home");
    std::fs::create_dir_all(&home).unwrap();

    let run_one = || {
        Command::new("bash")
            .arg(install_sh())
            .arg("--no-enable")
            .env("HOME", &home)
            .env_remove("XDG_CONFIG_HOME")
            .output()
            .unwrap()
    };

    let first = run_one();
    assert!(first.status.success(), "first install exit code {:?}; stderr={}",
        first.status.code(), String::from_utf8_lossy(&first.stderr));

    let dest = home.join(".config/systemd/user");
    let svc1 = std::fs::read(dest.join("daily-receipt.service")).unwrap();
    let tmr1 = std::fs::read(dest.join("daily-receipt.timer")).unwrap();

    let second = run_one();
    assert!(second.status.success(), "second install exit code {:?}; stderr={}",
        second.status.code(), String::from_utf8_lossy(&second.stderr));

    let svc2 = std::fs::read(dest.join("daily-receipt.service")).unwrap();
    let tmr2 = std::fs::read(dest.join("daily-receipt.timer")).unwrap();

    assert_eq!(svc1, svc2, "service file changed between runs");
    assert_eq!(tmr1, tmr2, "timer file changed between runs");
}
