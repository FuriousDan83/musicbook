
use crate::song::{Chord, ChordPiece::{self, Bassnote, Root}};

const CHROMATIC_SCALE: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F",
    "F#", "G", "G#", "A", "A#", "B",
];

pub fn parse_chord(input_chord: &str) -> Chord {
    let mut pieces: Vec<ChordPiece> = Vec::new();

    let (body, bass) = match input_chord.split_once('/') {
        Some((body, bass)) => (body, Some(bass)),
        None => (input_chord, None)
    };

    let split_idx = match body.chars().nth(1) {
        Some(c @ ('#' | 'b' | '♯' | '♭')) => 1 + c.len_utf8(),
        _ => 1
    };
        
    let (root, suffix) = body.split_at(split_idx);

    let chord = vec![
        ChordPiece::Root(root.to_owned()),
        ChordPiece::Suffix(suffix.to_owned()),
        ChordPiece::Bassnote(bass.map(str::to_owned))
    ];

    chord
}

pub fn transpose_chord(input_chord: &Chord, semitone_shift: isize) -> Result<Chord, String> {
    input_chord
        .iter()
        .map(|piece| match piece {
            ChordPiece::Root(root) => {
                transpose_note(root, semitone_shift).map(ChordPiece::Root)
            }
            ChordPiece::Suffix(suffix) => Ok(ChordPiece::Suffix(suffix.clone())),
            ChordPiece::Bassnote(bass) => bass
                .as_deref()
                .map(|note| transpose_note(note, semitone_shift))
                .transpose()
                .map(ChordPiece::Bassnote),
        })
        .collect()
}

fn transpose_note(note: &str, semitone_shift: isize) -> Result<String, String> {
    let spelling = note.replace('♯', "#").replace('♭', "b");
    let lookup_name = match spelling.as_str() {
        "Cb" => "B",
        "Db" => "C#",
        "Eb" => "D#",
        "Fb" => "E",
        "Gb" => "F#",
        "Ab" => "G#",
        "Bb" => "A#",
        "B#" => "C",
        "E#" => "F",
        name => name,
    };

    let index = CHROMATIC_SCALE
        .iter()
        .position(|&name| name == lookup_name)
        .ok_or_else(|| format!("Unknown note '{note}'"))?;

    let scale_len = CHROMATIC_SCALE.len() as isize;
    let shift = semitone_shift.rem_euclid(scale_len);
    let shifted_index = (index as isize + shift).rem_euclid(scale_len) as usize;

    Ok(CHROMATIC_SCALE[shifted_index].to_owned())
}

pub fn format_chord(chord: &Chord) -> String {
    let mut formatted_chord = String::new();

    for piece in chord {
        match piece {
            ChordPiece::Root(root) => formatted_chord.push_str(root),
            ChordPiece::Suffix(suffix) => formatted_chord.push_str(suffix),
            ChordPiece::Bassnote(Some(bass)) => {
                formatted_chord.push_str("/");
                formatted_chord.push_str(bass);
            },
            ChordPiece::Bassnote(None) => {}
        }
    };    

    formatted_chord
}