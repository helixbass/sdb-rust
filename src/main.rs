use std::path::{PathBuf, Path};
use std::process::{Command, Child};
use std::os::unix::process::CommandExt;

use clap::{Parser, Args};
use nix::{sys::ptrace, unistd::Pid};

#[derive(Parser)]
struct ArgsStruct {
    #[command(flatten)]
    pub process: ProcessStruct,
}

#[derive(Args)]
#[group(required = true, multiple = false)]
struct ProcessStruct {
    pub path_to_binary: Option<PathBuf>,

    #[arg(short)]
    pub pid: Option<u32>,
}

struct Arguments {
    pub process: Process,
}

impl From<ArgsStruct> for Arguments {
    fn from(value: ArgsStruct) -> Self {
        Self {
            process: value.process.into(),
        }
    }
}

enum Process {
    PathToBinary(PathBuf),
    Pid(Pid),
}

impl From<ProcessStruct> for Process {
    fn from(value: ProcessStruct) -> Self {
        match value.path_to_binary {
            Some(path_to_binary) => {
                assert!(value.pid.is_none());
                Self::PathToBinary(path_to_binary)
            }
            None => Self::Pid(Pid::from_raw(i32::try_from(value.pid.unwrap()).unwrap())),
        }
    }
}

#[derive(Debug)]
enum PidOrChild {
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

fn launch_or_attach(args: &Arguments) -> PidOrChild {
    match &args.process {
        Process::Pid(pid) => {
            ptrace::attach(*pid).unwrap();
            (*pid).into()
        }
        Process::PathToBinary(path_to_binary) => exec_binary_and_set_to_traceme(path_to_binary).into(),
    }
}

fn exec_binary_and_set_to_traceme(path_to_binary: &Path) -> Child {
    let mut command = Command::new(path_to_binary);

    // SAFETY: no idea?
    unsafe {
        command.pre_exec(|| {
            ptrace::traceme().unwrap();

            Ok(())
        });
    }

    command.spawn().unwrap()
}


fn main() {
    let args: Arguments = ArgsStruct::parse().into();

    let pid = launch_or_attach(&args);

    println!("pid: {pid:#?}");
}
