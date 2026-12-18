//! The runner owns threads and PTYs. Clients (IDE, CLI) attach over a socket or an SSH pipe

mod adapters;
mod agent;
mod archive;
pub mod conn;
pub mod daemon;
mod done;
mod review;
mod saved;
mod server;
mod state;

pub use state::Runner;

#[cfg(test)]
mod tests;
