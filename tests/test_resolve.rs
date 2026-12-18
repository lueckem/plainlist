mod common;
use common::*;

use assert_cmd::Command;
use assert_fs::prelude::*;
use predicates::prelude::*;

/// `plainlist resolve --library Music1 desert_vibes.plainlist`
#[test]
fn resolve_file_1() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    dir.child("desert_vibes.plainlist")
        .write_file(&fixtures.plainlist("desert_vibes.plainlist"))?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("resolve");
    c.arg("--library").arg(fixtures.library("Music1"));
    c.arg("desert_vibes.plainlist");
    c.assert().success();

    dir.child("desert_vibes.m3u").assert(predicate::str::diff(
        fixtures.read_m3u_absolute("desert_vibes.m3u")?,
    ));

    dir.close()?;
    Ok(())
}

/// `plainlist resolve --library Music1 playlists/desert_vibes.plainlist`
#[test]
fn resolve_file_2() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    let playlists_dir = dir.child("playlists");
    playlists_dir.create_dir_all()?;
    playlists_dir
        .child("desert_vibes.plainlist")
        .write_file(&fixtures.plainlist("desert_vibes.plainlist"))?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("resolve");
    c.arg("--library").arg(fixtures.library("Music1"));
    c.arg("playlists/desert_vibes.plainlist");
    c.assert().success();

    playlists_dir
        .child("desert_vibes.m3u")
        .assert(predicate::str::diff(
            fixtures.read_m3u_absolute("desert_vibes.m3u")?,
        ));

    dir.close()?;
    Ok(())
}

/// `plainlist resolve --library Music1 desert_vibes.txt`
#[test]
fn resolve_file_err_input_file_ext() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    dir.child("desert_vibes.txt")
        .write_file(&fixtures.plainlist("desert_vibes.plainlist"))?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("resolve");
    c.arg("--library").arg(fixtures.library("Music1"));
    c.arg("desert_vibes.txt");
    c.assert().failure();

    dir.close()?;
    Ok(())
}

/// `plainlist resolve --library Music1 -o vibes.m3u desert_vibes.plainlist`
#[test]
fn resolve_file_output_file_1() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    dir.child("desert_vibes.plainlist")
        .write_file(&fixtures.plainlist("desert_vibes.plainlist"))?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("resolve");
    c.arg("--library").arg(fixtures.library("Music1"));
    c.arg("-o").arg("vibes.m3u");
    c.arg("desert_vibes.plainlist");
    c.assert().success();

    dir.child("vibes.m3u").assert(predicate::str::diff(
        fixtures.read_m3u_absolute("desert_vibes.m3u")?,
    ));

    dir.close()?;
    Ok(())
}

/// `plainlist resolve --library Music1 -o playlists/vibes.m3u desert_vibes.plainlist`
#[test]
fn resolve_file_output_file_2() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    dir.child("desert_vibes.plainlist")
        .write_file(&fixtures.plainlist("desert_vibes.plainlist"))?;
    let playlists_dir = dir.child("playlists");
    playlists_dir.create_dir_all()?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("resolve");
    c.arg("--library").arg(fixtures.library("Music1"));
    c.arg("-o").arg("playlists/vibes.m3u");
    c.arg("desert_vibes.plainlist");
    c.assert().success();

    playlists_dir
        .child("vibes.m3u")
        .assert(predicate::str::diff(
            fixtures.read_m3u_absolute("desert_vibes.m3u")?,
        ));

    dir.close()?;
    Ok(())
}

/// `plainlist resolve --library Music1 -o vibes.txt desert_vibes.plainlist`
#[test]
fn resolve_file_output_file_err_file_ext() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    dir.child("desert_vibes.plainlist")
        .write_file(&fixtures.plainlist("desert_vibes.plainlist"))?;

    // wrong output file extension
    // -> errors
    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("resolve");
    c.arg("--library").arg(fixtures.library("Music1"));
    c.arg("-o").arg("vibes.txt");
    c.arg("desert_vibes.plainlist");
    c.assert().failure();

    dir.close()?;
    Ok(())
}

/// `plainlist resolve --library Music1 -o playlists/vibes.m3u desert_vibes.plainlist`
#[test]
fn resolve_file_output_file_err_dir_not_exist() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    dir.child("desert_vibes.plainlist")
        .write_file(&fixtures.plainlist("desert_vibes.plainlist"))?;

    // the directory `playlists` does not exists
    // -> errors
    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("resolve");
    c.arg("--library").arg(fixtures.library("Music1"));
    c.arg("-o").arg("playlists/vibes.m3u");
    c.arg("desert_vibes.plainlist");
    c.assert().failure();

    dir.close()?;
    Ok(())
}

/// `plainlist resolve --library Music1 -o playlists desert_vibes.plainlist`
#[test]
fn resolve_file_output_dir() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    dir.child("desert_vibes.plainlist")
        .write_file(&fixtures.plainlist("desert_vibes.plainlist"))?;
    let playlists_dir = dir.child("playlists");
    playlists_dir.create_dir_all()?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("resolve");
    c.arg("--library").arg(fixtures.library("Music1"));
    c.arg("-o").arg("playlists");
    c.arg("desert_vibes.plainlist");
    c.assert().success();

    playlists_dir
        .child("desert_vibes.m3u")
        .assert(predicate::str::diff(
            fixtures.read_m3u_absolute("desert_vibes.m3u")?,
        ));

    dir.close()?;
    Ok(())
}

/// `plainlist resolve --library Music1 -o playlists desert_vibes.plainlist`
#[test]
fn resolve_file_output_dir_err_dir_not_exist() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    dir.child("desert_vibes.plainlist")
        .write_file(&fixtures.plainlist("desert_vibes.plainlist"))?;

    // the directory `playlists` does not exists
    // -> errors
    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("resolve");
    c.arg("--library").arg(fixtures.library("Music1"));
    c.arg("-o").arg("playlists");
    c.arg("desert_vibes.plainlist");
    c.assert().failure();

    dir.close()?;
    Ok(())
}

/// `plainlist resolve --library Music1 plainlists/`
#[test]
fn resolve_dir_1() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;

    let input_dir = dir.child("plainlists");
    input_dir.create_dir_all()?;

    input_dir
        .child("desert_vibes.plainlist")
        .write_file(&fixtures.plainlist("desert_vibes.plainlist"))?;
    input_dir
        .child("believin.plainlist")
        .write_file(&fixtures.plainlist("believin.plainlist"))?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("resolve");
    c.arg("--library").arg(fixtures.library("Music1"));
    c.arg("plainlists");
    c.assert().success();

    input_dir
        .child("desert_vibes.m3u")
        .assert(predicate::str::diff(
            fixtures.read_m3u_absolute("desert_vibes.m3u")?,
        ));
    input_dir.child("believin.m3u").assert(predicate::str::diff(
        fixtures.read_m3u_absolute("believin.m3u")?,
    ));

    dir.close()?;
    Ok(())
}

/// `plainlist resolve --library Music1 foo/plainlists/`
#[test]
fn resolve_dir_2() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    let foo_dir = dir.child("foo");
    foo_dir.create_dir_all()?;

    let input_dir = foo_dir.child("plainlists");
    input_dir.create_dir_all()?;

    input_dir
        .child("desert_vibes.plainlist")
        .write_file(&fixtures.plainlist("desert_vibes.plainlist"))?;
    input_dir
        .child("believin.plainlist")
        .write_file(&fixtures.plainlist("believin.plainlist"))?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("resolve");
    c.arg("--library").arg(fixtures.library("Music1"));
    c.arg("foo/plainlists");
    c.assert().success();

    input_dir
        .child("desert_vibes.m3u")
        .assert(predicate::str::diff(
            fixtures.read_m3u_absolute("desert_vibes.m3u")?,
        ));
    input_dir.child("believin.m3u").assert(predicate::str::diff(
        fixtures.read_m3u_absolute("believin.m3u")?,
    ));

    dir.close()?;
    Ok(())
}

/// `plainlist resolve --library Music1 -o playlists/ plainlists/`
#[test]
fn resolve_dir_output_dir_1() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    let input_dir = dir.child("plainlists");
    input_dir.create_dir_all()?;
    dir.child("playlists").create_dir_all()?;

    input_dir
        .child("desert_vibes.plainlist")
        .write_file(&fixtures.plainlist("desert_vibes.plainlist"))?;
    input_dir
        .child("believin.plainlist")
        .write_file(&fixtures.plainlist("believin.plainlist"))?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("resolve");
    c.arg("--library").arg(fixtures.library("Music1"));
    c.arg("-o").arg("playlists");
    c.arg("plainlists");
    c.assert().success();

    let output_dir = dir.child("playlists");
    output_dir
        .child("desert_vibes.m3u")
        .assert(predicate::str::diff(
            fixtures.read_m3u_absolute("desert_vibes.m3u")?,
        ));
    output_dir
        .child("believin.m3u")
        .assert(predicate::str::diff(
            fixtures.read_m3u_absolute("believin.m3u")?,
        ));

    dir.close()?;
    Ok(())
}

/// `plainlist resolve --library Music1 -o playlists/ plainlists/`
#[test]
fn resolve_dir_output_dir_2() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    let input_dir = dir.child("plainlists");
    input_dir.create_dir_all()?;

    input_dir
        .child("desert_vibes.plainlist")
        .write_file(&fixtures.plainlist("desert_vibes.plainlist"))?;
    input_dir
        .child("believin.plainlist")
        .write_file(&fixtures.plainlist("believin.plainlist"))?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("resolve");
    c.arg("--library").arg(fixtures.library("Music1"));
    c.arg("-o").arg("playlists");
    c.arg("plainlists");
    c.assert().success();

    let output_dir = dir.child("playlists");
    output_dir
        .child("desert_vibes.m3u")
        .assert(predicate::str::diff(
            fixtures.read_m3u_absolute("desert_vibes.m3u")?,
        ));
    output_dir
        .child("believin.m3u")
        .assert(predicate::str::diff(
            fixtures.read_m3u_absolute("believin.m3u")?,
        ));

    dir.close()?;
    Ok(())
}

/// `plainlist resolve --library Music1 -o playlists.m3u plainlists/`
#[test]
fn resolve_dir_output_dir_3() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    let input_dir = dir.child("plainlists");
    input_dir.create_dir_all()?;

    input_dir
        .child("desert_vibes.plainlist")
        .write_file(&fixtures.plainlist("desert_vibes.plainlist"))?;
    input_dir
        .child("believin.plainlist")
        .write_file(&fixtures.plainlist("believin.plainlist"))?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("resolve");
    c.arg("--library").arg(fixtures.library("Music1"));
    c.arg("-o").arg("playlists.m3u");
    c.arg("plainlists");
    c.assert().success();

    // any output path is treated as a directory
    let output_dir = dir.child("playlists.m3u");
    output_dir
        .child("desert_vibes.m3u")
        .assert(predicate::str::diff(
            fixtures.read_m3u_absolute("desert_vibes.m3u")?,
        ));
    output_dir
        .child("believin.m3u")
        .assert(predicate::str::diff(
            fixtures.read_m3u_absolute("believin.m3u")?,
        ));

    dir.close()?;
    Ok(())
}

/// `plainlist resolve --library Music1 -o playlists plainlists/`
#[test]
fn resolve_dir_output_dir_err_exists_not_dir() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    let input_dir = dir.child("plainlists");
    input_dir.create_dir_all()?;
    dir.child("playlists").touch()?;

    input_dir
        .child("desert_vibes.plainlist")
        .write_file(&fixtures.plainlist("desert_vibes.plainlist"))?;
    input_dir
        .child("believin.plainlist")
        .write_file(&fixtures.plainlist("believin.plainlist"))?;

    // `playlists` already exists and is a file
    // -> errors
    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("resolve");
    c.arg("--library").arg(fixtures.library("Music1"));
    c.arg("-o").arg("playlists");
    c.arg("plainlists");
    c.assert().failure();

    dir.close()?;
    Ok(())
}

/// `plainlist resolve --portable --library Music1 desert_vibes.plainlist`
#[test]
fn resolve_portable() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    dir.child("desert_vibes.plainlist")
        .write_file(&fixtures.plainlist("desert_vibes.plainlist"))?;
    dir.child("Music1")
        .copy_from(fixtures.library("Music1"), &["*.flac", "*.mp3"])?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("resolve");
    c.arg("--portable");
    c.arg("--library").arg("Music1");
    c.arg("desert_vibes.plainlist");
    c.assert().success();

    dir.child("desert_vibes.m3u")
        .assert(predicate::path::eq_file(fixtures.m3u("desert_vibes.m3u")));

    dir.close()?;
    Ok(())
}
