use examples::*;
use markup::*;

use crate::*;

/// Which row of tiles a deck holds. The two rows are separate widgets so prose can sit between
/// them; both use the same column grid, so at one width their columns line up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shelf {
    Rules,
    Examples,
}

impl Shelf {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Rules => "Rules",
            Self::Examples => "Examples",
        }
    }

    pub(crate) fn tiles(self) -> Vec<Node> {
        match self {
            Self::Rules => Example::RULES.iter().map(|r| Tiles::rule(*r)).collect(),
            Self::Examples => Example::MORE.iter().map(|m| Tiles::example(*m)).collect(),
        }
    }
}
