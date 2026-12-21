use strategy::*;
use web_sys::Element;

/// The lanes as drawn, and the runs they show, for the ticks that reveal them.
pub(crate) struct Heat {
    lanes: Vec<Element>,
    runs: Vec<Run>,
}

impl Heat {
    pub(crate) fn new(lanes: Vec<Element>, runs: Vec<Run>) -> Self {
        Self { lanes, runs }
    }

    pub(crate) fn lanes(&self) -> &[Element] {
        &self.lanes
    }

    pub(crate) fn runs(&self) -> &[Run] {
        &self.runs
    }

    /// The longest lane, in rows: the tick that reveals its end.
    pub(crate) fn last(&self) -> Step {
        Step::new(self.runs().iter().map(|r| r.rows().len()).max().unwrap_or(0))
    }
}
