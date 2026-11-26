#[cfg(test)]
mod tests {
    use std::fs;
    use triads_songs::chord::parser::parse_chord;
    use triads_songs::guitar::fretboard::calculate_positions;
    use triads_songs::guitar::tuning::STANDARD_TUNING;
    use triads_songs::pdf::generate_pdf;

    #[test]
    fn generates_four_diagrams_across_pdf_pages() {
        let names = ["A", "Em", "G#sus4", "D"];
        let progression: Vec<_> = names
            .iter()
            .map(|name| {
                let chord = parse_chord(name).unwrap();
                let positions = calculate_positions(&chord, &STANDARD_TUNING);
                (chord, positions)
            })
            .collect();

        let path = std::env::temp_dir().join("triads_songs_test.pdf");
        generate_pdf(&path, Some("Test Song"), &progression).unwrap();
        let bytes = fs::read(&path).unwrap();
        assert!(bytes.starts_with(b"%PDF"));
        fs::remove_file(path).unwrap();
    }
}
