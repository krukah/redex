use examples::*;
use markup::*;
use rules::*;
use strategy::*;
use syntax::*;
use term::*;
use units::*;

use crate::*;

/// The strategy race: one start term, three rules for picking the next redex, side by side.
pub struct Course;

impl Course {
    pub const CAP: Cap = Cap::new(24);
    pub const TICK: Ms = Ms::new(420.0);
    pub(crate) const FIRST: Ms = Ms::new(350.0);
    pub const LANES: [Lane; 3] = [
        Lane::new(Strategy::Normal, "Leftmost-outermost. Reaches a normal form whenever one exists."),
        Lane::new(Strategy::Applicative, "Leftmost-innermost. Arguments first, like a strict language."),
        Lane::new(Strategy::Whnf, "What Lean’s whnf does. Stops once the head is a λ, a constructor or stuck."),
    ];

    /// The start term and its definitions for a pick, if there is one yet.
    #[must_use]
    pub fn source(pick: Race, session: &Session) -> Option<(Term, term::Env)> {
        match pick.src() {
            None if !session.loaded() => None,
            None => Some((session.start(), session.env())),
            Some(src) => Program::parse(&src).ok().map(|p| (p.term().clone(), p.env().clone())),
        }
    }

    #[must_use]
    pub fn runs((term, env): &(Term, term::Env)) -> Vec<Run> {
        Self::LANES
            .iter()
            .map(|l| Run::new(term, env, l.strategy(), Self::CAP))
            .collect()
    }

    #[must_use]
    pub fn count(r: &Run) -> Node {
        let n = r.steps();
        match r.status() {
            Status::Done => Node::list([
                Node::text(n),
                Node::el(Tag::Small).kid(Node::text(if n == Step::ONE { "step" } else { "steps" })),
            ]),
            _ => Node::text("∞"),
        }
    }

    fn ending(r: &Run, env: &term::Env) -> (Class, String) {
        match r.status() {
            Status::Cap => (Class::Loops, format!("Still going after {} steps. It loops.", Self::CAP)),
            Status::Big => (Class::Loops, "Stopped: the term keeps growing.".to_string()),
            Status::Done => match r.last().redexes(env).iter().filter(|x| !x.kind().is_eta()).count() {
                0 => (Class::Nf, "Normal form".to_string()),
                left => (
                    Class::Part,
                    format!("Head exposed. {left} redex{} left inside.", if left > 1 { "es" } else { "" }),
                ),
            },
        }
    }

    #[must_use]
    pub fn pills(pick: Race) -> Node {
        Node::list(Race::ALL.iter().map(|r| {
            let on = *r == pick;
            Node::el(Tag::Button)
                .attr(Attr::Button)
                .class([Class::Pill].into_iter().chain(on.then_some(Class::On)))
                .attr(Attr::Race(*r))
                .attr(Attr::Pressed(on))
                .kid(Node::text(r.label()))
        }))
    }

    #[must_use]
    pub fn lanes(runs: &[Run], env: &term::Env) -> Node {
        Node::list(runs.iter().zip(Self::LANES).map(|(r, l)| Self::lane(r, l, env)))
    }

    /// A lane: its strategy and count over every term it passed through, then how it ended.
    fn lane(r: &Run, l: Lane, env: &term::Env) -> Node {
        let (cls, msg) = Self::ending(r, env);
        Node::el(Tag::Div)
            .class([Class::Lane])
            .kid(
                Node::el(Tag::Header)
                    .kid(
                        Node::el(Tag::Div)
                            .class([Class::LaneTop])
                            .kid(Node::el(Tag::B).kid(Node::text(l.strategy().label())))
                            .kid(Node::el(Tag::Span).class([Class::Count]).kid(Self::count(r))),
                    )
                    .kid(Node::el(Tag::P).kid(Node::text(l.sub()))),
            )
            .kid(
                Node::el(Tag::Ol)
                    .kids(r.rows().iter().enumerate().map(|(i, row)| Self::row(Step::new(i), row)))
                    .kid(
                        Node::el(Tag::Li)
                            .class([Class::End, cls])
                            .attr(Attr::I(Step::new(r.rows().len())))
                            .kid(Node::text(msg)),
                    ),
            )
    }

    /// One term of a lane, with the rule that produced it.
    fn row(i: Step, row: &Row) -> Node {
        let text = row.term().text();
        Node::el(Tag::Li).attr(Attr::I(i)).kid(Letter::flat(row.kind())).kid(
            Node::el(Tag::Code)
                .attr(Attr::Title(text.clone()))
                .kid(Node::text(text)),
        )
    }
}
