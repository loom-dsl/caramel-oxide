// Copyright (C) 2026 Petar Djukic
// SPDX-License-Identifier: GPL-3.0-only
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, version 3 of the License.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.

//! A program that runs, and the process group it leads.

use std::convert::Infallible;
use std::future::pending;
use std::io;
use std::os::fd::OwnedFd;
use std::pin::pin;
use std::process::Stdio;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use caramel_oxide::engine::exec::ExecEnd;
use rustix::process::{Pid, Signal, kill_process_group};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::unix::pipe::Receiver;
use tokio::process::{Child, Command};
use tokio::time::{sleep, timeout};

use crate::bounds::{Bounds, Stopped};

/// How long the output of a program that ended is waited for while another
/// process holds it. agent-kernel still took the output of one that held it for
/// 2.9 seconds, and not that of one that did for 3.3 (srd024-the-tool-kinds
/// R1.10).
const HELD: Duration = Duration::from_secs(3);

/// How often a group is killed at most. The processes of a group end at once,
/// but where nothing reads the status of an orphan, as in a container without
/// an init process, the group never empties.
const KILLS: u32 = 100;
const BETWEEN_KILLS: Duration = Duration::from_millis(10);

/// Held while a process is started. macOS opens a pipe and marks it as not to
/// be inherited in two steps, so a process that another thread starts between
/// them would hold this one's output.
static START: Mutex<()> = Mutex::new(());

/// Which of its two outputs a program's output is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Captured {
    /// Standard output and standard error, as one stream in the order the
    /// program wrote them (srd024-the-tool-kinds R1.6).
    Both,
    /// Standard error alone.
    Error,
    /// Standard output alone.
    Output,
}

/// A program that was started. When it is dropped before its end, its process
/// group is killed.
#[derive(Debug)]
pub(crate) struct Program {
    child: Child,
    group: Group,
    output: Receiver,
}

/// How a program ended.
#[derive(Debug)]
pub(crate) struct Ended {
    /// Its exit status, or `None` when a signal ended it.
    pub status: Option<i32>,
    /// Whether the host ended a process that still held its output.
    pub held: bool,
    /// What was written.
    pub output: Vec<u8>,
}

impl From<Ended> for ExecEnd {
    fn from(ended: Ended) -> Self {
        let Ended {
            status,
            held,
            output,
        } = ended;
        match status {
            None => Self::Killed { output },
            Some(status) if held => Self::Held { status, output },
            Some(status) => Self::Exited { status, output },
        }
    }
}

impl Program {
    /// Starts the program of `command` as the leader of a process group.
    pub fn start(mut command: Command, captured: Captured) -> io::Result<Self> {
        let _start = START.lock().unwrap_or_else(PoisonError::into_inner);
        let (output, written) = io::pipe()?;
        let output = Receiver::from_owned_fd(OwnedFd::from(output))?;
        let (stdout, stderr) = match captured {
            Captured::Both => (written.try_clone()?.into(), written.into()),
            Captured::Error => (Stdio::null(), written.into()),
            Captured::Output => (written.into(), Stdio::null()),
        };
        // `command` is dropped at the end, and the pipe's writing ends in it.
        let child = command
            .process_group(0)
            .stdout(stdout)
            .stderr(stderr)
            .spawn()?;
        Ok(Self {
            group: Group::led_by(&child),
            child,
            output,
        })
    }

    /// Waits for the program's end and for its whole output, while it reads
    /// `input`. What it started and left behind goes on, unless it holds the
    /// output for too long.
    ///
    /// When `bounds` are reached first, or the output is held for too long,
    /// every process of the group has been ended.
    pub async fn end(mut self, input: &[u8], bounds: &Bounds<'_>) -> Result<Ended, Stopped> {
        let mut output = Vec::new();
        let ended = bounds.within(self.wait(input, &mut output)).await;
        match ended {
            Ok((_, false)) => self.group.release(),
            Ok(_) | Err(_) => self.kill().await,
        }
        ended.map(|(status, held)| Ended {
            status,
            held,
            output,
        })
    }

    /// Waits as [`Program::end`] does, for a program without an input that ends
    /// what it has started when it is asked to end. When `bounds` are reached
    /// first, its group gets SIGTERM and `grace` to end in, and whatever is left
    /// of it then is killed. Returns what was reached beside the end, whose
    /// status is none for a program that had to be killed.
    pub async fn end_in(
        mut self,
        bounds: &Bounds<'_>,
        grace: Duration,
    ) -> (Ended, Option<Stopped>) {
        let mut output = Vec::new();
        let group = self.group.leader;
        let (ended, stopped) = {
            let mut wait = pin!(self.wait(&[], &mut output));
            match bounds.within(&mut wait).await {
                Ok(ended) => (Some(ended), None),
                Err(stopped) => {
                    signal_group(group, Signal::TERM);
                    (timeout(grace, wait).await.ok(), Some(stopped))
                }
            }
        };
        let (status, held) = ended.unwrap_or((None, true));
        if held || stopped.is_some() {
            self.kill().await;
        } else {
            self.group.release();
        }
        let ended = Ended {
            status,
            held,
            output,
        };
        (ended, stopped)
    }

    /// Returns the exit status, or `None` without one, and whether the output
    /// was held for too long. What was read is in `output`, also when the future
    /// is dropped.
    async fn wait(&mut self, input: &[u8], output: &mut Vec<u8>) -> (Option<i32>, bool) {
        let stdin = self.child.stdin.take();
        // The input is written beside everything else, and nothing waits for
        // it: a program that does not read it is no failure (R1.5).
        let write = async {
            if let Some(mut stdin) = stdin {
                let _ = stdin.write_all(input).await;
            }
            pending::<Infallible>().await
        };
        let end = async {
            let mut read = pin!(read_all(&mut self.output, output));
            let mut closed = false;
            let status = loop {
                tokio::select! {
                    status = self.child.wait() => break status,
                    () = &mut read, if !closed => closed = true,
                }
            };
            let held = !closed && timeout(HELD, read).await.is_err();
            // A status that the system does not give is none, too.
            (status.ok().and_then(|status| status.code()), held)
        };
        tokio::select! {
            end = end => end,
            never = write => match never {},
        }
    }

    /// Ends every process of the group and waits until none is left.
    async fn kill(&mut self) {
        self.group.kill();
        // The system keeps the leader in the group until its status is read.
        let _ = self.child.wait().await;
        // macOS signals the processes of a group one after another and misses
        // one that is just being started, so once is not enough.
        for _ in 0..KILLS {
            if !self.group.kill() {
                return;
            }
            sleep(BETWEEN_KILLS).await;
        }
    }
}

/// Reads until every process has closed the output. What was read stays in
/// `output` when the future is dropped.
async fn read_all(pipe: &mut Receiver, output: &mut Vec<u8>) {
    // A pipe that cannot be read has nothing more to give.
    while pipe.read_buf(output).await.is_ok_and(|read| read > 0) {}
}

/// Sends `signal` to the group `leader` leads, and says whether there was one.
fn signal_group(leader: Option<Pid>, signal: Signal) -> bool {
    leader.is_some_and(|leader| kill_process_group(leader, signal).is_ok())
}

/// The process group of a program, which is killed when this is dropped.
#[derive(Debug)]
struct Group {
    leader: Option<Pid>,
}

impl Group {
    fn led_by(child: &Child) -> Self {
        let id = child.id().and_then(|id| i32::try_from(id).ok());
        Self {
            leader: id.and_then(Pid::from_raw),
        }
    }

    /// Leaves the processes of the group alone.
    fn release(&mut self) {
        self.leader = None;
    }

    /// Kills every process of the group, and says whether there was one.
    fn kill(&self) -> bool {
        signal_group(self.leader, Signal::KILL)
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        self.kill();
    }
}
