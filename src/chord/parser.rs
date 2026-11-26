use super::theory::{Chord, ChordTone, ToneDegree};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ParseChordError {
    #[error("missing root note")]
    MissingRoot,
    #[error("unsupported chord notation")]
    Unsupported,
}

fn parse_root(input: &str) -> Option<(u8, bool, &str)> {
    let mut chars = input.chars();
    let root = chars.next()?.to_ascii_uppercase();
    let base = match root {
        'A' => 9,
        'B' => 11,
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        _ => return None,
    };
    let rest = chars.as_str();
    if let Some(rest) = rest.strip_prefix('#') {
        Some((base + 1, false, rest))
    } else if let Some(rest) = rest.strip_prefix('b') {
        Some((base + 11, true, rest))
    } else {
        Some((base, false, rest))
    }
}

pub fn parse_chord(input: &str) -> Result<Chord, ParseChordError> {
    let input = input.trim();
    if input.is_empty() {
        return Err(ParseChordError::MissingRoot);
    }
    let (root, prefer_flats, suffix) = parse_root(input).ok_or(ParseChordError::MissingRoot)?;
    let root = root % 12;

    let intervals = match suffix {
        "" | "maj" | "major" => vec![0, 4, 7],
        "m" | "min" | "minor" => vec![0, 3, 7],
        "dim" | "diminished" | "°" => vec![0, 3, 6],
        "aug" | "augmented" | "+" => vec![0, 4, 8],
        "sus2" => vec![0, 2, 7],
        "sus4" | "msus4" => vec![0, 5, 7],
        "maj7" | "M7" | "major7" => vec![0, 4, 7, 11],
        "m7" | "min7" | "minor7" => vec![0, 3, 7, 10],
        "7" | "dom7" | "dominant7" => vec![0, 4, 7, 10],
        "6" => vec![0, 4, 7, 9],
        "m6" | "min6" => vec![0, 3, 7, 9],
        "9" => vec![0, 4, 7, 10, 14],
        "maj9" | "M9" => vec![0, 4, 7, 11, 14],
        "m9" | "min9" => vec![0, 3, 7, 10, 14],
        "11" => vec![0, 4, 7, 10, 14, 17],
        "m11" | "min11" => vec![0, 3, 7, 10, 14, 17],
        "13" => vec![0, 4, 7, 10, 14, 21],
        "m13" | "min13" => vec![0, 3, 7, 10, 14, 21],
        _ => return Err(ParseChordError::Unsupported),
    };

    let tones = intervals
        .into_iter()
        .map(|interval| {
            let degree = match interval % 12 {
                0 => ToneDegree::Root,
                2 | 3 | 4 | 5 => ToneDegree::Third,
                7 => ToneDegree::Fifth,
                _ => ToneDegree::Other,
            };
            ChordTone {
                pitch_class: (root + interval) % 12,
                interval,
                degree,
            }
        })
        .collect();

    Ok(Chord {
        name: input.to_string(),
        root_pc: root,
        prefer_flats,
        tones,
    })
}
