use std::{
    fs,
    path::{Path, PathBuf, absolute},
    str::FromStr,
    sync::LazyLock,
};

use anyhow::{Context, bail};
use clap::{Args, ValueEnum};
use regex::Regex;
use serde::{Deserialize, Serialize};
use tracing::{debug, error, info, warn};

use crate::{
    track::{LocalTrack, PlainlistTrack, split_artists},
    utils::{
        PlaylistType, collect_files_with_ptype, collect_inputs_outputs, ensure_extension,
        has_extension, write_plainlist,
    },
};

/// Source format for extraction
#[derive(Debug, Clone, Copy, ValueEnum)]
enum ExtractSource {
    /// M3U playlist format
    M3U,
    /// JSON format for sharing playlists
    JSPF,
    /// Spotify export JSON format
    SpotifyExport,
}

impl ExtractSource {
    /// Sources that will be detected by file extension
    /// when no --from is specified
    const AUTO_DETECTABLE: [Self; 2] = [Self::M3U, Self::JSPF];

    /// Guess the extraction source from file extension
    fn guess_from_path(p: &Path) -> Option<Self> {
        let ext = p.extension()?.to_ascii_lowercase().into_string().ok()?;

        match ext.as_str() {
            "m3u" | "m3u8" => Some(Self::M3U),
            "jspf" => Some(Self::JSPF),
            _ => None,
        }
    }

    fn extract(&self, in_path: &Path) -> anyhow::Result<Vec<ExtractedPlainlist>> {
        match self {
            ExtractSource::M3U => extract_m3u_new(in_path).map(|ep| vec![ep]),
            ExtractSource::JSPF => extract_jspf_new(in_path).map(|ep| vec![ep]),
            ExtractSource::SpotifyExport => extract_spotify_new(in_path),
        }
    }
}

impl From<ExtractSource> for PlaylistType {
    fn from(value: ExtractSource) -> Self {
        match value {
            ExtractSource::M3U => PlaylistType::M3U,
            ExtractSource::JSPF => PlaylistType::JSPF,
            ExtractSource::SpotifyExport => PlaylistType::SpotifyExport,
        }
    }
}

impl TryFrom<PlaylistType> for ExtractSource {
    type Error = &'static str;

    fn try_from(value: PlaylistType) -> Result<Self, Self::Error> {
        match value {
            PlaylistType::M3U => Ok(ExtractSource::M3U),
            PlaylistType::JSPF => Ok(ExtractSource::JSPF),
            PlaylistType::SpotifyExport => Ok(ExtractSource::SpotifyExport),
            PlaylistType::Plainlist => Err("Plainlist is not an `ExtractSource`"),
        }
    }
}

struct ExtractedPlainlist {
    input_file: PathBuf, // must point to a file
    source: ExtractSource,
    tracks: Vec<PlainlistTrack>,
    name: Option<String>,
}

impl ExtractedPlainlist {
    fn new(input_file: PathBuf, source: ExtractSource, tracks: Vec<PlainlistTrack>) -> Self {
        Self {
            input_file,
            source,
            tracks,
            name: None,
        }
    }

    fn new_with_name(
        input_file: PathBuf,
        source: ExtractSource,
        tracks: Vec<PlainlistTrack>,
        name: String,
    ) -> Self {
        Self {
            input_file,
            source,
            tracks,
            name: Some(name),
        }
    }

    /// name of the plainlist for the output file
    fn name(&self) -> String {
        if let Some(n) = &self.name {
            n.to_owned()
        } else {
            self.input_file
                .file_stem()
                .unwrap()
                .to_string_lossy()
                .into_owned()
        }
    }
}

#[derive(Args)]
pub struct ExtractArgs {
    /// Path to the input file
    input: PathBuf,

    /// Source format of the input file
    #[arg(value_enum, long)]
    from: Option<ExtractSource>,

    /// Output path for the generated plainlist
    #[arg(short)]
    output: Option<PathBuf>,
}

// TODO: document which formats work with directories
// and which only with single files

/// Extract plainlists from other formats
///
/// This function processes input files in various formats and converts them
/// to plainlist format. It determines the source type automatically when not specified.
pub fn process_extract_old(args: ExtractArgs) -> anyhow::Result<()> {
    let Some(extr_source) = args
        .from
        .clone()
        .or_else(|| ExtractSource::guess_from_path(&args.input))
    else {
        anyhow::bail!("could not determine input type");
    };

    // TODO: determine extr_source for each input output pair, not globally for all?

    match extr_source {
        ExtractSource::M3U => process_extract_m3u(args),
        ExtractSource::SpotifyExport => process_extract_spotify(args),
        ExtractSource::JSPF => process_extract_jspf(args),
    }
}

pub fn process_extract(args: ExtractArgs) -> anyhow::Result<()> {
    // collect inputs
    let inputs = discover_inputs(&args.input, args.from)?;
    debug!("discovered inputs: {:?}", inputs);
    if inputs.is_empty() {
        info!("Found nothing to extract");
        return Ok(());
    }
    if args.input.is_dir() {
        info!("Extracting from {} files", inputs.len());
    }

    // extract plainlists from inputs
    let mut extr_plainlists = Vec::new();
    for (in_path, extr_source) in inputs {
        match extr_source.extract(&in_path) {
            Ok(eps) => extr_plainlists.extend(eps),
            Err(err) => {
                error!("Failed to extract '{}': {:#}", in_path.display(), err);
            }
        }
    }
    debug!("extracted {} plainlists", extr_plainlists.len());

    let output_paths =
        plan_output_paths(&extr_plainlists, args.output.as_ref(), args.input.is_file())?;
    debug!("writing to output paths: {:?}", output_paths);

    write_plainlists(&extr_plainlists, &output_paths)?;

    Ok(())
}

fn discover_inputs(
    input: &Path,
    from: Option<ExtractSource>,
) -> anyhow::Result<Vec<(PathBuf, ExtractSource)>> {
    if input.is_file() {
        if let Some(extr_source) = from {
            if !PlaylistType::from(extr_source).matches_path(input) {
                bail!("input file type does not match --from")
            }
            return Ok(vec![(input.to_owned(), extr_source)]);
        }

        // no --from was specified -> guess the type
        let Some(Ok(extr_source)) =
            PlaylistType::guess_from_path(input).map(|p| ExtractSource::try_from(p))
        else {
            bail!("could not guess type, use --from")
        };
        return Ok(vec![(input.to_owned(), extr_source)]);
    }

    if !input.is_dir() {
        bail!("input path '{}' does not exist", input.display());
    }
    // input is dir

    let sources: Vec<ExtractSource> = match from {
        Some(s) => vec![s],
        None => ExtractSource::AUTO_DETECTABLE.to_vec(),
    };

    let mut found = Vec::new();
    for entry in fs::read_dir(input)
        .with_context(|| format!("failed reading directory '{}'", input.display()))?
    {
        let path = entry?.path();
        if !path.is_file() {
            continue;
        }

        if let Some(s) = sources
            .iter()
            .find(|&&s| PlaylistType::from(s).matches_path(&path))
        {
            found.push((path, *s));
        }
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(found)
}

fn plan_output_paths(
    extr_plainlists: &[ExtractedPlainlist],
    output: Option<&PathBuf>,
    input_is_file: bool,
) -> anyhow::Result<Vec<PathBuf>> {
    if extr_plainlists.is_empty() {
        return Ok(Vec::new());
    }

    if let Some(o) = output {
        if input_is_file {
            let ptype: PlaylistType = extr_plainlists[0].source.into();

            if ptype.contains_single_playlist() {
                let name = extr_plainlists[0].name();
                if o.is_dir() {
                    return Ok(vec![o.join(&name).with_added_extension("plainlist")]);
                }

                if PlaylistType::Plainlist.matches_path(o) {
                    let parent = o.parent().unwrap();
                    if !parent.is_empty() && !parent.is_dir() {
                        bail!("directory '{}' does not exist", parent.display());
                    }
                    return Ok(vec![o.to_owned()]);
                } else {
                    bail!("wrong file extension or directory does not exist")
                }
            } else {
                // ptype contains multiple playlists

                if o.exists() && !o.is_dir() {
                    bail!("output path must point to a directory");
                }

                // TODO: detect name clashes
                return Ok(extr_plainlists
                    .iter()
                    .map(|extr_p| o.join(&extr_p.name()).with_added_extension("plainlist"))
                    .collect());
            }
        } else {
            // input is dir

            if o.exists() && !o.is_dir() {
                bail!("output path must point to a directory");
            }

            let mut out = Vec::new();
            for extr_p in extr_plainlists {
                let ptype: PlaylistType = extr_p.source.into();

                if ptype.contains_single_playlist() {
                    // TODO: detect name clashes
                    out.push(o.join(&extr_p.name()).with_added_extension("plainlist"));
                } else {
                    let this_o = o.join(extr_p.input_file.file_stem().unwrap());

                    if this_o.exists() && !this_o.is_dir() {
                        bail!(
                            "cannot create dir '{}' because the name already exists",
                            this_o.display()
                        );
                    }
                    // TODO: detect name clashes
                    out.push(
                        this_o
                            .join(&extr_p.name())
                            .with_added_extension("plainlist"),
                    );
                }
            }
            return Ok(out);
        }
    }

    // output is None

    if input_is_file {
        let ptype: PlaylistType = extr_plainlists[0].source.into();

        if ptype.contains_single_playlist() {
            return Ok(vec![
                extr_plainlists[0].input_file.with_extension("plainlist"),
            ]);
        } else {
            let this_o = extr_plainlists[0].input_file.with_extension("");

            if this_o.exists() && !this_o.is_dir() {
                bail!(
                    "cannot create dir '{}' because the name already exists",
                    this_o.display()
                );
            }

            // TODO: detect name clashes
            return Ok(extr_plainlists
                .iter()
                .map(|extr_p| {
                    this_o
                        .join(&extr_p.name())
                        .with_added_extension("plainlist")
                })
                .collect());
        }
    } else {
        // input is dir

        let mut out = Vec::new();
        for extr_p in extr_plainlists {
            let ptype: PlaylistType = extr_p.source.into();

            if ptype.contains_single_playlist() {
                // TODO: detect name clashes
                out.push(extr_p.input_file.with_extension("plainlist"));
            } else {
                let this_o = extr_p.input_file.with_extension("");

                if this_o.exists() && !this_o.is_dir() {
                    bail!(
                        "cannot create dir '{}' because the name already exists",
                        this_o.display()
                    );
                }
                // TODO: detect name clashes
                out.push(
                    this_o
                        .join(&extr_p.name())
                        .with_added_extension("plainlist"),
                );
            }
        }
        return Ok(out);
    }
}

fn write_plainlists(
    extr_plainlists: &[ExtractedPlainlist],
    output_paths: &[PathBuf],
) -> anyhow::Result<()> {
    for (extr_p, o) in extr_plainlists.iter().zip(output_paths) {
        let parent = o.parent().unwrap();
        if !parent.is_empty() {
            std::fs::create_dir_all(parent)?;
        }
        write_plainlist(&extr_p.tracks, o, false)
            .with_context(|| format!("failed to write plainlist to '{}'", o.display()))?;
    }
    Ok(())
}

// --------- M3U ------------

fn process_extract_m3u(args: ExtractArgs) -> anyhow::Result<()> {
    let in_path = absolute(args.input)?;
    let out_path = args.output.map(|p| absolute(p)).transpose()?;
    let in_out = collect_inputs_outputs(
        in_path,
        out_path,
        &PlaylistType::M3U,
        &PlaylistType::Plainlist,
    )?;
    if in_out.is_empty() {
        info!("No m3u or m3u8 playlists found.");
        return Ok(());
    }

    let mut k = 1;
    let num_playlists = in_out.len();

    for (i, o) in in_out {
        info!(
            "Extracting playlist [{}/{}]: {}",
            k,
            num_playlists,
            i.file_name().unwrap().display()
        );
        k += 1;

        extract_m3u(&i, &o)?;

        if k < num_playlists + 1 {
            println!("");
        }
    }

    Ok(())
}

fn extract_m3u_new(in_path: &Path) -> anyhow::Result<ExtractedPlainlist> {
    if !in_path.is_file() {
        bail!("'{}' is not a file", in_path.display())
    }
    info!("Extracting '{}'", in_path.display());

    // in_path is a file, so this never fails
    let in_dir = in_path.parent().unwrap();

    let content = std::fs::read_to_string(in_path)?;
    let mut num_invalid = 0;
    let mut tracks = Vec::new();
    for (i, l) in content.lines().enumerate() {
        let l = l.trim();

        // skip comments and empty lines
        if l.starts_with('#') || l.is_empty() {
            continue;
        }

        let Ok(mut track_path) = PathBuf::from_str(l);
        if track_path.is_relative() {
            track_path = in_dir.join(track_path);
        }

        let lt = match LocalTrack::read_from_file(track_path) {
            Ok(lt) => lt,
            Err(err) => {
                warn!("Invalid track path in line {}: {:#}", i + 1, err);
                num_invalid += 1;
                continue;
            }
        };
        debug!("Read track at {}", lt.path.display());
        tracks.push(lt);
    }

    info!(
        "Extracted {}/{} tracks",
        tracks.len(),
        tracks.len() + num_invalid
    );

    let tracks: Vec<PlainlistTrack> = tracks.into_iter().map(Into::into).collect();
    Ok(ExtractedPlainlist::new(
        in_path.to_owned(),
        ExtractSource::M3U,
        tracks,
    ))
}

/// Extract tracks from an M3U playlist file and write associated plainlist
fn extract_m3u(in_path: &Path, out_path: &Path) -> anyhow::Result<()> {
    // in_path is a file, so this never fails
    let in_dir = in_path.parent().unwrap();

    let content = std::fs::read_to_string(in_path)?;
    let mut num_invalid = 0;
    let mut tracks = Vec::new();
    for (i, l) in content.lines().enumerate() {
        let l = l.trim();

        // skip comments and empty lines
        if l.starts_with('#') || l.is_empty() {
            continue;
        }

        let Ok(mut track_path) = PathBuf::from_str(l);
        if track_path.is_relative() {
            track_path = in_dir.join(track_path);
        }

        let lt = match LocalTrack::read_from_file(track_path) {
            Ok(lt) => lt,
            Err(err) => {
                warn!("Invalid track path in line {}: {:#}", i + 1, err);
                num_invalid += 1;
                continue;
            }
        };
        debug!("Read track at {}", lt.path.display());
        tracks.push(lt);
    }

    let tracks: Vec<PlainlistTrack> = tracks.into_iter().map(Into::into).collect();

    let mut content = String::new();
    for t in tracks.iter() {
        content.push_str(&t.to_string());
        content.push('\n');
    }
    std::fs::write(out_path, content)?;
    info!(
        "Extracted {}/{} tracks",
        tracks.len(),
        tracks.len() + num_invalid
    );
    info!("Created plainlist '{}'", out_path.display());

    Ok(())
}

// --------- Spotify ------------

/// Extract tracks from a Spotify export JSON file and writes associated plainlists
fn process_extract_spotify(args: ExtractArgs) -> anyhow::Result<()> {
    if !args.input.is_file() {
        anyhow::bail!("input has to be a '.json' file");
    }
    let out_path = match args.output {
        None => args.input.parent().unwrap().to_path_buf(),
        Some(p) => {
            if p.exists() && !p.is_dir() {
                anyhow::bail!(
                    "output '{}' already exists and is not a directory",
                    p.display()
                );
            }
            fs::create_dir_all(&p)
                .with_context(|| format!("failed to create output directory '{}'", p.display()))?;
            p
        }
    };

    info!("Parsing '{}'", &args.input.display());
    let contents = fs::read_to_string(&args.input)?;
    let playlists: SpotifyPlaylists =
        serde_json::from_str(&contents).context("failed to parse file as Spotify JSON export")?;
    let playlists = playlists.playlists;
    info!("Parsed {} playlists", playlists.len());

    for (i, playlist) in playlists.iter().enumerate() {
        println!("");
        info!(
            "Extracting playlist [{}/{}]: '{}'",
            i + 1,
            playlists.len(),
            playlist.name
        );

        let tracks: Vec<PlainlistTrack> = playlist
            .items
            .iter()
            .map(|item| item.track.clone().into())
            .collect();
        info!("Extracted {} tracks", tracks.len());

        let o = out_path.join(&playlist.name).with_extension("plainlist");
        write_plainlist(&tracks, &o, false)?;
        info!("Created plainlist '{}'", o.display());
    }
    Ok(())
}

fn extract_spotify_new(in_path: &Path) -> anyhow::Result<Vec<ExtractedPlainlist>> {
    if !in_path.is_file() {
        bail!("'{}' is not a file", in_path.display())
    }
    info!("Extracting '{}'", in_path.display());

    let contents = fs::read_to_string(in_path)?;
    let playlists: SpotifyPlaylists =
        serde_json::from_str(&contents).context("failed to parse file as Spotify JSON export")?;
    let playlists = playlists.playlists;
    info!("Parsed {} playlists", playlists.len());

    let mut extr_plainlists = Vec::with_capacity(playlists.len());
    for (i, playlist) in playlists.iter().enumerate() {
        println!("");
        info!(
            "Extracting playlist [{}/{}]: '{}'",
            i + 1,
            playlists.len(),
            playlist.name
        );

        let tracks: Vec<PlainlistTrack> = playlist
            .items
            .iter()
            .map(|item| item.track.clone().into())
            .collect();
        info!("Extracted {} tracks", tracks.len());

        extr_plainlists.push(ExtractedPlainlist::new_with_name(
            in_path.to_owned(),
            ExtractSource::SpotifyExport,
            tracks,
            playlist.name.clone(),
        ));
    }
    Ok(extr_plainlists)
}

#[derive(Serialize, Deserialize, Debug)]
struct SpotifyPlaylists {
    playlists: Vec<SpotifyPlaylist>,
}

#[derive(Serialize, Deserialize, Debug)]
struct SpotifyPlaylist {
    name: String,
    items: Vec<SpotifyItem>,
}

#[derive(Serialize, Deserialize, Debug)]
struct SpotifyItem {
    track: SpotifyTrack,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
struct SpotifyTrack {
    track_name: String,
    artist_name: String,
}

impl From<SpotifyTrack> for PlainlistTrack {
    fn from(value: SpotifyTrack) -> Self {
        // Spotify typically stores only the main artist in `artist_name`
        // and the other artist in the `track_name` as "(feat. ...)"
        static RE: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^(?P<title>.+?)\s*\(feat\.\s*(?P<artist>[^)]+)\)\s*$").unwrap()
        });
        let caps = RE.captures(&value.track_name);

        let (title, artists) = match caps {
            None => (value.track_name, vec![value.artist_name]),
            Some(c) => {
                let t = c["title"].trim().to_string();
                let a = vec![value.artist_name, c["artist"].trim().to_string()];
                debug!("{} -- {} ==> {:?} -- {}", a[0], value.track_name, a, t);
                (t, a)
            }
        };

        PlainlistTrack::new(title, artists)
    }
}

// --------- JSPF ------------

// TODO: should this only accept an input file or also directory?
fn process_extract_jspf(args: ExtractArgs) -> anyhow::Result<()> {
    if !args.input.is_file() {
        anyhow::bail!("input has to be a '.jspf' file");
    }
    // TODO: handle paths and names correctly
    if args.output.is_none() {
        anyhow::bail!("provide an output file name");
    }
    let out_path = args.output.unwrap();

    let contents = fs::read_to_string(&args.input)?;

    info!("Parsing '{}'", &args.input.display());
    let jspf_file: JSPFPFile =
        serde_json::from_str(&contents).context("failed to parse JSPF file")?;

    let playlist = &jspf_file.playlist;

    let tracks: Vec<PlainlistTrack> = playlist
        .track
        .iter()
        .map(|item| item.clone().into())
        .collect();
    info!("Extracted {} tracks", tracks.len());

    write_plainlist(&tracks, &out_path, false)?;
    info!("Created plainlist '{}'", out_path.display());

    Ok(())
}

fn extract_jspf_new(in_path: &Path) -> anyhow::Result<ExtractedPlainlist> {
    if !in_path.is_file() {
        bail!("'{}' is not a file", in_path.display())
    }
    info!("Extracting '{}'", in_path.display());

    let contents = fs::read_to_string(in_path)?;
    let jspf_file: JSPFPFile =
        serde_json::from_str(&contents).context("failed to parse JSPF file")?;
    let playlist = &jspf_file.playlist;

    let tracks: Vec<PlainlistTrack> = playlist
        .track
        .iter()
        .map(|item| item.clone().into())
        .collect();
    info!("Extracted {} tracks", tracks.len());

    Ok(ExtractedPlainlist::new(
        in_path.to_owned(),
        ExtractSource::JSPF,
        tracks,
    ))
}

#[derive(Serialize, Deserialize, Debug)]
struct JSPFPFile {
    playlist: JSPFPlaylist,
}

#[derive(Serialize, Deserialize, Debug)]
struct JSPFPlaylist {
    track: Vec<JSPFTrack>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct JSPFTrack {
    title: String,
    creator: String,
}

impl From<JSPFTrack> for PlainlistTrack {
    fn from(value: JSPFTrack) -> Self {
        PlainlistTrack::new(value.title, split_artists(&value.creator))
    }
}
