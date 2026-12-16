use std::path::{Path, PathBuf};

use assert_cmd::Command;
use assert_fs::prelude::*;
use predicates::prelude::*;

fn library_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/Music1")
}

fn plainlist_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plainlists")
}

fn m3u_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/m3u")
}

/// read m3u file and convert to absolute paths
///
/// The m3u fixtures contain relative paths '{library_dir}/...'.
/// This function converts to absolute paths by adding the prefix
/// '{CARGO_MANIFEST_DIR}/tests/fixtures'.
fn read_m3u_absolute(m3u_path: &Path) -> anyhow::Result<String> {
    let content = std::fs::read_to_string(m3u_path)?;
    let prefix = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let tracks: Vec<PathBuf> = content.lines().map(|l| prefix.join(Path::new(l))).collect();
    let tracks: Vec<&str> = tracks.iter().map(|p| p.to_str().unwrap()).collect();
    // add '\n' after each line
    Ok(format!("{}\n", tracks.join("\n")))
}

#[test]
fn resolve_single_file() -> anyhow::Result<()> {
    let dir = assert_fs::TempDir::new()?;
    let plainlist = dir.child("desert_vibes.plainlist");
    plainlist.write_file(&plainlist_dir().join("desert_vibes.plainlist"))?;

    let expected = read_m3u_absolute(&m3u_dir().join("desert_vibes.m3u"))?;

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

    dir.child("desert_vibes.m3u")
        .assert(predicate::path::exists());
    dir.child("desert_vibes.m3u")
        .assert(predicate::str::diff(expected));

    dir.close()?;
    Ok(())
}
