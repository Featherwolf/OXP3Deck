// SPDX-FileCopyrightText: 2026 Featherwolf
// SPDX-License-Identifier: MIT

//! sd_notify(3) without libsystemd: one datagram to $NOTIFY_SOCKET (a path, or "@name" for an
//! abstract socket). Only the safety task sends WATCHDOG=1, so a hung provider is killed by the
//! service manager and ExecStopPost restores the safe state.

use std::os::unix::net::UnixDatagram;

pub fn notify(state: &str) {
    if let Err(e) = send(state, false) {
        eprintln!("oxp3-hwd: sd_notify {state}: {e}");
    }
}

/// WATCHDOG=1 without blocking. The safety task sends it under the hardware lock, so a service
/// manager slow to read its socket must never hold the lock: a ping that would block is dropped
/// (Err, for the caller to log once it has released the lock) and the next tick sends another.
pub fn watchdog() -> std::io::Result<()> {
    send("WATCHDOG=1", true)
}

fn send(state: &str, nonblocking: bool) -> std::io::Result<()> {
    let Some(addr) = std::env::var_os("NOTIFY_SOCKET") else {
        return Ok(());
    };
    let addr = addr.to_string_lossy().into_owned();
    let sock = UnixDatagram::unbound()?;
    sock.set_nonblocking(nonblocking)?;
    if let Some(name) = addr.strip_prefix('@') {
        use std::os::linux::net::SocketAddrExt;
        let a = std::os::unix::net::SocketAddr::from_abstract_name(name.as_bytes())?;
        sock.send_to_addr(state.as_bytes(), &a)?;
    } else {
        sock.send_to(state.as_bytes(), &addr)?;
    }
    Ok(())
}
