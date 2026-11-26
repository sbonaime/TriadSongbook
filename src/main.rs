mod chord;
mod cli;
mod guitar;
mod interactive;
mod pdf;

use anyhow::{bail, Context, Result};
use chord::parser::parse_chord;
use guitar::fretboard::calculate_positions;
use guitar::tuning::STANDARD_TUNING;

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let args = cli::Cli::parse_args();
    let mut chords = args.chords.clone();

    if chords.is_empty() {
        chords = interactive::collect_chords()?;
    }

    chords = chords
        .into_iter()
        .filter(|chord| chord != "-")
        .collect();

    if chords.is_empty() {
        println!("No chords entered.");
        return Ok(());
    }

    let mut parsed = Vec::with_capacity(chords.len());
    for name in &chords {
        match parse_chord(name) {
            Ok(chord) => parsed.push(chord),
            Err(error) => {
                bail!("Invalid chord: {name} ({error})");
            }
        }
    }

    let progressions: Vec<_> = parsed
        .into_iter()
        .map(|chord| {
            let positions = calculate_positions(&chord, &STANDARD_TUNING);
            (chord, positions)
        })
        .collect();

    pdf::generate_pdf(&args.output, args.song_name.as_deref(), &progressions)
        .with_context(|| format!("could not write PDF to {}", args.output.display()))?;

    println!("PDF successfully generated: {}", args.output.display());
    Ok(())
}
