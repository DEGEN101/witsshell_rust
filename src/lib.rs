pub mod linked_list;
use std::{
    env,
    path::Path,
    process::{Command, exit},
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

pub fn run(line: &str, paths: &mut SinglyLinkedList) {
    let mut cmd_lines = split_to_list(line, &['&']);

    while cmd_lines.size() > 0 {
        let sub_line = &cmd_lines.pop_front().unwrap();
        let mut cmd_line = split_to_list(&sub_line, &[' ', '\t']);

        execute(&mut cmd_line, paths);
    }
}

pub fn execute(cmd_line: &mut SinglyLinkedList, paths: &mut SinglyLinkedList) {
    let cmd = cmd_line
        .pop_front()
        .expect("[!] Expect that command line is non-empty");

    if cmd == "exit" {
        if cmd_line.size() != 0 {
            invoke_error();
        }
        exit(0);
    } else if cmd == "path" {
        if cmd_line.size() == 0 {
            paths.clear();
        }
        while let Some(directory) = cmd_line.pop_front() {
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
        let mut paths_clone = paths.clone();
        let mut program_run = false;

        while let Some(_path) = paths_clone.pop_front() {
            let program_path = format!("{}{}", &_path, &cmd);
            let result = Command::new(program_path).args(cmd_line.to_vec()).output();

            match result {
                Ok(output) => {
                    program_run = true;

                    if !output.status.success() {
                        let error_message = String::from_utf8(output.stderr).unwrap();
                        eprint!("{}", error_message.trim_start_matches(&_path));
                    } else {
                        let exec_output = String::from_utf8(output.stdout).unwrap();
                        print!("{}", exec_output);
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
