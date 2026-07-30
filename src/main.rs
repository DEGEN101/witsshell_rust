use std::fs::File;
use std::io::{Read, Write, stdin, stdout};
use std::process::exit;
use std::{env, process};

use witsshell_rust::{ShellMode, run};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() > 2 {
        eprintln!("[!]Usage:");
        eprintln!("\tInteractive Mode: ./witsshell");
        eprintln!("\tBatch Mode: ./witsshell <path_to_file>");
        exit(1);
    }

    let mode = if args.len() == 2 {
        ShellMode::Batch
    } else {
        ShellMode::Interactive
    };

    match mode {
        ShellMode::Batch => {
            let filename = &args[1];
            let mut file = File::open(&filename).unwrap_or_else(|error| {
                println!("[!] Failed to open '{}': {}", filename, error);
                process::exit(1);
            });

            let mut contents = String::new();
            file.read_to_string(&mut contents)
                .expect("[!] Something went wrong while reading file");

            for line in contents.split('\n') {
                if line.contains("exit") {
                    break;
                }
                run(&line);
            }
        }
        ShellMode::Interactive => loop {
            print!("witsshell> ");
            let _ = stdout().flush().expect("[!] Issue while flushing");

            let mut line = String::new();
            stdin()
                .read_line(&mut line)
                .expect("[!] Issue reading line");

            if line.contains("exit") {
                break;
            }

            run(&line);
        },
    }
}
