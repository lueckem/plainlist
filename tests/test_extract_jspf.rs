mod common;
use common::*;

use assert_cmd::Command;
use assert_fs::prelude::*;
use predicates::prelude::*;

/// `plainlist extract -o vibes.plainlist desert_vibes.jspf`
#[test]
fn extract_jspf_file_output_file_1() -> anyhow::Result<()> {
    let (dir, fixtures) = setup_test()?;
    dir.child("desert_vibes.jspf")
        .write_file(&fixtures.jspf("desert_vibes"))?;

    let mut c = Command::cargo_bin("plainlist")?;
    c.current_dir(dir.path()).arg("extract");
    c.arg("-o").arg("vibes.plainlist");
    c.arg("desert_vibes.jspf");
    c.assert().success();

    let content = std::fs::read_to_string(dir.child("vibes.plainlist"))?;
    println!("{content}");

    dir.child("vibes.plainlist")
        .assert(predicate::path::eq_file(
            fixtures.plainlist("desert_vibes_standard"),
        ));

    dir.close()?;
    Ok(())
}
