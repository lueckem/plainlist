"""Generate mock music libraries for integration tests.

Creates tagged FLAC/MP3 files that contain only short silence.
The structure of a library is '{library}/$artist/$album/$tracknumber $title'.
The track list `TRACKS1` generates the library `Music1`;
The track list `TRACKS2` generates the library `Music2`.
"""

import subprocess
from dataclasses import dataclass
from pathlib import Path
from typing import Literal

from mutagen.easyid3 import EasyID3
from mutagen.flac import FLAC


@dataclass
class Track:
    title: str
    artists: list[str]
    album: str
    number: int
    format: Literal["flac", "mp3"]


def write_track(library: str, track: Track):
    dest = Path(
        f"{library}/{track.artists[0]}/{track.album}/{track.number} {track.title}.{track.format}"
    )
    print(dest)
    dest.parent.mkdir(parents=True, exist_ok=True)

    # create music file containing 0.1 seconds of silence
    cmd = (
        ["ffmpeg"]
        + ["-y"]  # overwrite without asking
        + ["-loglevel", "error"]
        + ["-f", "lavfi", "-i", "anullsrc=r=44100:cl=mono"]  # slience
        + ["-t", "0.1"]  # duration
    )
    if track.format == "flac":
        cmd += ["-c:a", "flac"]
    else:
        cmd += ["-c:a", "libmp3lame", "-b:a", "64k"]
    cmd.append(str(dest))
    subprocess.run(cmd, check=True)

    # add tags
    if track.format == "flac":
        tag_flac(dest, track)
    else:
        tag_mp3(dest, track)


def tag_flac(path: Path, t: Track):
    file = FLAC(path)
    file["TITLE"] = t.title
    file["ARTIST"] = " feat. ".join(t.artists)
    file["ARTISTS"] = t.artists
    file["ALBUM"] = t.album
    file["TRACKNUMBER"] = str(t.number)

    file.save()


def tag_mp3(path: Path, t: Track):
    file = EasyID3(path)
    file["title"] = t.title
    file["artist"] = t.artists
    file["album"] = t.album
    file["tracknumber"] = str(t.number)

    file.save()


TRACKS1: list[Track] = [
    # Paul - Voice from the Outer World
    Track("Desert Power", ["Paul", "Duke L"], "Voice from the Outer World", 1, "flac"),
    Track("Every Breath I Take", ["Paul"], "Voice from the Outer World", 2, "flac"),
    Track(
        "Fall of the Hawk",
        ["Paul", "Doc Yueh"],
        "Voice from the Outer World",
        3,
        "flac",
    ),
    Track(
        "Fear is the Mind-Killer",
        ["Paul", "Lady J"],
        "Voice from the Outer World",
        4,
        "flac",
    ),
    Track("Enter Sandmouse", ["Paul"], "Voice from the Outer World", 5, "flac"),
    Track(
        "Sandwalking on Sunshine",
        ["Paul", "Chani"],
        "Voice from the Outer World",
        6,
        "flac",
    ),
    Track("Ridin'", ["Paul", "Stil"], "Voice from the Outer World", 7, "flac"),
    # Paul - Desert Power (Single)
    Track(
        "Desert Power (single version)", ["Paul", "Duke L"], "Desert Power", 1, "flac"
    ),
    Track(
        "Desert Power - Halleck remix", ["Paul", "Duke L"], "Desert Power", 2, "flac"
    ),
    Track("Desert Power (live)", ["Paul", "Duke L"], "Desert Power", 3, "flac"),
    # Paul - Messiah
    Track("Messiah", ["Paul"], "Messiah", 1, "mp3"),
    Track("Finding my Religion", ["Paul"], "Messiah", 2, "mp3"),
    Track("The Golden Path", ["Paul"], "Messiah", 3, "mp3"),
    Track("Memories", ["Paul", "Duncan"], "Messiah", 4, "mp3"),
    Track("Blinded by the Light", ["Paul"], "Messiah", 5, "mp3"),
    Track("I Walk Alone", ["Paul"], "Messiah", 6, "mp3"),
    # Lady J - The Other Memory
    Track(
        "The Duke and the Witch", ["Lady J", "Duke L"], "The Other Memory", 1, "flac"
    ),
    Track("Bloodlines in the Sand", ["Lady J"], "The Other Memory", 2, "flac"),
    Track("The Other Memory", ["Lady J"], "The Other Memory", 3, "flac"),
    Track("Water of Life", ["Lady J", "Paul"], "The Other Memory", 4, "flac"),
    Track("Abomination", ["Lady J"], "The Other Memory", 5, "flac"),
    # Stil - Don't stop Believin'
    Track("Don't stop Believin'", ["Stil"], "Don't stop Believin'", 1, "mp3"),
    Track("No Givin' Water to the Dead", ["Stil"], "Don't stop Believin'", 2, "mp3"),
    Track("Stil Suit Up", ["Stil"], "Don't stop Believin'", 3, "mp3"),
    Track("I Have Seen the Signs", ["Stil"], "Don't stop Believin'", 4, "mp3"),
    Track("Livin' On A Prayer", ["Stil", "Paul"], "Don't stop Believin'", 5, "mp3"),
    Track("Ridin'", ["Stil", "Paul"], "Don't stop Believin'", 6, "mp3"),
    Track("I'm Stil Standing", ["Stil"], "Don't stop Believin'", 7, "mp3"),
]

TRACKS2: list[Track] = [
    # Ani - The Chosen One
    Track("This is where the fun begins", ["Ani"], "The Chosen One", 1, "flac"),
    Track("The Chosen One", ["Ani"], "The Chosen One", 2, "flac"),
    Track(
        "B.B.F. (Best Brothers Forever)", ["Ani", "Obi"], "The Chosen One", 3, "flac"
    ),
    Track("Animals", ["Ani", "Padme"], "The Chosen One", 4, "flac"),
    Track("Outrageous & Unfair", ["Ani", "MC Windu"], "The Chosen One", 5, "flac"),
    Track("The Tragedy of DPW", ["Ani", "Sheev"], "The Chosen One", 6, "flac"),
    Track("Peace Freedom Justice Security", ["Ani"], "The Chosen One", 7, "flac"),
    Track("I HATE YOU", ["Ani"], "The Chosen One", 8, "flac"),
]


if __name__ == "__main__":
    for track in TRACKS1:
        write_track("Music1", track)

    for track in TRACKS2:
        write_track("Music2", track)
