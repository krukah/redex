use units::*;

use crate::*;

/// Where a vertex sits in the plot, and its mark.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    x: Px,
    y: Px,
    form: Form,
}

impl Spot {
    #[must_use]
    pub fn new(x: Px, y: Px, form: Form) -> Self {
        Self { x, y, form }
    }

    #[must_use]
    pub fn x(&self) -> Px {
        self.x
    }

    #[must_use]
    pub fn y(&self) -> Px {
        self.y
    }

    #[must_use]
    pub fn form(&self) -> Form {
        self.form
    }
}
