use std::env;
use std::fs;

mod song;
mod chart_line;
mod chord;

use crate::chart_line::render_line;
use crate::chart_line::transpose_line;
use crate::chord::calculate_shift_index;

fn main() {

   let args: Vec<String> = env::args().collect();
   let file_path = &args[1];
      
   match load_song(&file_path) {
      Ok(song) => {
        println!("{}", song.song_title);
        let source_key = song.source_key.as_str();
        let target_key = match env::args().nth(2) {
            Some(arg) => arg,
            None => source_key.to_string()
        };

        let semitone_shift = match calculate_shift_index(&source_key, target_key.as_str()) {
            Ok(index) => index,
            Err(error) => {
                eprintln!("Transposition error - {error}");
                std::process::exit(1);
            }
        };
        println!("Calculated semiton shift - { }", semitone_shift);

        for part_id in &song.song_structure {
            println!("Part ID: {part_id}");

            match song.lookup(part_id) {
                Some(part) => {
                    println!("{}", part.label);
                    for line in &part.lines {
                        match transpose_line(line, semitone_shift) {
                            Ok(line) => {
                                let (c_line, l_line) = render_line(line);
                                println!("{}\n{}",c_line, l_line);
                            },
                            Err(error) => {
                                eprintln!("{error}");
                                std::process::exit(1)
                            }
                        };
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
