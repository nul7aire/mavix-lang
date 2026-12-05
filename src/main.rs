use std::env;
use std::fs;
use std::io::{self, Write};
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() > 2 {
        println!("Usage: mavix [script]");
        process::exit(64); // exit with code 64
    } else if args.len() == 2 {
        match run_file(&args[1]) {
            Ok(_) => process::exit(0),
            Err(msg) => {
                println!("Error: {}", msg);
                process::exit(1);
            }
        }
    } else {
        match run_prompt() {
            Ok(_) => process::exit(0),
            Err(msg) => {
                println!("ERROR: {}", msg);
                process::exit(1);
            }
        }
    }

    // dbg!(args);
}

fn run_file(path: &str) -> Result<(), String> {
    // read the buffer
    match fs::read_to_string(path) {
        Err(e) => return Err(format!("No file: {}", e)),
        Ok(contents) => return run(&contents),
    }
    // let _contents = fs::read_to_string(path).map_err(|e| format!("{}", e))?;
    // Ok(())
}

// for REPL mode
fn run_prompt() -> Result<(), String> {
    // taking user input
    let mut buffer = String::new();

    loop {
        print!("mavix > ");

        // flush stdout to ensure the prompt appears immediately
        io::stdout().flush().unwrap();

        // resets to empty after each iteration
        buffer.clear();

        // read the line from stdin into the buffer
        match io::stdin().read_line(&mut buffer) {
            Ok(_) => (),
            Err(_) => return Err(format!("Cannot read file.")),
        };

        // strip trailing newline from input
        let input = buffer.trim_end();

        // skip empty input (pressing enter)
        if input.is_empty() {
            continue;
        }

        match run(&input) {
            Ok(_) => (),
            Err(e) => return Err(format!("{}", e)),
        }
        /* println!("{}", buffer); */
    }
}

fn run(contents: &str) -> Result<(), String> {
    println!("{}", contents);
    Ok(())
}
