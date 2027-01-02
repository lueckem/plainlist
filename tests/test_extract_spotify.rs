mod common;
use common::*;

use assert_cmd::Command;
use assert_fs::prelude::*;
use predicates::prelude::*;

/// `plainlist extract --from spotify-export playlist.json`
#[test]
fn extract_spotify_file_1() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    dir.child("playlists.json")
        .write_file(&fixtures.spotify_export("playlists"))?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("extract");
    c.arg("--from").arg("spotify-export");
    c.arg("playlists.json");
    c.assert().success();

    let playlists = dir.child("playlists");
    assert_eq!(playlists.read_dir()?.count(), 2);
    playlists
        .child("Desert Vibes.plainlist")
        .assert(predicate::path::eq_file(
            fixtures.plainlist("desert_vibes_standard"),
        ));

    playlists
        .child("Desert Power.plainlist")
        .assert(predicate::path::eq_file(fixtures.plainlist("desert_power")));

    dir.close()?;
    Ok(())
}
