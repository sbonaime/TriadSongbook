#[cfg(test)]
mod tests {
    use triads_songs::chord::parser::parse_chord;
    use triads_songs::chord::theory::ToneDegree;

    #[test]
    fn parses_major_minor_and_suspended_chords() {
        let a = parse_chord("A").unwrap();
        assert_eq!(a.tones.iter().map(|tone| tone.pitch_class).collect::<Vec<_>>(), vec![9, 1, 4]);
        assert_eq!(parse_chord("C").unwrap().tones.iter().map(|tone| tone.pitch_class).collect::<Vec<_>>(), vec![0, 4, 7]);

        let em = parse_chord("Em").unwrap();
        assert_eq!(em.tones.iter().map(|tone| tone.pitch_class).collect::<Vec<_>>(), vec![4, 7, 11]);

        let sus4 = parse_chord("G#sus4").unwrap();
        assert_eq!(sus4.tones.iter().map(|tone| tone.pitch_class).collect::<Vec<_>>(), vec![8, 1, 3]);
        assert!(sus4.tones.iter().any(|tone| tone.degree == ToneDegree::Third));
        let msus4 = parse_chord("G#msus4").unwrap();
        assert_eq!(msus4.tones, sus4.tones);
    }

    #[test]
    fn supports_sharps_flats_sevenths_and_diminished() {
        assert_eq!(parse_chord("Bb").unwrap().root_pc, 10);
        assert!(parse_chord("Cdim").is_ok());
        assert!(parse_chord("Daug").is_ok());
        assert_eq!(parse_chord("A7").unwrap().tones.len(), 4);
        assert!(parse_chord("Hxyz").is_err());
    }
}
