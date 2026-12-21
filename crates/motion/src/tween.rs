use units::*;

use crate::*;

/// Options for one tween. Unset fields take the primitive's defaults, then the length of the
/// step's move, no delay, `Ease::Move`. `keep` leaves the final frame applied; otherwise the animation is cancelled when
/// it ends, so the element returns to its own styles.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Tween {
    ms: Option<Ms>,
    delay: Option<Ms>,
    ease: Option<Ease>,
    keep: bool,
}

impl Tween {
    #[must_use]
    pub fn ms(self, ms: Ms) -> Self {
        Self { ms: Some(ms), ..self }
    }

    #[must_use]
    pub fn delay(self, delay: Ms) -> Self {
        Self {
            delay: Some(delay),
            ..self
        }
    }

    #[must_use]
    pub fn ease(self, ease: Ease) -> Self {
        Self {
            ease: Some(ease),
            ..self
        }
    }

    #[must_use]
    pub fn keep(self) -> Self {
        Self { keep: true, ..self }
    }

    /// These options over a primitive's defaults: what the caller set wins.
    #[must_use]
    pub fn over(self, base: Tween) -> Self {
        let (
            Self { ms, delay, ease, keep },
            Self {
                ms: m,
                delay: d,
                ease: e,
                keep: k,
            },
        ) = (self, base);
        Self {
            ms: ms.or(m),
            delay: delay.or(d),
            ease: ease.or(e),
            keep: keep || k,
        }
    }

    #[must_use]
    pub fn duration(&self) -> Ms {
        let Self { ms, .. } = self;
        ms.unwrap_or(Phase::Move.ms())
    }

    #[must_use]
    pub fn wait(&self) -> Ms {
        let Self { delay, .. } = self;
        delay.unwrap_or(Ms::ZERO)
    }

    #[must_use]
    pub fn easing(&self) -> Ease {
        let Self { ease, .. } = self;
        ease.unwrap_or(Ease::Move)
    }

    #[must_use]
    pub fn keeps(&self) -> bool {
        self.keep
    }
}
