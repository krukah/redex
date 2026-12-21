use rules::*;

use crate::*;

/// One step between two vertices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Edge {
    from: Id,
    to: Id,
    kind: Kind,
}

impl Edge {
    #[must_use]
    pub fn new(from: Id, to: Id, kind: Kind) -> Self {
        Self { from, to, kind }
    }

    #[must_use]
    pub fn from(&self) -> Id {
        self.from
    }

    #[must_use]
    pub fn to(&self) -> Id {
        self.to
    }

    #[must_use]
    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// Whether the edge joins these two vertices, in this direction.
    #[must_use]
    pub fn joins(&self, from: Id, to: Id) -> bool {
        self.from() == from && self.to() == to
    }
}
