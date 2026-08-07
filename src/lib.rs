pub mod linked_list;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::sync::{Arc, RwLock};
use std::{
    env,
    path::Path,
    process::{Command, exit},
    thread,
};

use crate::linked_list::SinglyLinkedList;

pub enum ShellMode {
    Interactive,
    Batch,
}

pub fn invoke_error() {
    eprintln!("An error has occurred");
}

pub fn split_to_list(line: &str, delimiters: &[char]) -> SinglyLinkedList {
    let mut list = SinglyLinkedList::new();
    for part in line.split(&delimiters[..]) {
        let clean_part = part.trim();
        if clean_part.len() <= 0 {
            continue;
        };
        list.push_back(clean_part.to_string());
    }
    list
}

pub fn run(line: &str, paths: Arc<RwLock<SinglyLinkedList>>) {
    let mut cmd_lines = split_to_list(line, &['&']);
    let mut handlers = Vec::new();

    while cmd_lines.size() > 0 {
        let sub_line = cmd_lines.pop_front().unwrap();

        let mut temp_list = split_to_list(&sub_line, &['>']);

        // Check if we are redirecting the output to a file
        let (cmd_str, output_file) = if sub_line.contains('>') {
            if temp_list.size() != 2 {
                invoke_error();
                break;
            }

            let cmd_line = temp_list.pop_front().unwrap();
            let mut filenames = split_to_list(&temp_list.pop_front().unwrap(), &[' ', '\t']);

            if filenames.size() > 1 {
                invoke_error();
                break;
            }

            let file = OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(&filenames.pop_front().unwrap())
                .unwrap_or_else(|_| {
                    invoke_error();
                    exit(1);
                });
            (cmd_line, Option::Some(file))
        } else {
            (temp_list.pop_front().unwrap(), Option::None)
        };

        let cmd_line = split_to_list(&cmd_str, &[' ', '\t']);

        let paths = Arc::clone(&paths);

        let handler = thread::spawn(move || {
            execute(cmd_line, paths, output_file);
        });

        handlers.push(handler);
    }

    for handler in handlers {
        handler.join().unwrap();
    }
}

pub fn execute(
    mut cmd_line: SinglyLinkedList,
    paths: Arc<RwLock<SinglyLinkedList>>,
    mut output_file: Option<File>,
) {
    let cmd = cmd_line
        .pop_front()
        .expect("[!] Expect that command line is non-empty");

    if cmd == "exit" {
        if cmd_line.size() != 0 {
            invoke_error();
        }
        exit(0);
    } else if cmd == "path" {
        let mut paths = paths.write().unwrap();

        if cmd_line.size() == 0 {
            paths.clear();
        }
        while let Some(mut directory) = cmd_line.pop_front() {
            directory.push('/');
            paths.push_back(directory);
        }
    } else if cmd == "cd" {
        if cmd_line.size() != 1 {
            invoke_error();
        } else {
            let new_directory = cmd_line.pop_front().unwrap();
            env::set_current_dir(&Path::new(&new_directory)).unwrap_or_else(|_| {
                invoke_error();
            });
        }
    } else {
        let mut paths_clone = {
            let paths = paths.read().unwrap();
            paths.clone()
        };
        let mut program_run = false;

        while let Some(_path) = paths_clone.pop_front()
            && !program_run
        {
            let program_path = format!("{}{}", &_path, &cmd);
            let result = Command::new(program_path).args(cmd_line.to_vec()).output();

            match result {
                Ok(output) => {
                    program_run = true;

                    if !output.status.success() {
                        let error_message = String::from_utf8(output.stderr).unwrap();
                        let error_message = error_message.trim_start_matches(&_path);

                        if let Some(ref mut file) = output_file {
                            write!(file, "{}", error_message).expect("An error has occurred");
                        } else {
                            eprint!("{}", error_message);
                        }
                    } else {
                        let exec_output = String::from_utf8(output.stdout).unwrap();

                        if let Some(ref mut file) = output_file {
                            write!(file, "{}", exec_output).expect("An error has occurred");
                        } else {
                            print!("{}", exec_output);
                        }
                    }
                }
                _ => {}
            }
        }

        if !program_run {
            invoke_error();
        }
    }
}
