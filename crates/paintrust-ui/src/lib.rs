//! Interface. Spec: docs/specs/ui.md

/// Pedido da interface, executado por paintrust-app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppIntent {
    Command(&'static str),
    CheckForUpdates,
    Quit,
}
