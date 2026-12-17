mod cli;
use cli::cli;
use std::io;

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
