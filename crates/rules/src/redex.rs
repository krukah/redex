use term::*;

use crate::*;

/// A redex: where it sits and which rule it is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Redex {
    path: Path,
    kind: Kind,
}

impl Redex {
    #[must_use]
    pub fn new(path: Path, kind: Kind) -> Self {
        Self { path, kind }
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    #[must_use]
    pub fn kind(&self) -> Kind {
        self.kind
    }
}
