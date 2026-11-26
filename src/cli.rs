use clap::Parser;
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(name = "triads_songs", about = "Generate guitar chord-tone fretboard PDFs")]
pub struct Cli {
    /// PDF output filename
    #[arg(short, long, default_value = "triads_songs.pdf")]
    pub output: PathBuf,

    /// Optional song name displayed at the top of each PDF page
    #[arg(short = 'n', long)]
    pub song_name: Option<String>,

    /// Chords, for example: A Em G#msus4 D
    #[arg(value_name = "CHORD", num_args = 0.., allow_hyphen_values = true)]
    pub chords: Vec<String>,
}

impl Cli {
    pub fn parse_args() -> Self {
        Self::parse()
    }
}
