mod common;
use common::*;

use assert_cmd::Command;
use assert_fs::prelude::*;
use predicates::prelude::*;

/// `plainlist extract --from m3u plainlists`
#[test]
fn extract_dir_m3u_1() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    let plainlists = dir.child("plainlists");
    plainlists.create_dir_all()?;
    plainlists
        .child("desert_vibes.m3u")
        .write_str(&fixtures.read_m3u_absolute("desert_vibes")?)?;
    plainlists
        .child("believin.m3u")
        .write_str(&fixtures.read_m3u_absolute("believin")?)?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("extract");
    c.arg("--from").arg("m3u");
    c.arg("plainlists");
    c.assert().success();

    assert_eq!(plainlists.read_dir()?.count(), 4);
    plainlists
        .child("desert_vibes.plainlist")
        .assert(predicate::path::eq_file(
            fixtures.plainlist("desert_vibes_standard"),
        ));
    plainlists
        .child("believin.plainlist")
        .assert(predicate::path::eq_file(
            fixtures.plainlist("believin_standard"),
        ));

    dir.close()?;
    Ok(())
}

/// `plainlist extract --from m3u plainlists`
#[test]
fn extract_dir_m3u_2() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    let plainlists = dir.child("plainlists");
    plainlists.create_dir_all()?;
    plainlists
        .child("desert_vibes.m3u")
        .write_str(&fixtures.read_m3u_absolute("desert_vibes")?)?;
    // should be ignored
    plainlists
        .child("believin.jspf")
        .write_file(&fixtures.jspf("believin"))?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("extract");
    c.arg("--from").arg("m3u");
    c.arg("plainlists");
    c.assert().success();

    assert_eq!(plainlists.read_dir()?.count(), 3);
    plainlists
        .child("desert_vibes.plainlist")
        .assert(predicate::path::eq_file(
            fixtures.plainlist("desert_vibes_standard"),
        ));

    dir.close()?;
    Ok(())
}

/// `plainlist extract --from jspf plainlists`
#[test]
fn extract_dir_jspf() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    let plainlists = dir.child("plainlists");
    plainlists.create_dir_all()?;
    plainlists
        .child("desert_vibes.jspf")
        .write_file(&fixtures.jspf("desert_vibes"))?;
    plainlists
        .child("believin.jspf")
        .write_file(&fixtures.jspf("believin"))?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("extract");
    c.arg("--from").arg("jspf");
    c.arg("plainlists");
    c.assert().success();

    assert_eq!(plainlists.read_dir()?.count(), 4);
    plainlists
        .child("desert_vibes.plainlist")
        .assert(predicate::path::eq_file(
            fixtures.plainlist("desert_vibes_standard"),
        ));
    plainlists
        .child("believin.plainlist")
        .assert(predicate::path::eq_file(
            fixtures.plainlist("believin_standard"),
        ));

    dir.close()?;
    Ok(())
}

/// `plainlist extract --from jspf plainlists`
#[test]
fn extract_dir_jspf_empty() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    let plainlists = dir.child("plainlists");
    plainlists.create_dir_all()?;
    // should be ignored
    plainlists
        .child("desert_vibes.m3u")
        .write_str(&fixtures.read_m3u_absolute("desert_vibes")?)?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("extract");
    c.arg("--from").arg("jspf");
    c.arg("plainlists");
    c.assert().success();

    assert_eq!(plainlists.read_dir()?.count(), 1);

    dir.close()?;
    Ok(())
}
