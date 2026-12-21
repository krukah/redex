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
    pub fn new(term: Term, kind: Option<Kind>, note: Option<Note>) -> Self {
        Self { term, kind, note }
    }

    pub fn term(&self) -> &Term {
        &self.term
    }

    pub fn kind(&self) -> Option<Kind> {
        self.kind
    }

    pub fn note(&self) -> Option<&Note> {
        self.note.as_ref()
    }
}
