use rules::*;
use term::*;

use crate::*;

/// One term of the graph, keyed by α-equivalence.
#[derive(Debug, Clone)]
pub struct Vertex {
    key: Key,
    term: Term,
    depth: Depth,
    parent: Option<Id>,
    pkind: Option<Kind>,
    nf: bool,
    open: bool,
}

impl Vertex {
    #[must_use]
    pub fn new(key: Key, term: Term, depth: Depth, parent: Option<Id>, pkind: Option<Kind>) -> Self {
        Self {
            key,
            term,
            depth,
            parent,
            pkind,
            nf: false,
            open: false,
        }
    }

    #[must_use]
    pub fn key(&self) -> &Key {
        &self.key
    }

    #[must_use]
    pub fn term(&self) -> &Term {
        &self.term
    }

    /// Steps from the start on a shortest path.
    #[must_use]
    pub fn depth(&self) -> Depth {
        self.depth
    }

    /// The vertex this one was first reached from.
    #[must_use]
    pub fn parent(&self) -> Option<Id> {
        self.parent
    }

    /// The rule of the step from the parent.
    #[must_use]
    pub fn pkind(&self) -> Option<Kind> {
        self.pkind
    }

    /// No redex left (η counts only when the graph includes it).
    #[must_use]
    pub fn nf(&self) -> bool {
        self.nf
    }

    /// Has redexes the exploration did not follow.
    #[must_use]
    pub fn open(&self) -> bool {
        self.open
    }

    fn nf_mut(&mut self) -> &mut bool {
        &mut self.nf
    }

    fn open_mut(&mut self) -> &mut bool {
        &mut self.open
    }

    pub fn set_nf(&mut self, nf: bool) {
        *self.nf_mut() = nf;
    }

    pub fn set_open(&mut self) {
        *self.open_mut() = true;
    }
}
