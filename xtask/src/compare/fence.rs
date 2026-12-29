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

//! What keeps the suite on this machine.
//!
//! A word names `api.github.com` in its REST definition, and a test of the suite
//! rewrites that to its stand-in. A test that did not would reach GitHub. So the
//! suite runs where the operating system refuses every connection that leaves
//! the machine, to each process it starts, whatever engine or tool that is. The
//! fence is tried before the first test, and the command ends if it has a hole.

use std::io::ErrorKind;
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};

/// macOS' program that runs another one under a policy.
const SANDBOX: &str = "/usr/bin/sandbox-exec";

/// The policy: no connection but to this machine itself, and no name looked up,
/// since the resolver is reached over a socket too.
const POLICY: &str = "(version 1)\n\
    (allow default)\n\
    (deny network-outbound)\n\
    (allow network-outbound (remote ip \"localhost:*\"))\n";

/// Linux's program that runs another one in a network of its own, which has only
/// the loopback device, and that one is down at first.
const UNSHARE: &str = "unshare";
const UNSHARE_FLAGS: [&str; 3] = ["--user", "--map-root-user", "--net"];
const LOOPBACK_UP: &str = "ip link set lo up && exec \"$@\"";

/// An address that is in no network (RFC 5737). The trial sends nothing: to
/// connect a datagram socket only asks the system whether it may.
const OUTSIDE: SocketAddr = SocketAddr::new(std::net::IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)), 443);

/// The fence of the operating system this runs on.
#[derive(Debug, Clone, Copy)]
pub enum Fence {
    Sandbox,
    Namespace,
}

impl Fence {
    /// Finds the fence of this operating system.
    ///
    /// # Errors
    ///
    /// Returns an error where there is none, since the suite then does not run.
    pub fn find() -> Result<Self> {
        if cfg!(target_os = "macos") {
            ensure!(Path::new(SANDBOX).exists(), "there is no {SANDBOX}");
            Ok(Self::Sandbox)
        } else if cfg!(target_os = "linux") {
            Ok(Self::Namespace)
        } else {
            bail!("the comparison keeps the suite off the network on macOS and Linux only")
        }
    }

    /// The command that runs `program` behind the fence.
    pub fn command(self, program: &Path) -> Command {
        match self {
            Self::Sandbox => {
                let mut command = Command::new(SANDBOX);
                command.args(["-p", POLICY]).arg(program);
                command
            }
            Self::Namespace => {
                let mut command = Command::new(UNSHARE);
                command
                    .args(UNSHARE_FLAGS)
                    .args(["sh", "-c", LOOPBACK_UP, "sh"])
                    .arg(program);
                command
            }
        }
    }

    /// Starts `this_program` behind the fence to try it ([`try_from_behind`]).
    ///
    /// # Errors
    ///
    /// Returns an error when the fence lets a connection out or none in.
    pub fn hold(self, this_program: &Path) -> Result<()> {
        let output = self
            .command(this_program)
            .arg(TRIAL)
            .output()
            .with_context(|| format!("starting the fence {self:?}"))?;
        ensure!(
            output.status.success(),
            "the suite could reach another machine, or not its own stand-ins: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
        Ok(())
    }
}

/// The hidden subcommand that [`Fence::hold`] starts.
pub const TRIAL: &str = "try-the-fence";

/// Fails unless this process is refused a connection to another machine and can
/// make one to this machine.
///
/// # Errors
///
/// Returns an error naming which of the two does not hold.
pub fn try_from_behind() -> Result<()> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).context("no local listener")?;
    TcpStream::connect(listener.local_addr()?).context("no connection to this machine")?;
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
    match socket.connect(OUTSIDE) {
        Ok(()) => bail!("a connection to {OUTSIDE} is allowed"),
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::PermissionDenied | ErrorKind::NetworkUnreachable
            ) =>
        {
            Ok(())
        }
        Err(error) => Err(error).context("a connection to another machine failed otherwise"),
    }
}
