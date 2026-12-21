/// What a run does: one step, the head to WHNF, or everything to a normal form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    Step,
    Whnf,
    Nf,
}
