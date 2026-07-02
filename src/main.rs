use std::path::PathBuf;

use clap::{Parser, Args};

type Pid = u32;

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
    pub pid: Option<Pid>,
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
            None => Self::Pid(value.pid.unwrap()),
        }
    }
}

fn main() {
    let args: Arguments = ArgsStruct::parse().into();
}
