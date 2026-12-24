mod common;
use common::*;

use assert_cmd::Command;
use assert_fs::prelude::*;
use predicates::prelude::*;

/// `plainlist extract --from m3u desert_vibes.m3u`
#[test]
fn extract_m3u_file_1() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    dir.child("desert_vibes.m3u")
        .write_str(&fixtures.read_m3u_absolute("desert_vibes")?)?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("extract");
    c.arg("--from").arg("m3u");
    c.arg("desert_vibes.m3u");
    c.assert().success();

    dir.child("desert_vibes.plainlist")
        .assert(predicate::path::eq_file(
            fixtures.plainlist("desert_vibes_standard"),
        ));

    dir.close()?;
    Ok(())
}

/// `plainlist extract --from m3u playlists/desert_vibes.m3u`
#[test]
fn extract_m3u_file_2() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    let playlists_dir = dir.child("playlists");
    playlists_dir.create_dir_all()?;
    playlists_dir
        .child("desert_vibes.m3u")
        .write_str(&fixtures.read_m3u_absolute("desert_vibes")?)?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("extract");
    c.arg("--from").arg("m3u");
    c.arg("playlists/desert_vibes.m3u");
    c.assert().success();

    playlists_dir
        .child("desert_vibes.plainlist")
        .assert(predicate::path::eq_file(
            fixtures.plainlist("desert_vibes_standard"),
        ));

    dir.close()?;
    Ok(())
}

/// `plainlist extract desert_vibes.m3u`
#[test]
fn extract_m3u_file_autodetect_1() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    dir.child("desert_vibes.m3u")
        .write_str(&fixtures.read_m3u_absolute("desert_vibes")?)?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("extract");
    c.arg("desert_vibes.m3u");
    c.assert().success();

    dir.child("desert_vibes.plainlist")
        .assert(predicate::path::eq_file(
            fixtures.plainlist("desert_vibes_standard"),
        ));

    dir.close()?;
    Ok(())
}

/// `plainlist extract desert_vibes.m3u8`
#[test]
fn extract_m3u_file_autodetect_2() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    dir.child("desert_vibes.m3u8")
        .write_str(&fixtures.read_m3u_absolute("desert_vibes")?)?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("extract");
    c.arg("desert_vibes.m3u8");
    c.assert().success();

    dir.child("desert_vibes.plainlist")
        .assert(predicate::path::eq_file(
            fixtures.plainlist("desert_vibes_standard"),
        ));

    dir.close()?;
    Ok(())
}

/// `plainlist extract --from m3u desert_vibes.txt`
#[test]
fn extract_m3u_file_err_input_file_ext() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    dir.child("desert_vibes.txt")
        .write_str(&fixtures.read_m3u_absolute("desert_vibes")?)?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("extract");
    c.arg("--from").arg("m3u");
    c.arg("desert_vibes.txt");
    c.assert().failure();

    dir.close()?;
    Ok(())
}

/// `plainlist extract -o vibes.plainlist desert_vibes.m3u`
#[test]
fn extract_m3u_file_output_file_1() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    dir.child("desert_vibes.m3u")
        .write_str(&fixtures.read_m3u_absolute("desert_vibes")?)?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("extract");
    c.arg("-o").arg("vibes.plainlist");
    c.arg("desert_vibes.m3u");
    c.assert().success();

    dir.child("vibes.plainlist")
        .assert(predicate::path::eq_file(
            fixtures.plainlist("desert_vibes_standard"),
        ));

    dir.close()?;
    Ok(())
}

/// `plainlist extract -o plainlists/vibes.plainlist desert_vibes.m3u`
#[test]
fn extract_m3u_file_output_file_2() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    dir.child("desert_vibes.m3u")
        .write_str(&fixtures.read_m3u_absolute("desert_vibes")?)?;
    let plainlists_dir = dir.child("plainlists");
    plainlists_dir.create_dir_all()?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("extract");
    c.arg("-o").arg("plainlists/vibes.plainlist");
    c.arg("desert_vibes.m3u");
    c.assert().success();

    plainlists_dir
        .child("vibes.plainlist")
        .assert(predicate::path::eq_file(
            fixtures.plainlist("desert_vibes_standard"),
        ));

    dir.close()?;
    Ok(())
}

/// `plainlist extract -o vibes.plainlist desert_vibes.m3u8`
#[test]
fn extract_m3u_file_output_file_3() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    dir.child("desert_vibes.m3u8")
        .write_str(&fixtures.read_m3u_absolute("desert_vibes")?)?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("extract");
    c.arg("-o").arg("vibes.plainlist");
    c.arg("desert_vibes.m3u8");
    c.assert().success();

    dir.child("vibes.plainlist")
        .assert(predicate::path::eq_file(
            fixtures.plainlist("desert_vibes_standard"),
        ));

    dir.close()?;
    Ok(())
}

/// `plainlist extract -o vibes.txt desert_vibes.m3u`
#[test]
fn extract_m3u_file_output_file_err_file_ext() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    dir.child("desert_vibes.m3u")
        .write_str(&fixtures.read_m3u_absolute("desert_vibes")?)?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("extract");
    c.arg("-o").arg("vibes.txt");
    c.arg("desert_vibes.m3u");
    c.assert().failure();

    dir.close()?;
    Ok(())
}

/// `plainlist extract -o plainlists/vibes.plainlist desert_vibes.m3u`
#[test]
fn extract_m3u_file_output_file_err_dir_not_exist() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    dir.child("desert_vibes.m3u")
        .write_str(&fixtures.read_m3u_absolute("desert_vibes")?)?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("extract");
    c.arg("-o").arg("plainlists/vibes.plainlist");
    c.arg("desert_vibes.m3u");
    c.assert().failure();

    dir.close()?;
    Ok(())
}

/// `plainlist extract -o plainlists desert_vibes.m3u`
#[test]
fn extract_m3u_file_output_dir() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    dir.child("desert_vibes.m3u")
        .write_str(&fixtures.read_m3u_absolute("desert_vibes")?)?;
    let plainlists_dir = dir.child("plainlists");
    plainlists_dir.create_dir_all()?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("extract");
    c.arg("-o").arg("plainlists");
    c.arg("desert_vibes.m3u");
    c.assert().success();

    plainlists_dir
        .child("desert_vibes.plainlist")
        .assert(predicate::path::eq_file(
            fixtures.plainlist("desert_vibes_standard"),
        ));

    dir.close()?;
    Ok(())
}

/// `plainlist extract -o plainlists desert_vibes.m3u`
#[test]
fn extract_m3u_file_output_dir_err_dir_not_exist() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    dir.child("desert_vibes.m3u")
        .write_str(&fixtures.read_m3u_absolute("desert_vibes")?)?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("extract");
    c.arg("-o").arg("plainlists");
    c.arg("desert_vibes.m3u");
    c.assert().failure();

    dir.close()?;
    Ok(())
}

// TODO: test extract dir
