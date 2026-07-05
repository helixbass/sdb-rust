use std::io::{stdin, stdout, Write};

use crate::{Coordinator, PidOrChild};

pub struct CommandRunner {
    pub coordinator: Coordinator,
}

impl CommandRunner {
    pub fn new(coordinator: Coordinator) -> Self {
        Self {
            coordinator,
        }
    }

    pub fn run(self) -> ! {
        loop {
            self.read_and_execute_instruction();
        }
    }

    fn read_and_execute_instruction(&mut self) {
        assert!(matches!(&self.coordinator, Coordinator::Paused(_)));

        print!("sdb> ");
        stdout().flush().unwrap();

        let command = Command::parse(&read_line());

        match command {
            Command::Continue => {
                self.coordinator =
                    self.coordinator.into_paused().resume().into_running().wait_on_child_signal();
            }
        }
    }
}

fn read_line() -> String {
    let mut str = String::new();
    stdin().read_line(&mut str).unwrap();
    str
}

enum Command {
    Continue,
}

impl Command {
    pub fn parse(input: &str) -> Self {
        let words: Vec<_> = input.split_whitespace().collect();
        if words.len() != 1 {
            panic!("Expected single command");
        }
        if "continue".starts_with(words[0]) {
            return Self::Continue;
        }
        panic!("Unknown command: {input:?}");
    }
}
