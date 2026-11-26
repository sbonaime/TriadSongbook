use super::tuning::Tuning;
use crate::chord::theory::{Chord, ToneDegree};

#[derive(Debug, Clone)]
pub struct FretPosition {
    pub string: usize,
    pub fret: u8,
    pub pitch_class: u8,
    pub degree: ToneDegree,
}
pub fn calculate_positions(chord: &Chord, tuning: &Tuning) -> Vec<FretPosition> {
    let mut positions = Vec::new();
    for (string, open_midi) in tuning.open_midi.iter().enumerate() {
        for fret in 0..=24 {
            let pitch_class = (open_midi + fret) % 12;
            if let Some(tone) = chord.tones.iter().find(|tone| tone.pitch_class == pitch_class) {
                positions.push(FretPosition {
                    string,
                    fret,
                    pitch_class,
                    degree: tone.degree,
                });
            }
        }
    }
    positions
}
