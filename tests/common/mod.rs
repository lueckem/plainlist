use std::path::{Path, PathBuf};

use assert_fs::TempDir;

pub struct Fixtures {
    pub root: PathBuf,
}

impl Fixtures {
    pub fn new() -> Self {
        Self {
            root: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures"),
        }
    }

    pub fn library(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }

    pub fn plainlist(&self, name: &str) -> PathBuf {
        self.root
            .join("plainlists")
            .join(name)
            .with_extension("plainlist")
    }

    pub fn m3u(&self, name: &str) -> PathBuf {
        self.root.join("m3u").join(name).with_extension("m3u")
    }

    pub fn jspf(&self, name: &str) -> PathBuf {
        self.root.join("jspf").join(name).with_extension("jspf")
    }

    pub fn spotify_export(&self, name: &str) -> PathBuf {
        self.root
            .join("spotify_export")
            .join(name)
            .with_extension("json")
    }

    /// Read m3u file from fixtures and convert to absolute paths.
    ///
    /// The m3u fixtures contain relative paths '{library_dir}/...'.
    /// This function converts to absolute paths by adding the prefix
    /// '{CARGO_MANIFEST_DIR}/tests/fixtures'.
    pub fn read_m3u_absolute(&self, name: &str) -> anyhow::Result<String> {
        let m3u_path = self.m3u(name);
        let content = std::fs::read_to_string(m3u_path)?;

        let tracks: Vec<PathBuf> = content
            .lines()
            .map(|l| self.root.join(Path::new(l)))
            .collect();
        let tracks: Vec<&str> = tracks.iter().map(|p| p.to_str().unwrap()).collect();

        // add '\n' after each line
        Ok(format!("{}\n", tracks.join("\n")))
    }
}

pub fn setup_test() -> anyhow::Result<(TempDir, Fixtures)> {
    let dir = assert_fs::TempDir::new()?;
    let fixtures = Fixtures::new();
    return Ok((dir, fixtures));
}
