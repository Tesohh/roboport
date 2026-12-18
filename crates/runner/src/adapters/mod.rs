//! Adapters add the hooks, plugin or extension of one harness
//!
//! Each adapter makes the harness write OSC 7701 status codes to the pane terminal.
//! `ROBOPORT_TTY` holds the pane TTY path, so the same code works on the host and in a DevVM

mod claude;

use roboport_core::config::HarnessKind;

/// Adds the adapter of `kind` to the command; a kind with no adapter leaves it as it is
pub fn wrap(kind: HarnessKind, argv: Vec<String>) -> Vec<String> {
    match kind {
        HarnessKind::Claude => claude::wrap(argv),
        _ => argv,
    }
}
