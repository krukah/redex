/// What changed: a new program, a move through the history, or a request that the workbench bring
/// itself into view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Load,
    Step,
    Reveal,
}
