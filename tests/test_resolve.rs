mod common;
use common::*;

use assert_cmd::Command;
use assert_fs::prelude::*;
use predicates::prelude::*;

/// `plainlist resolve --library Music1 desert_vibes.plainlist`
#[test]
fn resolve_single_file() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;

    dir.child("desert_vibes.plainlist")
        .write_file(&fixtures.plainlist("desert_vibes.plainlist"))?;

    let expected = fixtures.read_m3u_absolute("desert_vibes.m3u")?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("resolve");
    c.arg("--library").arg(fixtures.library("Music1"));
    c.arg("desert_vibes.plainlist");
    c.assert().success();

    dir.child("desert_vibes.m3u")
        .assert(predicate::str::diff(expected));

    dir.close()?;
    Ok(())
}

/// `plainlist resolve --library Music1 -o vibes.m3u desert_vibes.plainlist`
#[test]
fn resolve_single_file_output_name() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    dir.child("desert_vibes.plainlist")
        .write_file(&fixtures.plainlist("desert_vibes.plainlist"))?;

    let expected = fixtures.read_m3u_absolute("desert_vibes.m3u")?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("resolve");
    c.arg("--library").arg(fixtures.library("Music1"));
    c.arg("-o").arg("vibes.m3u");
    c.arg("desert_vibes.plainlist");
    c.assert().success();

    dir.child("vibes.m3u")
        .assert(predicate::str::diff(expected));

    dir.close()?;
    Ok(())
}
