use std::fs::File;
use std::io::{Read, Write, stdin, stdout};
use std::process::exit;
use std::sync::{Arc, RwLock};
use std::{env, process};

use witsshell_rust::linked_list::SinglyLinkedList;
use witsshell_rust::{ShellMode, invoke_error, run};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() > 2 {
        invoke_error();
        exit(1);
    }

    let mut paths = SinglyLinkedList::new();
    paths.push_back(String::from("/bin/"));
    let paths = Arc::new(RwLock::new(paths));

    let mode = if args.len() == 2 {
        ShellMode::Batch
    } else {
        ShellMode::Interactive
    };

    match mode {
        ShellMode::Batch => {
            let mut file = File::open(&args[1]).unwrap_or_else(|_| {
                invoke_error();
                process::exit(1);
            });

            let mut contents = String::new();
            file.read_to_string(&mut contents).unwrap_or_else(|_| {
                invoke_error();
                process::exit(1);
            });

            for line in contents.split('\n') {
                run(&line, Arc::clone(&paths));
            }
        }
        ShellMode::Interactive => loop {
            print!("witsshell> ");
            let _ = stdout().flush().expect("[!] Issue while flushing");

            let mut line = String::new();
            stdin()
                .read_line(&mut line)
                .expect("[!] Issue reading line");

            run(&line, Arc::clone(&paths));
        },
    }
}
