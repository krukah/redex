use std::collections::HashMap;

use term::*;
use web_sys::DomRect;
use web_sys::Element;

use crate::*;

/// The redex and the binding links pinned over the page before a step, and the layout they left.
pub(crate) struct Lifted {
    husk: Option<Element>,
    links: Option<Element>,
    pieces: Vec<Piece>,
    stage: Option<DomRect>,
    layout: HashMap<Uid, DomRect>,
}

impl Lifted {
    pub(crate) fn new(
        husk: Option<Element>,
        links: Option<Element>,
        pieces: Vec<Piece>,
        stage: Option<DomRect>,
        layout: HashMap<Uid, DomRect>,
    ) -> Self {
        Self {
            husk,
            links,
            pieces,
            stage,
            layout,
        }
    }

    pub(crate) fn husk(&self) -> Option<&Element> {
        self.husk.as_ref()
    }

    pub(crate) fn links(&self) -> Option<&Element> {
        self.links.as_ref()
    }

    pub(crate) fn pieces(&self) -> &[Piece] {
        &self.pieces
    }

    pub(crate) fn stage(&self) -> Option<&DomRect> {
        self.stage.as_ref()
    }

    pub(crate) fn layout(&self) -> &HashMap<Uid, DomRect> {
        &self.layout
    }
}
