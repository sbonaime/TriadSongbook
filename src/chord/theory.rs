#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToneDegree {
    Root,
    Third,
    Fifth,
    Other,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChordTone {
    pub pitch_class: u8,
    pub interval: u8,
    pub degree: ToneDegree,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chord {
    pub name: String,
    pub root_pc: u8,
    pub prefer_flats: bool,
    pub tones: Vec<ChordTone>,
}

pub fn pitch_name(pitch_class: u8, prefer_flats: bool) -> &'static str {
    let pitch_class = pitch_class % 12;
    if prefer_flats {
        match pitch_class {
            0 => "C",
            1 => "Db",
            2 => "D",
            3 => "Eb",
            4 => "E",
            5 => "F",
            6 => "Gb",
            7 => "G",
            8 => "Ab",
            9 => "A",
            10 => "Bb",
            11 => "B",
            _ => unreachable!(),
        }
    } else {
        match pitch_class {
            0 => "C",
            1 => "C#",
            2 => "D",
            3 => "D#",
            4 => "E",
            5 => "F",
            6 => "F#",
            7 => "G",
            8 => "G#",
            9 => "A",
            10 => "A#",
            11 => "B",
            _ => unreachable!(),
        }
    }
}
