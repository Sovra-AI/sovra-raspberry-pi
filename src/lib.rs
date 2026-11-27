//! `sovra-pi` runs on a Raspberry Pi and offers its health, logs, pins, buses, camera and
//! project tests as tools: over MCP (`sovra-pi serve`) or one at a time from a terminal
//! (`sovra-pi call`). Tools that only look are marked read-only; every tool that changes
//! the Pi is marked so the client asks the person first.

pub mod boards;
pub mod bound;
#[cfg(test)]
mod fake;
mod hardware;
pub mod parse;
pub mod pinout;
pub mod pins;
pub mod server;
pub mod system;
pub mod tools;
