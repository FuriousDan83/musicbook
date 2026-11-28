use crate::chart_line::transpose_line;
use crate::chord::calculate_shift_index;
use crate::song::{ChartLine, Song};

#[derive(serde::Serialize)]
pub struct ChartSection {
    pub label: String,
    pub lines: Vec<ChartLine>,
}

pub fn build_chart(song: &Song, target_key: &str) -> Result<Vec<ChartSection>, String> {
    let shift = calculate_shift_index(&song.source_key, target_key)?;
    let mut sections = Vec::with_capacity(song.song_structure.len());
    for part_id in &song.song_structure {
        let part = song
            .lookup(part_id)
            .ok_or_else(|| format!("Unkown song part '{part_id}'"))?;

        let mut lines = Vec::with_capacity(part.lines.len());

        for (index, line) in part.lines.iter().enumerate() {
            let transposed = transpose_line(line, shift)
                .map_err(|error| format!("{} (line {}): {error}", part.label, index + 1))?;
            lines.push(transposed);
        }

        sections.push(ChartSection {
            label: part.label.clone(),
            lines,
        });
    }

    Ok(sections)
}