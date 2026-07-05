use std::path::Path;
use std::process::{self, Child};
use std::os::unix::process::CommandExt;

use nix::{sys::{ptrace, wait}, unistd::Pid};

#[derive(Debug)]
pub enum PidOrChild {
    Pid(Pid),
    Child(Child)
}

impl PidOrChild {
    pub fn pid(&self) -> Pid {
        match self {
            Self::Pid(pid) => *pid,
            Self::Child(child) => Pid::from_raw(i32::try_from(child.id()).unwrap()),
        }
    }
}

impl From<Pid> for PidOrChild {
    fn from(value: Pid) -> Self {
        Self::Pid(value)
    }
}

impl From<Child> for PidOrChild {
    fn from(value: Child) -> Self {
        Self::Child(value)
    }
}

pub fn exec_binary_and_set_to_traceme(path_to_binary: &Path) -> Child {
    let mut command = process::Command::new(path_to_binary);

    // SAFETY: no idea?
    unsafe {
        command.pre_exec(|| {
            ptrace::traceme().unwrap();

            Ok(())
        });
    }

    command.spawn().unwrap()
}

pub fn attach_to(pid: Pid) {
    ptrace::attach(*pid).unwrap();
}
