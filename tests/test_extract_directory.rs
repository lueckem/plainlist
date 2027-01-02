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

/// `plainlist extract plainlists`
#[test]
fn extract_dir_all() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    let plainlists = dir.child("plainlists");
    plainlists.create_dir_all()?;
    plainlists
        .child("desert_vibes.m3u")
        .write_str(&fixtures.read_m3u_absolute("desert_vibes")?)?;
    plainlists
        .child("believin.jspf")
        .write_file(&fixtures.jspf("believin"))?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("extract");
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

/// `plainlist extract plainlists`
#[test]
fn extract_dir_err_does_not_exist() -> anyhow::Result<()> {
    let (dir, _) = setup_test()?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("extract");
    c.arg("plainlists");
    c.assert().failure();

    dir.close()?;
    Ok(())
}

/// `plainlist extract --from m3u -o plainlists playlists`
#[test]
fn extract_dir_m3u_output() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    let playlists = dir.child("playlists");
    playlists.create_dir_all()?;
    playlists
        .child("desert_vibes.m3u")
        .write_str(&fixtures.read_m3u_absolute("desert_vibes")?)?;
    playlists
        .child("believin.m3u")
        .write_str(&fixtures.read_m3u_absolute("believin")?)?;
    let plainlists = dir.child("plainlists");
    plainlists.create_dir_all()?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("extract");
    c.arg("--from").arg("m3u");
    c.arg("-o").arg("plainlists");
    c.arg("playlists");
    c.assert().success();

    assert_eq!(plainlists.read_dir()?.count(), 2);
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

/// `plainlist extract --from m3u -o plainlists playlists`
#[test]
fn extract_dir_m3u_output_create_dir() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    let playlists = dir.child("playlists");
    playlists.create_dir_all()?;
    playlists
        .child("desert_vibes.m3u")
        .write_str(&fixtures.read_m3u_absolute("desert_vibes")?)?;
    playlists
        .child("believin.m3u")
        .write_str(&fixtures.read_m3u_absolute("believin")?)?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("extract");
    c.arg("--from").arg("m3u");
    c.arg("-o").arg("plainlists");
    c.arg("playlists");
    c.assert().success();

    let plainlists = dir.child("plainlists");
    assert_eq!(plainlists.read_dir()?.count(), 2);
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

/// `plainlist extract -o plainlists playlists`
#[test]
fn extract_dir_all_output() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    let playlists = dir.child("playlists");
    playlists.create_dir_all()?;
    playlists
        .child("desert_vibes.m3u")
        .write_str(&fixtures.read_m3u_absolute("desert_vibes")?)?;
    playlists
        .child("believin.jspf")
        .write_file(&fixtures.jspf("believin"))?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("extract");
    c.arg("-o").arg("plainlists");
    c.arg("playlists");
    c.assert().success();

    let plainlists = dir.child("plainlists");
    assert_eq!(plainlists.read_dir()?.count(), 2);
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
