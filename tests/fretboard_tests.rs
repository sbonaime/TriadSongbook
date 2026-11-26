#[cfg(test)]
mod tests {
    use triads_songs::chord::parser::parse_chord;
    use triads_songs::guitar::fretboard::calculate_positions;
    use triads_songs::guitar::tuning::STANDARD_TUNING;

    #[test]
    fn progression_has_expected_positions() {
        for name in ["A", "Em", "G#sus4", "D"] {
            let chord = parse_chord(name).unwrap();
            let positions = calculate_positions(&chord, &STANDARD_TUNING);
            assert!(!positions.is_empty());
            assert!(positions.iter().all(|position| position.fret <= 24));
            assert!(positions.iter().all(|position| position.string < 6));
        }
    }

    #[test]
    fn open_a_has_every_a_occurrence() {
        let chord = parse_chord("A").unwrap();
        let positions = calculate_positions(&chord, &STANDARD_TUNING);
        assert!(positions
            .iter()
            .any(|position| position.string == 3 && position.fret == 7));
    }

    #[test]
    fn standard_tuning_runs_high_to_low_from_top_string() {
        assert_eq!(STANDARD_TUNING.open_midi, [64, 59, 55, 50, 45, 40]);
        let chord = parse_chord("D").unwrap();
        let positions = calculate_positions(&chord, &STANDARD_TUNING);
        assert!(positions.iter().any(|position| position.string == 3 && position.fret == 0));
        assert!(positions.iter().any(|position| position.string == 4 && position.fret == 5));
        assert!(positions.iter().any(|position| position.string == 5 && position.fret == 10));
    }
}
