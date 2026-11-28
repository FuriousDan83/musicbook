use std::env;
use std::fs;

use musicbook::chart_line::render_line;
use musicbook::chart::build_chart;

fn main() {

   let args: Vec<String> = env::args().collect();
   let file_path = &args[1];
      
   match load_song(&file_path) {
      Ok(song) => {
        let source_key = song.source_key.as_str();
        let target_key = match env::args().nth(2) {
            Some(arg) => arg,
            None => source_key.to_string()
        };

        match build_chart(&song, target_key.as_str()) {
            Ok(sections) => {
                for section in sections {
                    println!("\n{}", section.label);

                    for line in section.lines {
                        let (chords, lyrics) = render_line(line);
                        println!("{chords}\n{lyrics}");
                    }
                }
            }
            Err(error) => {
                eprintln!("Could not build chart: {error}");
                std::process::exit(1);
            }
        }
      }
      Err(error) => {
        eprintln!("Could not load '{file_path}': {error}");
        std::process::exit(1);
      }
    }
}

fn load_song(file_path: &String) -> Result<musicbook::song::Song, Box<dyn std::error::Error>> {

   let contents = fs::read_to_string(file_path)?;
   let song: musicbook::song::Song = serde_json::from_str(&contents)?;
   
   Ok(song)
}
