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
        // Codex sends OSC 9 notifications when it waits for approval
        HarnessKind::Codex => insert_args(
            argv,
            &["-c", r#"tui.notification_method="osc9""#, "-c", r#"tui.notification_condition="always""#],
        ),
        _ => argv,
    }
}

/// Environment variables that the adapter of `kind` sets
pub fn env(kind: HarnessKind) -> Vec<(String, String)> {
    match kind {
        // Pi reports its state with OSC 7501; this turns the report on with no terminal query
        HarnessKind::Pi => vec![("PI_PROGRAM_STATUS".into(), "1".into())],
        _ => Vec::new(),
    }
}

/// Puts `args` right after the program name
fn insert_args(mut argv: Vec<String>, args: &[&str]) -> Vec<String> {
    let at = argv.len().min(1);
    argv.splice(at..at, args.iter().map(|a| a.to_string()));
    argv
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generic_is_not_changed() {
        let argv = vec!["x".to_string(), "--a".into()];
        assert_eq!(wrap(HarnessKind::Generic, argv.clone()), argv);
        assert_eq!(wrap(HarnessKind::Pi, argv.clone()), argv);
        assert!(env(HarnessKind::Generic).is_empty());
    }

    #[test]
    fn pi_turns_on_program_status() {
        assert_eq!(env(HarnessKind::Pi), [("PI_PROGRAM_STATUS".to_string(), "1".to_string())]);
    }

    #[test]
    fn codex_gets_notification_settings_after_the_program() {
        let w = wrap(HarnessKind::Codex, vec!["codex".into(), "resume".into()]);
        assert_eq!(w[0], "codex");
        assert_eq!(w[1], "-c");
        assert!(w[2].contains("osc9"));
        assert_eq!(w.last().unwrap(), "resume");
    }
}
