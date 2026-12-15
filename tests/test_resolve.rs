use std::path::{Path, PathBuf};

use assert_cmd::Command;
use assert_fs::prelude::*;

fn library_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/Music1")
}

fn plainlist_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plainlists")
}

fn m3u_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/m3u")
}

#[test]
fn resolve_single_file() -> anyhow::Result<()> {
    let dir = assert_fs::TempDir::new()?;
    let plainlist = dir.child("desert_vibes.plainlist");
    plainlist.write_file(&plainlist_dir().join("desert_vibes.plainlist"))?;

    Command::cargo_bin("plainlist")?
        .current_dir(dir.path())
        .args([
            "resolve",
            "--library",
            library_dir().to_str().unwrap(),
            "desert_vibes.plainlist",
        ])
        .assert()
        .success();

    let resolved = std::fs::read_to_string(dir.child("desert_vibes.m3u"))?;
    let resolved: Vec<&str> = resolved.lines().collect();

    let expected = std::fs::read_to_string(&m3u_dir().join("desert_vibes.m3u"))?;
    let expected: Vec<&str> = expected.lines().collect();

    assert_eq!(resolved.len(), expected.len(), "different number of lines");

    for (&l_res, l_exp) in resolved.iter().zip(expected) {
        let p_exp = library_dir().join(Path::new(l_exp));
        let l_exp = p_exp.to_str().unwrap();
        assert_eq!(l_res, l_exp);
    }

    dir.close()?;
    Ok(())
}
