# TriadSongbook

TriadSongbook is a Rust command-line application that generates printable A4 PDF documents showing chord tones across a standard six-string guitar neck, helping players explore triads through songs.

## Features

- Major, minor, diminished, augmented, sus2, sus4, seventh, and common extended chords
- A bare root note such as `A`, `C#`, or `Bb` means a major chord
- Sharp and flat chord notation
- Interactive or command-line chord input
- Six-string standard tuning, from top to bottom: E4, B3, G3, D3, A2, E2
- Frets 0 through 24
- Color-coded chord-tone circles with note names
- Up to five diagrams per page
- Vector fretboards and vector note circles

## Prerequisites

Install Rust and Cargo with rustup:

```text
https://rustup.rs/
```

Verify the installation:

```bash
rustc --version
cargo --version
```

## Installation from source

```bash
git clone https://github.com/sbonaime/TriadSongbook.git
cd TriadSongbook
cargo build --release
```

Run a progression:

```bash
cargo run --release -- A Em G#sus4 D
```

The standalone executable is written to `target/release/triads_songs`.

## Installation on Linux and macOS

Install it into Cargo's binary directory:

```bash
cargo install --path .
```

Ensure `$HOME/.cargo/bin` is included in `PATH`.

## Installation on Windows

Use PowerShell to build or install:

```powershell
cargo build --release
cargo install --path .
```

Ensure `%USERPROFILE%\.cargo\bin` is included in `PATH`.

## Usage

Command-line mode:

```bash
triads_songs A Em G#sus4 D
triads_songs A - Em - G#sus4 - D
```

Choose an output filename:

```bash
triads_songs --output my_song.pdf A Em G#sus4 D
```

Add a song name shown at the top of every PDF page:

```bash
triads_songs --song-name "My Song" --output my_song.pdf D B A
```

Interactive mode:

```bash
triads_songs
```

Enter one chord per prompt. Press ENTER on an empty prompt to generate the PDF.

## Output

The default output filename is `triads_songs.pdf`. Existing files are overwritten, and successful generation is confirmed in the terminal.

## Color convention

- Red: root
- Blue: major/minor third, or suspended 2nd/4th
- Green: perfect fifth
- Orange: other extended tones

## PDF examples

PDF examples will appear here. To add an example, place a PDF image or screenshot in a future `examples/` directory and link it from this section.

## Development

```bash
cargo check
cargo test
cargo build --release
```

Project structure:

- `src/chord/`: chord parsing and musical interval logic
- `src/guitar/`: tuning and fretboard position calculation
- `src/pdf/`: A4 layout and vector PDF drawing
- `src/cli.rs`: command-line arguments
- `src/interactive.rs`: interactive chord collection
- `tests/`: chord, fretboard, and PDF tests

## Continuous integration and releases

GitHub Actions runs tests and release builds on Linux, macOS (Apple Silicon), and Windows for pushes to `main` and pull requests. To publish a release, update the package version in `Cargo.toml`, push a matching version tag (for example `v0.1.0`), and the Release workflow builds and attaches platform binaries to a GitHub Release:

```bash
git tag v0.1.0
git push origin v0.1.0
```

The attached binaries are named for their target platform. The Windows executable has an `.exe` suffix.

## Troubleshooting

- **Rust or Cargo not found:** Install Rust through rustup and open a new terminal.
- **Cargo not found in PATH:** Add `$HOME/.cargo/bin` or `%USERPROFILE%\.cargo\bin`.
- **Invalid chord:** Retry with notation such as `A`, `Em`, `G#sus4`, `Bbmaj7`, or `Cdim`.
- **PDF cannot be written:** Confirm the destination directory exists and is writable.
- **Permission denied:** Choose another output directory or run Cargo installation as a normal user.
- **Build failure:** Run `cargo check` to see the first compiler error and ensure dependencies can be downloaded.

## License

MIT. See [LICENSE](LICENSE).
