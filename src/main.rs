use std::io::{self, Write};
use std::env;

fn main() {
    loop {
        io::stdout().flush().unwrap();
        let mut input = String::new();
        match io::stdin().read_line(&mut input) {
            Ok(0) => {
                println!("\nExiting shell.");
                break;
            }
            Ok(_) => {}
            Err(error) => {
                eprintln!("Error reading input: {}", error);
                continue;
            }
        }
        let args: Vec<&str> = input.split_whitespace().collect();
        if args.is_empty() {
            continue;
        }

        let command = args[0];
        if command == "type" {
            if args.len() > 1 {
                println!("{}", args[1]);
            } else {
                println!("type: missing argument");
            }
        }
        else if command == "pwd" {
            match env::current_dir() {
                Ok(path) => println!("{}", path.display()),
                Err(error) => eprintln!("pwd: {}", error),
            }
        }
        else if command == "exit" {
            println!("Exiting shell.");
            break;
        }
        else {
            println!("myshell: command not found: {}", command);
        }
    }
}
