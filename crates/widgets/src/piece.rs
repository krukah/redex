use markup::*;
use rules::*;
use term::*;
use web_sys::DomRect;
use web_sys::Element;

/// One pattern variable's piece of the term while a redex is matched.
#[derive(Clone)]
pub(crate) struct Piece {
    var: Var,
    slot: Option<Slot>,
    el: Element,
    uid: Option<Uid>,
    binder: Option<Anchor>,
    text: Option<String>,
    external: bool,
    rect: Option<DomRect>,
    ghost: Option<Element>,
}

impl Piece {
    pub(crate) fn new(var: Var, slot: Option<Slot>, el: Element) -> Self {
        Self {
            var,
            slot,
            el,
            uid: None,
            binder: None,
            text: None,
            external: false,
            rect: None,
            ghost: None,
        }
    }

    /// A binder's piece: its name's element and the anchor its links leave from.
    #[must_use]
    pub(crate) fn bound(self, el: Element, binder: Option<Anchor>) -> Self {
        Self { el, binder, ..self }
    }

    /// A subterm's piece: its uid and its printed text.
    #[must_use]
    pub(crate) fn printed(self, uid: Option<Uid>, text: Option<String>) -> Self {
        Self { uid, text, ..self }
    }

    /// A piece that sits outside the term, in a definition's body.
    #[must_use]
    pub(crate) fn outside(self, uid: Option<Uid>) -> Self {
        Self {
            uid,
            external: true,
            ..self
        }
    }

    pub(crate) fn var(&self) -> Var {
        self.var
    }

    pub(crate) fn slot(&self) -> Option<Slot> {
        self.slot
    }

    pub(crate) fn el(&self) -> &Element {
        &self.el
    }

    pub(crate) fn uid(&self) -> Option<Uid> {
        self.uid
    }

    pub(crate) fn binder(&self) -> Option<Anchor> {
        self.binder
    }

    fn text(&self) -> Option<&String> {
        self.text.as_ref()
    }

    pub(crate) fn external(&self) -> bool {
        self.external
    }

    pub(crate) fn rect(&self) -> Option<&DomRect> {
        self.rect.as_ref()
    }

    pub(crate) fn ghost(&self) -> Option<&Element> {
        self.ghost.as_ref()
    }

    /// What the rule card shows for the piece: a binder's name, or the bound term's text.
    pub(crate) fn shown(&self) -> String {
        if self.binder().is_some() {
            self.el().text_content().unwrap_or_default()
        } else {
            self.text().cloned().unwrap_or_default()
        }
    }

    /// A piece of the term moves; a binder's tab and a definition's body stay where they are.
    pub(crate) fn travels(&self) -> bool {
        self.uid().is_some() && !self.external()
    }

    pub(crate) fn measured(self) -> Self {
        Self {
            rect: Some(self.el().get_bounding_client_rect()),
            ..self
        }
    }

    pub(crate) fn haunted(self, ghost: Option<Element>) -> Self {
        Self { ghost, ..self }
    }
}
