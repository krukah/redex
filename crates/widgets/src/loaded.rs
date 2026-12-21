use examples::*;
use strategy::*;
use syntax::*;
use term::*;

use crate::*;

/// A loaded program and how far through it the reader is.
#[derive(Debug, Default)]
pub(crate) struct Loaded {
    env: Env,
    notes: Vec<Note>,
    src: Source,
    example: Option<Example>,
    eta: bool,
    hist: Vec<Entry>,
    idx: Step,
    capture: Option<Term>,
}

impl Loaded {
    /// A freshly parsed program, read from its first step with nothing captured.
    pub(crate) fn new(
        env: Env,
        notes: Vec<Note>,
        src: Source,
        example: Option<Example>,
        eta: bool,
        hist: Vec<Entry>,
    ) -> Self {
        Self {
            env,
            notes,
            src,
            example,
            eta,
            hist,
            idx: Step::START,
            capture: None,
        }
    }

    pub(crate) fn env(&self) -> &Env {
        &self.env
    }

    pub(crate) fn notes(&self) -> &Vec<Note> {
        &self.notes
    }

    pub(crate) fn src(&self) -> &Source {
        &self.src
    }

    pub(crate) fn example(&self) -> Option<Example> {
        self.example
    }

    pub(crate) fn eta(&self) -> bool {
        self.eta
    }

    pub(crate) fn hist(&self) -> &Vec<Entry> {
        &self.hist
    }

    pub(crate) fn hist_mut(&mut self) -> &mut Vec<Entry> {
        &mut self.hist
    }

    pub(crate) fn idx(&self) -> Step {
        self.idx
    }

    pub(crate) fn idx_mut(&mut self) -> &mut Step {
        &mut self.idx
    }

    pub(crate) fn capture(&self) -> Option<&Term> {
        self.capture.as_ref()
    }

    pub(crate) fn capture_mut(&mut self) -> &mut Option<Term> {
        &mut self.capture
    }

    pub(crate) fn here(&self) -> &Term {
        self.hist()[self.idx().get()].term()
    }
}
