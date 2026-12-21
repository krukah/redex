use markup::*;

/// How many boxes enclose a node: boxes alternate their background by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level(usize);

impl Level {
    /// The outermost node: no box around it.
    pub const TOP: Level = Level(0);

    #[must_use]
    pub fn inner(self) -> Self {
        Self(self.0 + 1)
    }

    #[must_use]
    pub fn parity(self) -> Class {
        if self.0 % 2 == 1 { Class::Odd } else { Class::Even }
    }
}
