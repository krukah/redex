use markup::*;
use rules::*;
use term::*;

use crate::*;

/// The nested-block view of a term. Each node is one element carrying its path and uid: λ and let
/// are boxes with a binder tab tinted by the binder's hue; an application spine is one box with
/// the head first; a pair is a box; a variable is a tag in its binder's hue (free ones dashed); a
/// constant is a bold word. With `live`, a redex gets a rule badge on its corner.
pub struct Blocks<'a> {
    env: &'a Env,
    live: bool,
    db: bool,
}

impl<'a> Blocks<'a> {
    fn env(&self) -> &'a Env {
        self.env
    }

    fn live(&self) -> bool {
        self.live
    }

    fn db(&self) -> bool {
        self.db
    }

    #[must_use]
    pub fn new(env: &'a Env, live: bool, db: bool) -> Self {
        Self { env, live, db }
    }

    #[must_use]
    pub fn node(&self, t: &Term) -> Node {
        let mut last = Anchor::NONE;
        self.draw(t, &Path::root(), &[], Level::TOP, false, &mut last)
    }

    /// `spine` marks the function part of an application.
    fn draw(&self, t: &Term, p: &Path, ctx: &[Scope], level: Level, spine: bool, last: &mut Anchor) -> Node {
        let kind = if self.live() { t.redex(self.env()) } else { None };
        let mut draft = Draft::new(
            vec![Class::Block],
            [Attr::Path(p.clone()), Attr::Uid(t.uid())]
                .into_iter()
                .chain(t.from().map(Attr::From))
                .collect(),
        );
        let (inner, boxed) = match (t.nat(), t.shape()) {
            (Some(n), _) => {
                draft.classes_mut().push(Class::Lit);
                (Node::text(n), false)
            }
            (None, Shape::Var(n)) => (self.var(n, ctx, &mut draft), false),
            (None, Shape::Const(n)) => {
                draft.classes_mut().extend(
                    [Class::Const]
                        .into_iter()
                        .chain(self.env().has(n).then_some(Class::Def)),
                );
                (Node::text(n), false)
            }
            (None, Shape::Lam(..) | Shape::Let(..)) => (self.binder(t, p, ctx, level, &mut draft, last), true),
            (None, Shape::App(f, a)) => {
                let depth = if spine { level } else { level.inner() };
                draft.classes_mut().push(if spine { Class::Group } else { Class::App });
                (
                    Node::list([
                        self.draw(f, &p.child('f'), ctx, depth, true, last),
                        self.draw(a, &p.child('a'), ctx, depth, false, last),
                    ]),
                    !spine,
                )
            }
            (None, Shape::Pair(a, b)) => {
                draft.classes_mut().push(Class::Pair);
                (
                    Node::list([
                        self.draw(a, &p.child('a'), ctx, level.inner(), false, last),
                        Node::el(Tag::Span).class([Class::Comma]).kid(Node::text(",")),
                        self.draw(b, &p.child('b'), ctx, level.inner(), false, last),
                    ]),
                    true,
                )
            }
            (None, Shape::Proj(i, s)) => {
                draft.classes_mut().push(Class::Proj);
                (
                    Node::list([
                        self.draw(s, &p.child('t'), ctx, level, false, last),
                        Node::el(Tag::Span)
                            .class([Class::Field])
                            .kid(Node::text(format!(".{i}"))),
                    ]),
                    false,
                )
            }
        };
        let (mut classes, mut attrs) = draft.into_parts();
        classes.extend(boxed.then(|| level.parity()));
        classes.extend(kind.map(|k| [Class::Rr, Class::Ink(k)]).into_iter().flatten());
        attrs.extend(kind.map(Attr::Kind));
        classes.extend(
            t.mark()
                .filter(|m| *m != Mark::Binder)
                .map(|m| [Class::Flash, Class::Flashed(m)])
                .into_iter()
                .flatten(),
        );
        classes.extend(t.cap().then_some(Class::Cap));
        attrs
            .into_iter()
            .fold(Node::el(Tag::Span).class(classes), Node::attr)
            .kids(kind.map(|depth| {
                Node::el(Tag::Button)
                    .attr(Attr::Button)
                    .class([Class::Badge, Class::Ink(depth)])
                    .attr(Attr::Label(format!("Fire {depth}")))
                    .kid(Node::text(depth.glyph()))
            }))
            .kid(inner)
    }

    fn var(&self, n: &Name, ctx: &[Scope], draft: &mut Draft) -> Node {
        match ctx.iter().rposition(|s| *s.x() == *n) {
            None => {
                draft.classes_mut().extend([Class::Bound, Class::Free]);
                Node::text(n)
            }
            Some(j) => {
                draft.classes_mut().extend(
                    [Class::Bound, Class::Hue(ctx[j].hue())]
                        .into_iter()
                        .chain(self.db().then_some(Class::Index)),
                );
                draft.attrs_mut().push(Attr::Bid(ctx[j].anchor()));
                if self.db() { Node::text(ctx.len() - 1 - j) } else { Node::text(n) }
            }
        }
    }

    fn binder(&self, t: &Term, p: &Path, ctx: &[Scope], level: Level, draft: &mut Draft, last: &mut Anchor) -> Node {
        *last = last.next();
        let (anchor, x) = (*last, t.binder().cloned().unwrap_or_else(|| Name::from("")));
        let hue = Hue::of(&x);
        draft.classes_mut().extend([
            if matches!(t.shape(), Shape::Lam(..)) { Class::Lam } else { Class::Let },
            Class::Hue(hue),
        ]);
        draft.attrs_mut().push(Attr::Binder(anchor));
        let name = match (self.db(), self.live()) {
            (true, _) => Node::none(),
            (false, true) => Node::el(Tag::Button)
                .attr(Attr::Button)
                .class([Class::Binder].into_iter().chain(if t.mark() == Some(Mark::Binder) {
                    vec![Class::Flash, Class::Flashed(Mark::Renamed)]
                } else {
                    vec![]
                }))
                .attr(Attr::Path(p.clone()))
                .attr(Attr::Anchor(anchor))
                .attr(Attr::Title("Rename (α)".to_string()))
                .kid(Node::text(&x)),
            (false, false) => Node::el(Tag::Span)
                .class([Class::Binder])
                .attr(Attr::Anchor(anchor))
                .kid(Node::text(&x)),
        };
        let kw = |s: &str| {
            if self.db() {
                Node::el(Tag::Span).class([Class::Keyword]).attr(Attr::Anchor(anchor))
            } else {
                Node::el(Tag::Span).class([Class::Keyword])
            }
            .kid(Node::text(s))
        };
        let inside = ctx
            .iter()
            .cloned()
            .chain([Scope::new(x, anchor, hue)])
            .collect::<Vec<Scope>>();
        let tab = Node::el(Tag::Span).class([Class::Tab]);
        match t.shape() {
            Shape::Let(_, value, b) => Node::list([
                tab.kid(kw("let"))
                    .kid(name)
                    .kid(Node::el(Tag::Span).class([Class::Keyword]).kid(Node::text(":=")))
                    .kid(self.draw(value, &p.child('v'), ctx, level.inner(), false, last)),
                self.draw(b, &p.child('b'), &inside, level.inner(), false, last),
            ]),
            Shape::Lam(_, b) => Node::list([
                tab.kid(kw("λ")).kid(name),
                self.draw(b, &p.child('b'), &inside, level.inner(), false, last),
            ]),
            _ => Node::none(),
        }
    }
}
