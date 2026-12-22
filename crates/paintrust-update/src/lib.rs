//! Atualização. Spec: docs/specs/update.md

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    pub notes: String,
}

#[derive(Debug)]
pub enum UpdateError {
    Network,
    Verification,
    NotManaged,
}

pub trait Updater {
    fn check(&self) -> Result<Option<Release>, UpdateError>;
    fn download_and_apply(&self, release: &Release) -> Result<(), UpdateError>;
}
