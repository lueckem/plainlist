use std::{
    fmt::Display,
    io::BufReader,
    path::{Path, PathBuf},
    str::FromStr,
    sync::LazyLock,
};

use anyhow::Context;
use lofty::{
    file::{EXTENSIONS, FileType, TaggedFile, TaggedFileExt},
    probe::Probe,
    tag::{Accessor, ItemKey, Tag},
};
use rayon::prelude::*;
use regex::Regex;
use thiserror::Error;
use tracing::{debug, warn};
use walkdir::WalkDir;

/// Represents a track with its title and list of artists
#[derive(Debug, Clone)]
pub struct PlainlistTrack {
    pub title: String,
    pub artists: Vec<String>,
}

impl PlainlistTrack {
    pub fn new(title: String, artists: Vec<String>) -> Self {
        Self { title, artists }
    }
}

/// Error types that can occur when parsing tracks from plainlist format
#[derive(Error, Debug)]
pub enum ParsePlainError {
    #[error("missing artist and title separator ' -- '")]
    MissingSeparator,
    #[error("empty title")]
    EmptyTitle,
    #[error("empty artist")]
    EmptyArtist,
}

/// Parse a track from a string in plainlist format
///
/// Parses a string in the format "artist -- title" into a Track object.
/// Supports various artist separators like "; ", " / ", and " feat. ".
impl FromStr for PlainlistTrack {
    type Err = ParsePlainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (artists, title) = s
            .split_once(" -- ")
            .ok_or(ParsePlainError::MissingSeparator)?;

        let title = title.trim().to_string();
        if title.is_empty() {
            return Err(ParsePlainError::EmptyTitle);
        }

        static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"; | / | feat\. ").unwrap());
        let artists: Vec<String> = RE
            .split(artists)
            .map(str::trim)
            .filter(|a| !a.is_empty())
            .map(str::to_string)
            .collect();
        if artists.is_empty() {
            return Err(ParsePlainError::EmptyArtist);
        }

        Ok(PlainlistTrack::new(title, artists))
    }
}

/// Display a track in plainlist format
impl Display for PlainlistTrack {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} -- {}", self.artists.join("; "), self.title)
    }
}

/// Read tracks from a plainlist file
///
/// Parses a plainlist file and extracts all tracks, skipping comments and empty lines.
pub fn read_tracks_from_plainlist(path: impl AsRef<Path>) -> anyhow::Result<Vec<PlainlistTrack>> {
    let content = std::fs::read_to_string(path)?;

    let mut tracks = Vec::new();
    for (i, l) in content.lines().enumerate() {
        let l = l.trim();

        // skip comments and empty lines
        if l.starts_with('#') || l.is_empty() {
            continue;
        }
        let track = l
            .parse::<PlainlistTrack>()
            .with_context(|| format!("invalid format in line {}: '{}'", i + 1, l))?;
        tracks.push(track);
    }
    Ok(tracks)
}

/// A local track with additional metadata from file tags
///
/// Represents a track that has been read from a music file and includes metadata like album, disc, and track number.
#[derive(Debug, Clone)]
pub struct LocalTrack {
    pub title: String,
    pub artists: Vec<String>,
    pub album: Option<String>,
    pub disc: Option<u32>,
    pub number: Option<u32>,
    pub path: PathBuf,
}

impl LocalTrack {
    pub fn new(
        title: String,
        artists: Vec<String>,
        album: Option<String>,
        disc: Option<u32>,
        number: Option<u32>,
        path: PathBuf,
    ) -> Self {
        Self {
            title,
            artists,
            album,
            disc,
            number,
            path,
        }
    }

    /// Read track metadata from a file
    ///
    /// Extracts track information from the audio file's metadata tags.
    pub fn read_from_file(path: PathBuf) -> anyhow::Result<Self> {
        let tagged_file = read_tagged_file(&path)?;

        let tag = tagged_file
            .primary_tag()
            .or_else(|| tagged_file.first_tag())
            .with_context(|| format!("no tags found for {}", path.display()))?;

        let title = tag
            .title()
            .map(|t| t.trim().to_owned())
            .filter(|t| !t.is_empty())
            .with_context(|| format!("missing or empty title for {}", path.display()))?;

        let artists = read_artists(tag)
            .with_context(|| format!("failed to get artists for {}", path.display()))?;

        let album = tag
            .album()
            .map(|a| a.trim().to_owned())
            .filter(|a| !a.is_empty());
        let disc = tag.disk();
        let number = tag.track();

        Ok(Self::new(title, artists, album, disc, number, path))
    }
}

impl Display for LocalTrack {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} -- {} ({})",
            self.artists.join("; "),
            self.title,
            self.path.display()
        )
    }
}

impl From<LocalTrack> for PlainlistTrack {
    fn from(value: LocalTrack) -> Self {
        PlainlistTrack::new(value.title, value.artists)
    }
}

fn read_tagged_file(path: &Path) -> anyhow::Result<TaggedFile> {
    let mut file =
        std::fs::File::open(path).with_context(|| format!("failed to open {}", path.display()))?;

    let tagged_file = if let Some(file_type) = FileType::from_path(path) {
        Probe::with_file_type(BufReader::new(file), file_type)
            .read()
            .with_context(|| format!("failed to get tags for {}", path.display()))?
    } else {
        debug!("Could not determine file type for {}", path.display());
        lofty::read_from(&mut file)
            .with_context(|| format!("failed to get tags for {}", path.display()))?
    };
    Ok(tagged_file)
}

/// Attempt to read artist information from file tags
///
/// Tries TrackArtists -> TrackArtist -> AlbumArtists -> AlbumArtist,
/// returning the first non-empty result.
fn read_artists(tag: &Tag) -> Option<Vec<String>> {
    read_artist_tag(tag, ItemKey::TrackArtists, false)
        .or_else(|| read_artist_tag(tag, ItemKey::TrackArtist, true))
        .or_else(|| read_artist_tag(tag, ItemKey::AlbumArtists, false))
        .or_else(|| read_artist_tag(tag, ItemKey::AlbumArtist, true))
}

/// Read the artist information associated to the key.
///
/// Returns None if the key is not in the tag;
/// otherwise returns all items with the key.
/// If there is exactly one item and `try_splitting=true`,
/// attempts to split the item into multiple artists by common separators.
fn read_artist_tag(tag: &Tag, key: ItemKey, try_splitting: bool) -> Option<Vec<String>> {
    let artists: Vec<String> = tag
        .get_strings(key)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();

    if artists.is_empty() {
        return None;
    }

    if artists.len() == 1 && try_splitting {
        Some(split_artists(&artists[0]))
    } else {
        Some(artists)
    }
}

/// Split an artist string into individual artists by separators
/// ";", " / "; " feat. ", and " ft. "
pub fn split_artists(artist: &str) -> Vec<String> {
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r";| / | feat\.? | ft\.? ").unwrap());

    RE.split(artist)
        .map(str::trim)
        .filter(|a| !a.is_empty())
        .map(str::to_string)
        .collect()
}

/// Recursively scan a directory for audio files and extract track information from their metadata
pub fn scan_dir(path: &Path) -> Vec<LocalTrack> {
    let paths: Vec<PathBuf> = WalkDir::new(path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .map(|e| e.into_path())
        .filter(|p| {
            p.extension()
                .is_some_and(|ext| EXTENSIONS.iter().any(|e| *e == ext))
        })
        .collect();

    paths
        .into_par_iter()
        .filter_map(|path| {
            debug!("Parsing: {path:?}");
            LocalTrack::read_from_file(path)
                .inspect_err(|err| warn!("Failed to parse file: {err:#}"))
                .ok()
        })
        .collect()
}

/// Sorts tracks by album first, then by track number
///
/// Tracks without album or track number are sorted by title.
pub fn sort_tracks(tracks: &mut Vec<LocalTrack>) {
    tracks.sort_by(|a, b| {
        // Compare albums first
        match (&a.album, &b.album) {
            (Some(album_a), Some(album_b)) => {
                let cmp = album_a.to_lowercase().cmp(&album_b.to_lowercase());
                if cmp != std::cmp::Ordering::Equal {
                    return cmp;
                }
            }
            (None, Some(_)) => return std::cmp::Ordering::Greater,
            (Some(_), None) => return std::cmp::Ordering::Less,
            (None, None) => return a.title.cmp(&b.title),
        }
        // If albums are equal, compare disc and track numbers
        match (&a.disc, &b.disc) {
            (Some(num_a), Some(num_b)) => {
                let cmp = num_a.cmp(num_b);
                if cmp != std::cmp::Ordering::Equal {
                    return cmp;
                }
            }
            _ => (),
        }
        match (&a.number, &b.number) {
            (Some(num_a), Some(num_b)) => num_a.cmp(num_b),
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, None) => a.title.cmp(&b.title),
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("System Of A Down -- Chop Suey", "Chop Suey", vec!["System Of A Down"])]
    #[case("   System Of A Down    --     Chop Suey ", "Chop Suey", vec!["System Of A Down"])]
    #[case("AC/DC -- Highway to Hell", "Highway to Hell", vec!["AC/DC"])]
    #[case("Jay-Z; Linkin Park -- Numb / Encore", "Numb / Encore", vec!["Jay-Z", "Linkin Park"])]
    #[case("Jay-Z / Linkin Park -- Numb / Encore", "Numb / Encore", vec!["Jay-Z", "Linkin Park"])]
    #[case("Jay-Z feat. Linkin Park -- Numb / Encore", "Numb / Encore", vec!["Jay-Z", "Linkin Park"])]
    #[case("Earth, Wind & Fire -- September", "September", vec!["Earth, Wind & Fire"])]
    #[case("BABY GRAVY / Yung Gravy; bbno$ feat. Rich Brian -- C'est La Vie", "C'est La Vie", vec!["BABY GRAVY", "Yung Gravy", "bbno$", "Rich Brian"])]
    fn track_from_str(#[case] input: &str, #[case] title: &str, #[case] artists: Vec<&str>) {
        let track = PlainlistTrack::from_str(input).unwrap();
        assert_eq!(track.title, title);
        assert_eq!(track.artists, artists);
    }

    #[rstest]
    #[case("System Of A Down - Chop Suey")]
    #[case("System Of A Down--Chop Suey")]
    #[case("System Of A Down -- ")]
    #[case("System Of A Down --    ")]
    #[case(" -- Chop Suey")]
    #[case("   -- Chop Suey")]
    fn track_from_str_err(#[case] input: &str) {
        assert!(PlainlistTrack::from_str(input).is_err())
    }

    #[rstest]
    #[case("System Of A Down -- Chop Suey", "Chop Suey", vec!["System Of A Down"])]
    #[case("Jay-Z; Linkin Park -- Numb / Encore", "Numb / Encore", vec!["Jay-Z", "Linkin Park"])]
    #[case("BABY GRAVY; Yung Gravy; bbno$; Rich Brian -- C'est La Vie", "C'est La Vie", vec!["BABY GRAVY", "Yung Gravy", "bbno$", "Rich Brian"])]
    fn track_to_str(#[case] expected: &str, #[case] title: &str, #[case] artists: Vec<&str>) {
        // let artists: Vec<String> = artists.to_owned();
        let track = PlainlistTrack::new(
            title.to_owned(),
            artists.into_iter().map(str::to_string).collect(),
        );
        assert_eq!(track.to_string(), expected);
    }
}
