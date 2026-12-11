use std::fs::File;
use std::path::Path;
mod world;
mod cli;
use cli::cli;
use std::io;

fn bro() {
    let json_path = Path::new("data.json");
    let _file = File::open(json_path);
    //println!("{file}");
}

fn main() {
    let mut user_input = String::new();
    io::stdin()
        .read_line(&mut user_input)
        .expect("Failed to read line");
    match cli(user_input.trim()){
        Ok(message) => println!("{message}"),
        Err(message) => println!("{message}")
    };
}
