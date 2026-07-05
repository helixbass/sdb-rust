use std::path::PathBuf;

use clap::{Parser, Args};
use nix::unistd::Pid;

use sdb_rust::{Coordinator, CommandRunner, attach_to, exec_binary_and_set_to_traceme, PidOrChild};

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

fn launch_or_attach(args: &Arguments) -> PidOrChild {
    match &args.process {
        Process::Pid(pid) => {
            attach_to(*pid);
            (*pid).into()
        }
        Process::PathToBinary(path_to_binary) => exec_binary_and_set_to_traceme(path_to_binary).into(),
    }
}


fn main() {
    let args: Arguments = ArgsStruct::parse().into();

    let pid = launch_or_attach(&args);

    // println!("pid: {pid:#?}");

    let coordinator = Coordinator::new(pid);

    CommandRunner::new(coordinator).run();
}
