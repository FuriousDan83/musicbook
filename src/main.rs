use std::env;
use std::fs;

mod song;
mod chart_line;
mod chord;

use crate::chart_line::transpose_line;

fn main() {

   let args: Vec<String> = env::args().collect();
   let file_path = &args[1];

   match load_song(&file_path) {
      Ok(song) => {
        println!("{}", song.song_title);
        for part_id in &song.song_structure {
            println!("Part ID: {part_id}");

            match song.lookup(part_id) {
                Some(part) => {
                    println!("{}", part.label);
                    for line in &part.lines {
                        let trans_line = transpose_line(line, 0);
                        println!("Transposed line: {trans_line:?}")
                    }                 
                }
                None => eprintln!("Unknown song part '{part_id}'")
            }
        }
      }
      Err(error) => {
        eprintln!("Could not load '{file_path}': {error}");
        std::process::exit(1);
      }
    }
}

fn load_song(file_path: &String) -> Result<song::Song, Box<dyn std::error::Error>> {

   let contents = fs::read_to_string(file_path)?;
   let song: song::Song = serde_json::from_str(&contents)?;
   
   Ok(song)
}
