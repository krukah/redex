use rules::*;
use syntax::*;
use term::*;

/// One history entry: a term, the rule that produced it, and a note for the trace.
#[derive(Debug, Clone)]
pub struct Entry {
    term: Term,
    kind: Option<Kind>,
    note: Option<Note>,
}

impl Entry {
    #[must_use]
    pub fn new(term: Term, kind: Option<Kind>, note: Option<Note>) -> Self {
        Self { term, kind, note }
    }

    #[must_use]
    pub fn term(&self) -> &Term {
        &self.term
    }

    #[must_use]
    pub fn kind(&self) -> Option<Kind> {
        self.kind
    }

    #[must_use]
    pub fn note(&self) -> Option<&Note> {
        self.note.as_ref()
    }
}
