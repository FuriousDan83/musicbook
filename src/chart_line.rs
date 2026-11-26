
use crate::chord::{format_chord, parse_chord, transpose_chord};
use crate::song::{ChartLine, LinePiece};

pub fn parse_line(mut remaining: &str) -> ChartLine {
    let mut pieces = Vec::new();

    while let Some((before, after_open)) = remaining.split_once('[') {
        let Some((chord, after_close)) = after_open.split_once(']') else {
            break;
        };

        if !before.is_empty() {
            pieces.push(LinePiece::Lyric(before.to_owned()));
        }

        pieces.push(LinePiece::Chord(chord.to_owned()));
        remaining = after_close;
    }

    if !remaining.is_empty() {
        pieces.push(LinePiece::Lyric(remaining.to_owned()));
    }

    pieces
}

pub fn transpose_line(line: &str, semitone_shift: isize) -> Result<ChartLine, String> {
    let chart_line = parse_line(line);
    chart_line
        .iter()
        .map(|piece| match piece {
            LinePiece::Chord(chord) => {
                transpose_chord(&parse_chord(chord), semitone_shift).
                map(|transposed| LinePiece::Chord(format_chord(&transposed)))
            }
            LinePiece::Lyric(lyric) => Ok(LinePiece::Lyric(lyric.clone()))

        })
        .collect()
}
