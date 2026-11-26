use anyhow::Result;
use std::io::{self, Write};

use crate::chord::parser::parse_chord;

pub fn collect_chords() -> Result<Vec<String>> {
    let mut chords = Vec::new();
    loop {
        print!("Enter a chord{}: ", if chords.is_empty() { "" } else { " (or press ENTER to generate the PDF)" });
        io::stdout().flush()?;
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim();
        if input.is_empty() {
            break;
        }
        match parse_chord(input) {
            Ok(_) => chords.push(input.to_string()),
            Err(error) => println!("Invalid chord: {input} ({error}). Please try again."),
        }
    }
    Ok(chords)
}
