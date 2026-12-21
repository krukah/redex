use markup::*;
use term::*;

/// An enclosing binder: its name, its anchor and its hue.
#[derive(Debug, Clone)]
pub(crate) struct Scope {
    x: Name,
    anchor: Anchor,
    hue: Hue,
}

impl Scope {
    pub(crate) fn new(x: Name, anchor: Anchor, hue: Hue) -> Self {
        Self { x, anchor, hue }
    }

    pub(crate) fn x(&self) -> &Name {
        &self.x
    }

    pub(crate) fn anchor(&self) -> Anchor {
        self.anchor
    }

    pub(crate) fn hue(&self) -> Hue {
        self.hue
    }
}
