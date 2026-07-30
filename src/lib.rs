pub mod linked_list;
use std::process::{Command, Stdio};

pub enum ShellMode {
    Interactive,
    Batch,
}

pub fn execute(cmd_line: &mut linked_list::SinglyLinkedList) {
    let cmd = cmd_line
        .pop_front()
        .expect("[!] Expect that command line is non-empty");

    let output = Command::new(&cmd)
        .args(cmd_line.to_vec())
        .stdout(Stdio::piped())
        .output()
        .unwrap();

    let stdout = String::from_utf8(output.stdout).unwrap();
    print!("{}", stdout);
}

pub fn run(line: &str) {
    for _str in line.split('&') {
        let clean_str = _str.trim();
        if clean_str.len() <= 0 {
            continue;
        };

        let mut cmd_line = linked_list::SinglyLinkedList::new();
        for sub_str in clean_str.split(&[' ', '\t'][..]) {
            let clean_sub_str = sub_str.trim();
            if clean_sub_str.len() <= 0 {
                continue;
            }

            cmd_line.push_back(String::from(clean_sub_str));
        }

        execute(&mut cmd_line);
    }
}
