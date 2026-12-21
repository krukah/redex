/// A count read as a real number, for the arithmetic of a layout.
pub trait Real {
    fn real(self) -> f64;
}

impl Real for usize {
    /// Exact below 2^52, far past any count of nodes, rows, or steps on a page.
    #[expect(clippy::cast_precision_loss, reason = "a page never holds 2^52 of anything")]
    fn real(self) -> f64 {
        self as f64
    }
}
