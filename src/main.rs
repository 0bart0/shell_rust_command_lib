use std::io::{self, Write};
use std::process::{Command, Stdio};

fn main() {
    loop {
        print!("rusty-shell> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            println!("Failed to read line");
            continue;
        }

        let input = input.trim();
        if input == "exit" {
            break;
        }
        if input.is_empty() {
            continue;
        }

        let mut parts = input.split_whitespace();
        let command = parts.next().unwrap();
        let args: Vec<&str> = parts.collect();

        let child = Command::new(command)
            .args(&args)
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .spawn();

        match child {
            Ok(mut handle) => {
                handle.wait().expect("Failed to wait on child");
            }
            Err(e) => println!("Failed to execute `{}`: {}", command, e),
        }
    }
}
