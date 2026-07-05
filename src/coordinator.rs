use nix::sys::{ptrace, wait::{self, WaitStatus}};

use crate::PidOrChild;

pub enum Coordinator {
    Running(CoordinatorRunning),
    Paused(CoordinatorPaused),
    Done(CoordinatorDone),
}

impl Coordinator {
    pub fn new(child: PidOrChild) -> Self {
        CoordinatorRunning::new(child).wait_on_child_signal()
    }

    pub fn is_alive(&self) -> bool {
        match self {
            Self::Done(_) => false,
            _ => true,
        }
    }

    pub fn into_paused(self) -> CoordinatorPaused {
        match self {
            Self::Paused(paused) => paused,
            _ => panic!("Expected paused"),
        }
    }

    pub fn into_running(self) -> CoordinatorRunning {
        match self {
            Self::Running(running) => running,
            _ => panic!("Expected running"),
        }
    }
}

impl From<CoordinatorRunning> for Coordinator {
    fn from(value: CoordinatorRunning) -> Self {
        Self::Running(value)
    }
}

impl From<CoordinatorPaused> for Coordinator {
    fn from(value: CoordinatorPaused) -> Self {
        Self::Paused(value)
    }
}

impl From<CoordinatorDone> for Coordinator {
    fn from(value: CoordinatorDone) -> Self {
        Self::Done(value)
    }
}

pub struct CoordinatorRunning {
    pub child: PidOrChild,
}

impl CoordinatorRunning {
    pub fn new(
        child: PidOrChild,
    ) -> Self {
        Self {
            child,
        }
    }

    pub fn wait_on_child_signal(self) -> Coordinator {
        let wait_status = wait::waitpid(Some(self.child.pid()), None).unwrap();
        match wait_status {
            wait_status if is_done(wait_status) => {
                CoordinatorDone::new(
                    self.child,
                    wait_status,
                ).into()
            }
            wait_status => CoordinatorPaused::new(
                self.child,
                wait_status,
            ).into()
        }
    }
}

pub struct CoordinatorPaused {
    pub child: PidOrChild,
    pub wait_status: WaitStatus,
}

impl CoordinatorPaused {
    pub fn new(
        child: PidOrChild,
        wait_status: WaitStatus,
    ) -> Self {
        assert!(is_paused(wait_status));

        Self {
            child,
            wait_status,
        }
    }

    pub fn resume(self) -> Coordinator {
        ptrace::cont(self.child.pid(), None).unwrap();
        CoordinatorRunning::new(self.child).into()
    }
}

fn is_done(wait_status: WaitStatus) -> bool {
    matches!(
        wait_status,
        WaitStatus::Exited(_, _) | WaitStatus::Signaled(_, _, _)
    )
}

fn is_paused(wait_status: WaitStatus) -> bool {
    matches!(
        wait_status,
        WaitStatus::Stopped(_, _)
    )
}

pub struct CoordinatorDone {
    pub child: PidOrChild,
    pub wait_status: WaitStatus,
}

impl CoordinatorDone {
    pub fn new(
        child: PidOrChild,
        wait_status: WaitStatus,
    ) -> Self {
        assert!(is_done(wait_status));

        Self {
            child,
            wait_status,
        }
    }
}
