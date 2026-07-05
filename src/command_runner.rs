use std::io::{stdin, stdout, Write};

use crate::Coordinator;

pub struct CommandRunner {
    coordinator: Option<Coordinator>,
}

impl CommandRunner {
    pub fn new(coordinator: Coordinator) -> Self {
        Self {
            coordinator: Some(coordinator),
        }
    }

    pub fn run(mut self) -> ! {
        loop {
            self.read_and_execute_instruction();
        }
    }

    pub fn coordinator(&self) -> &Coordinator {
        self.coordinator.as_ref().unwrap()
    }

    pub fn coordinator_mut(&mut self) -> &mut Coordinator {
        self.coordinator.as_mut().unwrap()
    }

    fn set_coordinator(&mut self, coordinator: Coordinator) {
        self.coordinator = Some(coordinator);
    }

    fn take_coordinator(&mut self) -> Coordinator {
        self.coordinator.take().unwrap()
    }

    fn replace_coordinator(&mut self, replacer: impl FnOnce(Coordinator) -> Coordinator) {
        let coordinator = self.take_coordinator();
        self.set_coordinator(replacer(coordinator));
    }

    fn read_and_execute_instruction(&mut self) {
        assert!(matches!(self.coordinator(), Coordinator::Paused(_)));

        print!("sdb> ");
        stdout().flush().unwrap();

        let command = Command::parse(&read_line());

        match command {
            Command::Continue => {
                self.replace_coordinator(|coordinator|
                    coordinator.into_paused().resume().into_running().wait_on_child_signal()
                );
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
