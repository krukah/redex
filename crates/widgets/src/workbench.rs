use std::cell::Cell;
use std::cell::RefCell;
use std::collections::HashMap;
use std::collections::HashSet;
use std::rc::Rc;

use leptos::html;
use leptos::prelude::*;
use markup::*;
use motion::*;
use rules::*;
use strategy::*;
use subst::*;
use syntax::*;
use term::*;
use units::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::DomRect;
use web_sys::Element;

use crate::*;

/// What a run does: one step, the head to WHNF, or everything to a normal form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Step,
    Whnf,
    Nf,
}

/// One pattern variable's piece of the term while a redex is matched.
#[derive(Clone)]
struct Piece {
    var: Var,
    slot: Option<Slot>,
    el: Element,
    uid: Option<Uid>,
    binder: Option<Anchor>,
    text: Option<String>,
    external: bool,
    rect: Option<DomRect>,
    ghost: Option<Element>,
}

impl Piece {
    fn new(var: Var, slot: Option<Slot>, el: Element) -> Self {
        Self {
            var,
            slot,
            el,
            uid: None,
            binder: None,
            text: None,
            external: false,
            rect: None,
            ghost: None,
        }
    }

    fn var(&self) -> Var {
        self.var
    }

    fn slot(&self) -> Option<Slot> {
        self.slot
    }

    fn el(&self) -> &Element {
        &self.el
    }

    fn uid(&self) -> Option<Uid> {
        self.uid
    }

    fn binder(&self) -> Option<Anchor> {
        self.binder
    }

    fn text(&self) -> Option<&String> {
        self.text.as_ref()
    }

    fn external(&self) -> bool {
        self.external
    }

    fn rect(&self) -> Option<&DomRect> {
        self.rect.as_ref()
    }

    fn ghost(&self) -> Option<&Element> {
        self.ghost.as_ref()
    }

    /// What the rule card shows for the piece: a binder's name, or the bound term's text.
    fn shown(&self) -> String {
        if self.binder().is_some() {
            self.el().text_content().unwrap_or_default()
        } else {
            self.text().cloned().unwrap_or_default()
        }
    }

    /// A piece of the term moves; a binder's tab and a definition's body stay where they are.
    fn travels(&self) -> bool {
        self.uid().is_some() && !self.external()
    }

    fn measured(self) -> Self {
        Self {
            rect: Some(self.el().get_bounding_client_rect()),
            ..self
        }
    }

    fn haunted(self, ghost: Option<Element>) -> Self {
        Self { ghost, ..self }
    }
}

/// A redex matched against its rule: the schema and the pieces its variables bound.
struct Match {
    schema: Schema,
    pieces: Vec<Piece>,
}

impl Match {
    fn schema(&self) -> &Schema {
        &self.schema
    }

    fn pieces(&self) -> &[Piece] {
        &self.pieces
    }
}

/// The redex and the binding links pinned over the page before a step, and the layout they left.
struct Lifted {
    husk: Option<Element>,
    links: Option<Element>,
    pieces: Vec<Piece>,
    stage: Option<DomRect>,
    layout: HashMap<Uid, DomRect>,
}

impl Lifted {
    fn husk(&self) -> Option<&Element> {
        self.husk.as_ref()
    }

    fn links(&self) -> Option<&Element> {
        self.links.as_ref()
    }

    fn pieces(&self) -> &[Piece] {
        &self.pieces
    }

    fn stage(&self) -> Option<&DomRect> {
        self.stage.as_ref()
    }

    fn layout(&self) -> &HashMap<Uid, DomRect> {
        &self.layout
    }
}

/// One arc from each bound occurrence up to its binder. Both ends rise to a shared apex; longer
/// links rise higher, never past the ceiling.
struct Links;

impl Links {
    fn draw(stage: &Element, line: &Element, on: bool) {
        let Some(svg) = Doc::q(stage, &Class::Arcs.into()) else {
            return;
        };
        if !on {
            Doc::fill(&svg, &Node::none());
            return;
        }
        let base = stage.get_bounding_client_rect();
        let ceiling = Px::new(line.get_bounding_client_rect().top() - base.top() - 30.0);
        Doc::fill(
            &svg,
            &Node::list(Doc::all(line, &Query::Has(Data::Bid)).into_iter().filter_map(|v| {
                let id = Doc::read::<Anchor>(&v, Data::Bid)?;
                let (a, b) = (
                    Doc::q(line, &Query::is(Data::Anchor, &id))?.get_bounding_client_rect(),
                    v.get_bounding_client_rect(),
                );
                let (x1, x2) = (
                    Px::new(a.left() + a.width() / 2.0 - base.left()),
                    Px::new(b.left() + b.width() / 2.0 - base.left()),
                );
                let (y1, y2) = (Px::new(a.top() - base.top() + 2.0), Px::new(b.top() - base.top() + 2.0));
                let apex = ceiling.max(y1.min(y2) - Px::new(10.0) - (x2 - x1).abs() * 0.12);
                let cap = Doc::has(&v, Class::Cap).then_some(Class::Cap);
                let f = Num::Tenths;
                Some(Node::list([
                    Node::el(Tag::Path)
                        .class([Class::Arc].into_iter().chain(cap))
                        .attr(Attr::Arc(id))
                        .attr(Attr::D(Trace::spaced(vec![
                            Seg::Move(f(x1), f(y1)),
                            Seg::Cubic(f(x1), f(apex), f(x2), f(apex), f(x2), f(y2)),
                        ]))),
                    Node::el(Tag::Circle)
                        .class([Class::ArcEnd].into_iter().chain(cap))
                        .attr(Attr::Arc(id))
                        .attr(Attr::Cx(f(x2)))
                        .attr(Attr::Cy(f(y2)))
                        .attr(Attr::R(Num::Js(Px::new(2.2)))),
                ]))
            })),
        );
    }
}

/// The workbench. Every firing follows one grammar: match (hovering a badge shows the rule's
/// schema; its pattern variables and the pieces they matched share a highlighter color), bind (the
/// rule card lists the bindings), move (each bound piece flies to every place the result uses it).
struct Bench {
    session: Session,
    anchor: NodeRef<html::Div>,
    arcs: Cell<bool>,
    db: Cell<bool>,
    hot: RefCell<Option<Element>>,
    running: Cell<Option<Mode>>,
    stop: Cell<bool>,
    note: RefCell<Option<Note>>,
    raf: Cell<i32>,
}

impl Bench {
    const NAMES: [&'static str; 20] = [
        "x", "y", "z", "w", "u", "v", "a", "b", "c", "f", "g", "h", "k", "m", "n", "p", "q", "r", "s", "t",
    ];
    /// How much of a bound piece the rule card shows, in UTF-16 units.
    const SHORT: usize = 34;
    /// A run stops after this many steps, or once the term passes this size.
    const STEPS: Step = Step::new(200);
    const LARGE: Size = Size::new(2000);

    fn session(&self) -> &Session {
        &self.session
    }

    fn anchor(&self) -> NodeRef<html::Div> {
        self.anchor
    }

    fn arcs(&self) -> &Cell<bool> {
        &self.arcs
    }

    fn db(&self) -> &Cell<bool> {
        &self.db
    }

    fn hot(&self) -> &RefCell<Option<Element>> {
        &self.hot
    }

    fn running(&self) -> &Cell<Option<Mode>> {
        &self.running
    }

    fn stop(&self) -> &Cell<bool> {
        &self.stop
    }

    fn note(&self) -> &RefCell<Option<Note>> {
        &self.note
    }

    fn raf(&self) -> &Cell<i32> {
        &self.raf
    }

    fn rule(kind: Kind) -> &'static str {
        match kind {
            Kind::Alpha => "α-conversion",
            Kind::Beta => "β-reduction",
            Kind::Eta => "η-reduction",
            Kind::EtaS => "η for structures",
            Kind::Delta => "δ-unfolding",
            Kind::Zeta => "ζ-reduction",
            Kind::Iota => "ι-reduction",
            Kind::Proj => "projection",
        }
    }

    /// The text cut to `SHORT` UTF-16 units, as `String.prototype.slice` counts them.
    fn short(s: &str) -> String {
        let units = s.encode_utf16().collect::<Vec<u16>>();
        if units.len() > Self::SHORT {
            String::from_utf16_lossy(&units[..Self::SHORT - 1]) + "…"
        } else {
            s.to_string()
        }
    }

    fn hint() -> Node {
        Node::el(Tag::P).class([Class::Hint]).kids([
            Node::text("Hover a badge to see its rule match. Click to fire it. Click a binder to rename it. "),
            Node::el(Tag::Kbd).kid(Node::text("→")),
            Node::text(" steps, "),
            Node::el(Tag::Kbd).kid(Node::text("←")),
            Node::text(" goes back."),
        ])
    }

    fn root(&self) -> Option<Element> {
        Doc::above(self.anchor().get_untracked())
    }

    fn q(&self, sel: &Query) -> Option<Element> {
        self.root().and_then(|r| Doc::q(&r, sel))
    }

    fn line(&self) -> Option<Element> {
        self.q(&Class::Line.into())
    }

    fn stage(&self) -> Option<Element> {
        self.q(&Class::Stage.into())
    }

    fn node(&self, p: &Path) -> Option<Element> {
        self.line().and_then(|l| Doc::q(&l, &Query::is(Data::Path, p)))
    }

    fn button(&self, act: Act) -> Option<web_sys::HtmlButtonElement> {
        self.q(&Query::is(Data::Act, &act)).and_then(|b| b.dyn_into().ok())
    }

    fn source(&self) -> Option<web_sys::HtmlTextAreaElement> {
        self.q(&Query::from(Class::Src).within(Tag::Textarea.into()))
            .and_then(|e| e.dyn_into().ok())
    }

    fn render(&self) {
        let t = self.session().term();
        if let Some(line) = self.line() {
            Doc::fill(&line, &Blocks::new(&self.session().env(), true, self.db().get()).node(&t));
        }
        t.strip();
        self.links();
        *self.hot().borrow_mut() = None;
        if !self.session().busy() {
            self.show_rule(None);
        }
        self.render_status();
        self.render_trace();
        self.render_capture();
        self.set_controls();
    }

    fn links(&self) {
        if let (Some(stage), Some(line)) = (self.stage(), self.line()) {
            Links::draw(&stage, &line, self.arcs().get());
        }
    }

    fn render_source(&self) {
        let env = self.session().env();
        if let Some(notes) = self.q(&Class::Notes.into()) {
            Doc::fill(
                &notes,
                &Node::list(self.session().notes().iter().map(|n| {
                    Node::el(Tag::P)
                        .kid(Node::el(Tag::Span).class([Class::Dash]).kid(Node::text("--")))
                        .kid(Node::text(format!(" {n}")))
                })),
            );
        }
        if let Some(defs) = self.q(&Class::Defs.into()) {
            Doc::hide(&defs, env.is_empty());
        }
        if let Some(list) = self.q(&Class::DefsList.into()) {
            Doc::fill(
                &list,
                &Node::list(env.iter().map(|(n, b)| {
                    Node::el(Tag::Div)
                        .class([Class::DefRow, Class::Tm])
                        .kid(Node::el(Tag::Span).class([Class::Keyword]).kid(Node::text("def")))
                        .kid(
                            Node::el(Tag::Span)
                                .class([Class::Block, Class::Const, Class::Def])
                                .kid(Node::text(n)),
                        )
                        .kid(Node::el(Tag::Span).class([Class::Keyword]).kid(Node::text(":=")))
                        .kid(
                            Node::el(Tag::Span).attr(Attr::Def(n.clone())).kid(
                                Node::el(Tag::Span)
                                    .class([Class::Block])
                                    .attr(Attr::Uid(b.uid()))
                                    .kid(Node::text(b.text())),
                            ),
                        )
                })),
            );
        }
        if let Some(src) = self.source() {
            src.set_value(self.session().src().as_str());
        }
        if let Some(err) = self.q(&Class::Err.into()) {
            Doc::hide(&err, true);
        }
    }

    fn render_status(&self) {
        let (t, env) = (self.session().term(), self.session().env());
        let rs = t.redexes(&env);
        let (idx, last) = (self.session().idx(), self.session().last());
        if let Some(status) = self.q(&Class::Status.into()) {
            Doc::fill(
                &status,
                &Node::list([Self::verdict(&t, &env, &rs)])
                    .kids(Self::tallies(&rs))
                    .kid(Node::el(Tag::Span).class([Class::Stepno]).kid(Node::text(format!(
                        "step {idx}{} · size {}",
                        if last > idx { format!(" of {last}") } else { String::new() },
                        t.size()
                    ))))
                    .kids(
                        self.note()
                            .borrow()
                            .clone()
                            .map(|n| Node::el(Tag::Span).class([Class::Note]).kid(Node::text(n))),
                    ),
            );
        }
    }

    /// Normal form, weak head normal form, or how many redexes are left.
    fn verdict(t: &Term, env: &term::Env, rs: &[Redex]) -> Node {
        match (rs.iter().filter(|r| !r.kind().is_eta()).count(), Strategy::Whnf.next(t, env)) {
            (0, _) => Node::el(Tag::B)
                .class([Class::NfLabel])
                .kid(Node::text("Normal form"))
                .kids(
                    (!rs.is_empty())
                        .then(|| Node::list([Node::text(" "), Node::el(Tag::Span).kid(Node::text("except for η"))])),
                ),
            (_, None) => Node::el(Tag::B)
                .class([Class::WhnfLabel])
                .kid(Node::text("Weak head normal form")),
            _ => {
                Node::el(Tag::B).kid(Node::text(format!("{} redex{}", rs.len(), if rs.len() > 1 { "es" } else { "" })))
            }
        }
    }

    /// One letter per rule with redexes in the term, and how many, in order of first appearance.
    fn tallies(rs: &[Redex]) -> Option<Node> {
        let tally = rs.iter().fold(Vec::<(Kind, usize)>::new(), |mut tally, r| {
            match tally.iter_mut().find(|(k, _)| *k == r.kind()) {
                Some(slot) => slot.1 += 1,
                None => tally.push((r.kind(), 1)),
            }
            tally
        });
        (!tally.is_empty()).then(|| {
            Node::el(Tag::Span)
                .class([Class::Tallies])
                .kids(tally.iter().map(|(k, n)| {
                    Node::el(Tag::Span)
                        .class([Class::Tally])
                        .kid(Letter::flat(Some(*k)))
                        .kids((*n > 1).then(|| Node::text(format!("×{n}"))))
                }))
        })
    }

    fn render_trace(&self) {
        let Some(ol) = self
            .q(&Query::from(Class::Trace).within(Tag::Ol.into()))
            .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
        else {
            return;
        };
        let idx = self.session().idx();
        Doc::fill(
            &ol,
            &Node::list(
                self.session()
                    .history()
                    .iter()
                    .enumerate()
                    .map(|(i, h)| Self::row(Step::new(i), h, idx)),
            ),
        );
        let Some(li) = ol
            .children()
            .item(idx.get() as u32)
            .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
        else {
            return;
        };
        let (top, bot) = (li.offset_top(), li.offset_top() + li.offset_height());
        if top < ol.scroll_top() {
            ol.set_scroll_top(top - 4);
        } else if bot > ol.scroll_top() + ol.client_height() {
            ol.set_scroll_top(bot - ol.client_height() + 4);
        }
    }

    /// One line of the trace: where it sits relative to the cursor, its rule, its term, its note.
    fn row(i: Step, h: &Entry, idx: Step) -> Node {
        Node::el(Tag::Li)
            .class(match i.cmp(&idx) {
                std::cmp::Ordering::Equal => vec![Class::Cur],
                std::cmp::Ordering::Greater => vec![Class::Blank, Class::Fut],
                std::cmp::Ordering::Less => vec![Class::Blank],
            })
            .kid(
                Node::el(Tag::Button)
                    .attr(Attr::Button)
                    .attr(Attr::I(i))
                    .kid(Node::el(Tag::Span).class([Class::Ti]).kid(Node::text(i)))
                    .kid(Letter::flat(h.kind()))
                    .kid(Node::el(Tag::Code).kid(Node::text(h.term().text())))
                    .kids(h.note().map(|n| Node::el(Tag::Small).kid(Node::text(n)))),
            )
    }

    fn render_capture(&self) {
        let capture = self.session().capture();
        let (Some(panel), Some(tab)) = (self.q(&Class::Capture.into()), self.q(&Query::is(Data::Act, &Act::Why)))
        else {
            return;
        };
        let fresh = capture.is_some() && tab.has_attribute("hidden");
        Doc::hide(&tab, capture.is_none());
        if fresh {
            self.show(Act::Why);
        }
        if capture.is_none() && Doc::has(&tab, Class::On) {
            self.show(Act::Trace);
        }
        let Some(capture) = capture else { return };
        if let (Some(stage), Some(line)) = (Doc::q(&panel, &Class::Stage.into()), Doc::q(&panel, &Class::Line.into())) {
            Doc::fill(&line, &Blocks::new(&self.session().env(), false, false).node(&capture));
            Links::draw(&stage, &line, true);
        }
    }

    fn set_controls(&self) {
        let (t, env, busy) = (self.session().term(), self.session().env(), self.session().busy());
        let (idx, last) = (self.session().idx(), self.session().last());
        let running = self.running().get();
        if let Some(root) = self.root() {
            let _ = root.set_attribute("aria-busy", if busy { "true" } else { "false" });
        }
        let (n, w) = (Strategy::Normal.next(&t, &env).is_some(), Strategy::Whnf.next(&t, &env).is_some());
        let set = |act: Act, disabled: bool, stop: Option<bool>| {
            if let Some(b) = self.button(act) {
                b.set_disabled(disabled);
                if let Some(stop) = stop {
                    Doc::toggle(&b, Class::Halt, stop);
                    let _ = if stop {
                        b.set_attribute("aria-label", "Stop")
                    } else {
                        b.remove_attribute("aria-label")
                    };
                }
            }
        };
        set(Act::Step, busy || !n, None);
        set(Act::Whnf, if busy { running != Some(Mode::Whnf) } else { !w }, Some(running == Some(Mode::Whnf)));
        set(Act::Nf, if busy { running != Some(Mode::Nf) } else { !n }, Some(running == Some(Mode::Nf)));
        set(Act::Back, busy || idx == Step::START, None);
        set(Act::Reset, busy || (idx == Step::START && last == Step::START), None);
    }

    fn matched(&self, path: &Path, kind: Kind) -> Match {
        let redex = self
            .session()
            .term()
            .at(path)
            .cloned()
            .expect("a redex inside the term");
        let schema = kind.schema(&redex);
        let mut pieces = kind
            .bindings(&redex)
            .iter()
            .filter_map(|b| {
                let owner = self.node(&path.join(b.rel()))?;
                let piece = Piece::new(b.var(), schema.slot(b.var()), owner.clone());
                if b.is_binder() {
                    Some(Piece {
                        el: Doc::q(&owner, &Query::Scope.child(Class::Tab.into()).child(Class::Binder.into()))
                            .or_else(|| {
                                Doc::q(&owner, &Query::Scope.child(Class::Tab.into()).child(Class::Keyword.into()))
                            })?,
                        binder: Doc::read(&owner, Data::Binder),
                        ..piece
                    })
                } else {
                    Some(Piece {
                        uid: Doc::read(&owner, Data::Uid),
                        text: redex.at(b.rel()).map(Print::text),
                        ..piece
                    })
                }
            })
            .collect::<Vec<Piece>>();
        if kind == Kind::Delta {
            let body = redex.name().and_then(|n| {
                self.q(&Query::from(Class::DefsList)
                    .within(Query::is(Data::Def, n))
                    .child(Class::Block.into()))
            });
            if let Some(body) = body {
                pieces.push(Piece {
                    uid: Doc::read(&body, Data::Uid),
                    external: true,
                    ..Piece::new(Var::new("c"), Slot::ALL.first().copied(), body)
                });
            }
        }
        Match { schema, pieces }
    }

    fn paint(&self, m: &Match, strength: Class) {
        self.unpaint();
        let line = self.line();
        m.pieces().iter().for_each(|pc| {
            let Some(slot) = pc.slot() else { return };
            let classes = [Class::Moving, Class::Slot(slot), strength];
            Doc::add(pc.el(), &classes);
            if let (Some(b), Some(line)) = (pc.binder(), &line) {
                Doc::all(line, &Query::is(Data::Bid, &b))
                    .iter()
                    .for_each(|v| Doc::add(v, &classes));
            }
        });
    }

    fn unpaint(&self) {
        if let Some(root) = self.root() {
            let classes = [Class::Moving, Class::Soft, Class::Hard]
                .into_iter()
                .chain(Slot::ALL.map(Class::Slot))
                .collect::<Vec<Class>>();
            Doc::all(&root, &Class::Moving.into())
                .iter()
                .for_each(|e| Doc::remove(e, &classes));
        }
    }

    fn show_rule(&self, hit: Option<(Kind, &Match)>) {
        let Some(card) = self.q(&Class::Rule.into()) else {
            return;
        };
        let Some((kind, m)) = hit else {
            Doc::fill(&card, &Self::hint());
            return;
        };
        let mv =
            |slot: Option<Slot>| Node::el(Tag::Span).class([Class::Moving].into_iter().chain(slot.map(Class::Slot)));
        Doc::fill(
            &card,
            &Node::list([
                Node::el(Tag::P)
                    .class([Class::Schema])
                    .kid(Letter::flat(Some(kind)))
                    .kid(Node::el(Tag::B).kid(Node::text(Self::rule(kind))))
                    .kid(Node::el(Tag::Code).kids(m.schema().parts().into_iter().map(|p| match p {
                        Part::Var(v) => mv(m.schema().slot(v)).kid(Node::text(v)),
                        Part::Text(s) => Node::text(s),
                    }))),
                Node::el(Tag::P).class([Class::Binds]).kids(
                    m.pieces()
                        .iter()
                        .filter(|pc| pc.slot().is_some() && !pc.external())
                        .map(|pc| {
                            Node::el(Tag::Span)
                                .class([Class::Bind])
                                .kid(mv(pc.slot()).kid(Node::text(pc.var())))
                                .kid(Node::text(" = "))
                                .kid(Node::el(Tag::Code).kid(Node::text(Self::short(&pc.shown()))))
                        }),
                ),
            ]),
        );
    }

    fn set_hot(&self, rx: Option<Element>) {
        if *self.hot().borrow() == rx {
            return;
        }
        if let Some(old) = self.hot().borrow().as_ref() {
            Doc::remove(old, &[Class::Hot]);
        }
        self.hot().borrow_mut().clone_from(&rx);
        let Some(rx) = rx else {
            self.unpaint();
            self.show_rule(None);
            return;
        };
        Doc::add(&rx, &[Class::Hot]);
        let (Some(path), Some(kind)) = (Doc::read::<Path>(&rx, Data::Path), Doc::read::<Kind>(&rx, Data::Kind)) else {
            return;
        };
        let m = self.matched(&path, kind);
        self.paint(&m, Class::Soft);
        self.show_rule(Some((kind, &m)));
    }

    fn set_lit(&self, id: Option<Anchor>) {
        let Some(stage) = self.stage() else { return };
        Doc::all(&stage, &Class::Lighted.into())
            .iter()
            .for_each(|e| Doc::remove(e, &[Class::Lighted]));
        if let Some(id) = id {
            Doc::all(
                &stage,
                &Query::is(Data::Id, &id)
                    .or(Query::is(Data::Bid, &id))
                    .or(Query::from(Class::Binder).and(Query::is(Data::Anchor, &id))),
            )
            .iter()
            .for_each(|e| Doc::add(e, &[Class::Lighted]));
        }
    }

    /// Before the step: pins the redex and its pieces over the page, and measures the layout.
    fn lift(&self, m: &Match, path: &Path) -> Lifted {
        let pieces = m.pieces().iter().cloned().map(Piece::measured).collect::<Vec<Piece>>();
        pieces
            .iter()
            .enumerate()
            .filter(|(_, pc)| pc.travels())
            .for_each(|(i, pc)| Doc::write(pc.el(), Data::Piece, &i));
        let husk = self.node(path).and_then(|rx| Ghost::pin(&rx, None, false, &[]));
        if let Some(husk) = &husk {
            Doc::all(husk, &Query::Has(Data::Piece))
                .iter()
                .for_each(|e| Prop::Visibility.set(e, &"hidden"));
        }
        Lifted {
            husk,
            links: self
                .stage()
                .and_then(|stage| Doc::q(&stage, &Class::Arcs.into()))
                .and_then(|svg| Ghost::pin(&svg, None, false, &[])),
            pieces: pieces
                .into_iter()
                .map(|pc| {
                    Doc::erase(pc.el(), Data::Piece);
                    let ghost = pc.uid().and_then(|_| Ghost::pin(pc.el(), None, false, &[]));
                    pc.haunted(ghost)
                })
                .collect(),
            stage: self.stage().as_ref().map(Element::get_bounding_client_rect),
            layout: self
                .line()
                .map(|line| {
                    Doc::all(&line, &Query::Has(Data::Uid))
                        .iter()
                        .filter_map(|e| Some((Doc::read::<Uid>(e, Data::Uid)?, e.get_bounding_client_rect())))
                        .collect()
                })
                .unwrap_or_default(),
        }
    }

    /// After the step: the composition that carries the old layout to the new one. Every part
    /// starts at once and ends with the move phase: the husk fades out, each piece flies to every
    /// node of the result built from it (or fades), the result fades in, and the context glides.
    /// A result drawn inside a larger box (a numeral absorbs its `succ`s) lands on that box.
    fn move_to(self: &Rc<Self>, lifted: &Lifted, path: &Path, clock: Clock) -> Motion {
        let Some(result) = std::iter::successors(Some(path.clone()), |p| (*p != Path::root()).then(|| p.parent()))
            .find_map(|p| self.node(&p))
        else {
            return Motion::all(
                lifted
                    .husk()
                    .into_iter()
                    .chain(lifted.links())
                    .chain(lifted.pieces().iter().filter_map(Piece::ghost))
                    .map(|g| Motion::exit(g, Schedule::part(Role::Fade)))
                    .collect(),
            );
        };
        Motion::all(vec![
            lifted
                .husk()
                .map_or_else(Motion::none, |h| Motion::exit(h, Schedule::part(Role::Fade))),
            Motion::enter(&result, Schedule::part(Role::Arrive)),
            Motion::all(
                lifted
                    .pieces()
                    .iter()
                    .filter_map(|pc| Self::travel(pc, &result))
                    .collect(),
            ),
            self.glide(lifted, &result, clock),
        ])
    }

    /// One piece to every place the result uses it, all copies at once; a piece the result drops
    /// fades where it stood.
    fn travel(pc: &Piece, result: &Element) -> Option<Motion> {
        let ghost = pc.ghost()?.clone();
        let uid = pc.uid();
        let hits = std::iter::once(result.clone())
            .chain(Doc::all(result, &Query::Has(Data::Uid).or(Query::Has(Data::From))))
            .filter(|e| Doc::read::<Uid>(e, Data::Uid) == uid || Doc::read::<Uid>(e, Data::From) == uid)
            .collect::<Vec<Element>>();
        if hits.is_empty() {
            return Some(if pc.external() {
                Motion::act(move || ghost.remove())
            } else {
                Motion::exit(&ghost, Schedule::part(Role::Fade))
            });
        }
        let rect = pc.rect()?.clone();
        let slot = pc.slot();
        Some(Motion::all(
            hits.iter()
                .enumerate()
                .filter_map(|(j, tg)| {
                    let src = if j > 0 { Self::twin(&ghost) } else { Some(ghost.clone()) }?;
                    let dst = Ghost::pin(
                        tg,
                        Some(&rect),
                        true,
                        &slot
                            .map(|s| vec![Class::Moving, Class::Slot(s), Class::Hard])
                            .unwrap_or_default(),
                    )?;
                    let (dx, dy) = Ghost::delta(&rect, &tg.get_bounding_client_rect());
                    Doc::add(tg, &[Class::Arriving]);
                    let (tg, a, b) = (tg.clone(), src.clone(), dst.clone());
                    Some(Motion::seq(vec![
                        Motion::all(vec![
                            Motion::fly(&src, dx, dy, Schedule::part(Role::Fly)),
                            Motion::fly(&dst, dx, dy, Schedule::part(Role::Fly)),
                            Motion::crossfade(&src, &dst, Schedule::part(Role::Swap)),
                        ]),
                        Motion::act(move || {
                            Doc::remove(&tg, &[Class::Arriving]);
                            if let Some(s) = slot {
                                Doc::add(&tg, &[Class::Landed, Class::Slot(s)]);
                            }
                            a.remove();
                            b.remove();
                        }),
                    ]))
                })
                .collect(),
        ))
    }

    fn twin(g: &Element) -> Option<Element> {
        web_sys::window()?
            .document()?
            .body()?
            .append_child(&g.clone_node_with_deep(true).ok()?)
            .ok()?
            .dyn_into::<Element>()
            .ok()
    }

    /// Boxes that enclose the result change size, nodes beside it slide, new context fades in,
    /// and the stage resizes. The old binding links fade where they were; the new ones, drawn for
    /// the new layout, stay hidden through the move and fade in during Settle.
    fn glide(self: &Rc<Self>, lifted: &Lifted, result: &Element, clock: Clock) -> Motion {
        let (Some(stage), Some(line)) = (self.stage(), self.line()) else {
            return Motion::none();
        };
        let boxes = std::iter::successors(result.parent_element(), |e| Doc::above(Some(e)))
            .take_while(|e| *e != line)
            .filter_map(|e| {
                Some((lifted.layout().get(&Doc::read::<Uid>(&e, Data::Uid)?)?.clone(), e.get_bounding_client_rect(), e))
            })
            .chain(
                lifted
                    .stage()
                    .map(|old| (old.clone(), stage.get_bounding_client_rect(), stage.clone())),
            )
            .collect::<Vec<(DomRect, DomRect, Element)>>();
        let sized = Motion::begun(Box::pin(Join::new(
            boxes
                .iter()
                .map(|(old, now, e)| Motion::resize(e, old, now, Schedule::part(Role::Glide)).play(clock))
                .collect(),
        )));
        let mut moves = vec![sized];
        Self::visit(&line, lifted.layout(), result, &mut moves);
        let me = self.clone();
        Motion::all(vec![
            Motion::all(moves),
            lifted
                .links()
                .map_or_else(Motion::none, |g| Motion::exit(g, Schedule::part(Role::Fade))),
            Doc::q(&stage, &Class::Arcs.into()).map_or_else(Motion::none, |svg| {
                Motion::all(vec![
                    Motion::enter(&svg, Schedule::part(Role::Relink)),
                    Motion::after(Phase::Move.ms(), Motion::act(move || me.links())),
                ])
            }),
        ])
    }

    /// Slides every node beside the result from where it was to where it is, measured once the boxes
    /// around the result are back at their old sizes, so a slide starts exactly where the node was
    /// seen; a node new to the context fades in.
    fn visit(parent: &Element, before: &HashMap<Uid, DomRect>, result: &Element, moves: &mut Vec<Motion>) {
        for c in Doc::children(parent) {
            if &c == result {
                continue;
            }
            let Some(uid) = Doc::read::<Uid>(&c, Data::Uid) else {
                Self::visit(&c, before, result, moves);
                continue;
            };
            if c.contains(Some(result)) {
                Self::visit(&c, before, result, moves);
                continue;
            }
            let now = c.get_bounding_client_rect();
            moves.push(before.get(&uid).map_or_else(
                || Motion::enter(&c, Schedule::part(Role::Glide)),
                |old| {
                    Motion::slide(
                        &c,
                        Px::new(old.left() - now.left()),
                        Px::new(old.top() - now.top()),
                        Schedule::part(Role::Glide),
                    )
                },
            ));
        }
    }

    /// The α step that must come first when a β or ζ would capture: where it renames, its term
    /// and its trace note. Only the smallest subtree whose text changes is replaced, so every node
    /// around it keeps its uid and the move can glide them.
    fn rename_first(&self, t: &Term, path: &Path, kind: Kind) -> Option<(Path, Term, Note)> {
        let redex = t.at(path)?;
        let (lam, arg, at) = match (kind, redex.shape()) {
            (Kind::Beta, Shape::App(f, a)) => (f.clone(), a.clone(), path.child('f')),
            (Kind::Zeta, Shape::Let(_, v, _)) => (redex.clone(), v.clone(), path.clone()),
            _ => return None,
        };
        let (Shape::Lam(x, b) | Shape::Let(x, _, b)) = lam.shape() else {
            return None;
        };
        let mut log = Vec::new();
        let body = b.prepare(x, &arg.fv(), &mut log);
        if log.is_empty() {
            return None;
        }
        self.session().set_capture(b.naive(x, &arg));
        let region = Self::region(b, &body, at.child('b'));
        Some((
            region.clone(),
            t.replace(&region, t.replace(&at.child('b'), body).at(&region)?.clone()),
            Note::from(
                format!(
                    "{}, so the argument’s free {} stays free",
                    log.iter()
                        .map(|(a, b)| format!("{a} → {b}"))
                        .collect::<Vec<String>>()
                        .join(", "),
                    log.iter()
                        .map(|(a, _)| a.to_string())
                        .collect::<Vec<String>>()
                        .join(", ")
                )
                .as_str(),
            ),
        ))
    }

    /// The smallest subtree, below `at`, where two α-equivalent terms print differently.
    fn region(old: &Term, new: &Term, at: Path) -> Path {
        match old
            .kids()
            .into_iter()
            .zip(new.kids())
            .filter(|((_, a), (_, b))| a.text() != b.text())
            .collect::<Vec<_>>()
            .as_slice()
        {
            [((c, a), (_, b))] if old.binder() == new.binder() => Self::region(a, b, at.child(*c)),
            _ => at,
        }
    }

    /// A firing: one step, after an α step of its own when a β or ζ would capture.
    async fn fire_at(self: Rc<Self>, path: Path, kind: Kind, schedule: Schedule) {
        if let Some((region, renamed, note)) = self.rename_first(&self.session().term(), &path, kind) {
            Cue::Alpha.mark();
            self.clone()
                .beat(&region, Kind::Alpha, Entry::new(renamed, Some(Kind::Alpha), Some(note)), schedule)
                .await;
        }
        Cue::Fire.mark();
        let (now, env) = (self.session().term(), self.session().env());
        let next = now.replace(&path, now.at(&path).expect("a redex inside the term").contract(kind, &env));
        self.beat(&path, kind, Entry::new(next, Some(kind), None), schedule)
            .await;
    }

    /// One step on the schedule: hold, move, settle, each ending at a fixed time after the step
    /// began, whatever the rule and the size of the term.
    async fn beat(self: Rc<Self>, path: &Path, kind: Kind, next: Entry, schedule: Schedule) {
        let start = Schedule::now();
        let mut lifted = None;
        if Motion::enabled() {
            let (rx, m) = (self.node(path), self.matched(path, kind));
            *self.hot().borrow_mut() = None;
            if let Some(rx) = &rx {
                Doc::add(rx, &[Class::Firing]);
            }
            self.show_rule(Some((kind, &m)));
            self.paint(&m, Class::Hard);
            Cue::Hold.mark();
            schedule.until(start, Phase::Hold).await;
            Cue::Lift.mark();
            lifted = Some(self.lift(&m, path));
        }
        self.session().push(next);
        if let Some(lifted) = lifted {
            Cue::Move.mark();
            leptos::task::spawn_local(self.move_to(&lifted, path, schedule.clock()).play(schedule.clock()));
            schedule.until(start, Phase::Move).await;
            Cue::Moved.mark();
            schedule.until(start, Phase::Settle).await;
        }
    }

    async fn fire_once(self: Rc<Self>, path: Path, kind: Kind) {
        if self.session().busy() {
            return;
        }
        self.session().set_busy(true);
        *self.note().borrow_mut() = None;
        self.set_controls();
        self.clone().fire_at(path, kind, Schedule::STEP).await;
        self.session().set_busy(false);
        self.unpaint();
        self.show_rule(None);
        self.set_controls();
    }

    async fn run(self: Rc<Self>, mode: Mode) {
        if self.session().busy() {
            if self.running().get() == Some(mode) {
                self.stop().set(true);
            }
            return;
        }
        self.session().set_busy(true);
        self.running().set(if mode == Mode::Step { None } else { Some(mode) });
        self.stop().set(false);
        *self.note().borrow_mut() = None;
        self.set_controls();
        let mut seen = self
            .session()
            .history()
            .iter()
            .take(self.session().idx().get() + 1)
            .map(|h| h.term().key())
            .collect::<HashSet<Key>>();
        let (mut n, mut msg) = (Step::START, None);
        while !self.stop().get() {
            let (t, env) = (self.session().term(), self.session().env());
            let Some(r) = (if mode == Mode::Whnf { Strategy::Whnf } else { Strategy::Normal }).next(&t, &env) else {
                break;
            };
            self.clone()
                .fire_at(r.path().clone(), r.kind(), if mode == Mode::Step { Schedule::STEP } else { Schedule::RUN })
                .await;
            n = n.next();
            if mode == Mode::Step {
                break;
            }
            let term = self.session().term();
            msg = match () {
                () if !seen.insert(term.key()) => {
                    Some("Stopped: this term came back to one it already passed through. It loops.")
                }
                () if n >= Self::STEPS => Some("Stopped after 200 steps."),
                () if term.size() > Self::LARGE => Some("Stopped: the term grew past 2000 nodes."),
                () => None,
            };
            if msg.is_some() {
                break;
            }
        }
        self.session().set_busy(false);
        self.running().set(None);
        *self.note().borrow_mut() = msg.map(Note::from);
        self.unpaint();
        self.show_rule(None);
        self.render_status();
        self.set_controls();
    }

    fn rename(&self, path: &Path) {
        if self.session().busy() || self.db().get() {
            return;
        }
        let t = self.session().term();
        let Some(n) = t.at(path).cloned() else { return };
        let (Some(x), Some(b)) = (n.binder().cloned(), n.kid('b').cloned()) else {
            return;
        };
        let avoid = b.names().into_iter().chain([x.clone()]).collect::<HashSet<Name>>();
        let names = Self::NAMES.map(Name::from);
        let y = (0..names.len())
            .map(|j| &names[(names.iter().position(|c| *c == x.stem()).map_or(0, |i| i + 1) + j) % names.len()])
            .find(|c| !avoid.contains(*c) && !Consts::has(c))
            .cloned()
            .unwrap_or_else(|| x.fresh(&avoid));
        *self.note().borrow_mut() = None;
        self.session().push(Entry::new(
            t.replace(
                path,
                match n.shape() {
                    Shape::Let(_, v, _) => Term::local(
                        y.clone(),
                        v.clone(),
                        b.subst(&x, &Term::var(y.clone()), &HashSet::from([y.clone()]), Some(Mark::Renamed)),
                    ),
                    _ => Term::lam(
                        y.clone(),
                        b.subst(&x, &Term::var(y.clone()), &HashSet::from([y.clone()]), Some(Mark::Renamed)),
                    ),
                }
                .marked(Mark::Binder),
            ),
            Some(Kind::Alpha),
            Some(Note::from(format!("{x} → {y}").as_str())),
        ));
    }

    fn back(&self) {
        if let Some(prev) = self.session().idx().back().filter(|_| !self.session().busy()) {
            *self.note().borrow_mut() = None;
            self.session().seek(prev);
        }
    }

    /// Shows one view of the lower pane: the trace, why α fired, or the source editor.
    fn show(&self, pane: Act) {
        [
            (Act::Trace, Class::Trace),
            (Act::Why, Class::Capture),
            (Act::Source, Class::Src),
        ]
        .into_iter()
        .for_each(|(tab, panel)| {
            if let Some(view) = self.q(&panel.into()) {
                Doc::hide(&view, tab != pane);
            }
            if let Some(button) = self.q(&Query::is(Data::Act, &tab)) {
                Doc::toggle(&button, Class::On, tab == pane);
                let _ = button.set_attribute("aria-selected", if tab == pane { "true" } else { "false" });
            }
        });
        if pane == Act::Trace {
            self.render_trace();
        }
        if pane == Act::Why
            && let Some(panel) = self.q(&Class::Capture.into())
            && let (Some(stage), Some(line)) =
                (Doc::q(&panel, &Class::Stage.into()), Doc::q(&panel, &Class::Line.into()))
        {
            Links::draw(&stage, &line, true);
        }
    }

    fn act(self: &Rc<Self>, act: Act) {
        match act {
            Act::Trace | Act::Why | Act::Source => self.show(act),
            Act::Step => leptos::task::spawn_local(self.clone().run(Mode::Step)),
            Act::Whnf => leptos::task::spawn_local(self.clone().run(Mode::Whnf)),
            Act::Nf => leptos::task::spawn_local(self.clone().run(Mode::Nf)),
            Act::Back => self.back(),
            Act::Reset if !self.session().busy() => {
                *self.note().borrow_mut() = None;
                self.session().reset();
            }
            Act::Load if !self.session().busy() => self.load(),
            _ => {}
        }
    }

    fn load(&self) {
        if let Err(e) = self.session().load(
            &Source::from(
                self.source()
                    .as_ref()
                    .map(web_sys::HtmlTextAreaElement::value)
                    .unwrap_or_default(),
            ),
            None,
            self.session().eta(),
        ) {
            if let Some(err) = self.q(&Class::Err.into()) {
                err.set_text_content(Some(&e.to_string()));
                Doc::hide(&err, false);
            }
            self.show(Act::Source);
        }
    }

    fn over(&self, e: &web_sys::Event) {
        if self.session().busy() {
            return;
        }
        let Some(target) = Doc::target(e) else { return };
        self.set_hot(Doc::closest(&target, &Class::Rr.into()));
        let b = Doc::closest(&target, &Query::Has(Data::Bid).or(Class::Binder.into()));
        self.set_lit(
            b.and_then(|b| Doc::read::<Anchor>(&b, Data::Bid).or_else(|| Doc::read::<Anchor>(&b, Data::Anchor))),
        );
    }

    fn leave(&self) {
        if !self.session().busy() {
            self.set_hot(None);
            self.set_lit(None);
        }
    }

    fn focus(&self, e: &web_sys::Event) {
        let rx = Doc::target(e).and_then(|t| Doc::closest(&t, &Class::Rr.into()));
        if rx.is_some() && !self.session().busy() {
            self.set_hot(rx);
        }
    }

    fn click(self: &Rc<Self>, e: &web_sys::Event) {
        if self.session().busy() {
            return;
        }
        let Some(target) = Doc::target(e) else { return };
        if let Some(bn) = Doc::closest(&target, &Class::Binder.into()).filter(|b| b.tag_name() == "BUTTON") {
            if let Some(p) = Doc::read::<Path>(&bn, Data::Path) {
                self.rename(&p);
            }
            return;
        }
        if let Some(rx) = Doc::closest(&target, &Class::Rr.into())
            && let (Some(path), Some(kind)) = (Doc::read::<Path>(&rx, Data::Path), Doc::read::<Kind>(&rx, Data::Kind))
        {
            leptos::task::spawn_local(self.clone().fire_once(path, kind));
        }
    }

    fn pick(&self, e: &web_sys::Event) {
        if let Some(i) = Doc::target(e)
            .and_then(|t| Doc::closest(&t, &Query::from(Class::Trace).within(Query::Has(Data::I))))
            .and_then(|r| Doc::read::<Step>(&r, Data::I))
            && !self.session().busy()
        {
            *self.note().borrow_mut() = None;
            self.session().seek(i);
        }
    }

    fn toggle(&self, e: &web_sys::Event, opt: Opt) {
        let on = Doc::target(e)
            .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
            .as_ref()
            .is_some_and(web_sys::HtmlInputElement::checked);
        match opt {
            Opt::Arcs => self.arcs().set(on),
            Opt::Db => self.db().set(on),
            Opt::Eta => {}
        }
        self.render();
    }

    fn key(self: &Rc<Self>, e: &web_sys::KeyboardEvent) {
        if e.meta_key()
            || e.ctrl_key()
            || e.alt_key()
            || Doc::target(e).is_some_and(|t| {
                Doc::closest(&t, &Query::from(Tag::Textarea).or(Tag::Input.into()).or(Tag::Select.into())).is_some()
            })
        {
            return;
        }
        let (busy, t, env, idx) =
            (self.session().busy(), self.session().term(), self.session().env(), self.session().idx());
        if e.key() == "ArrowRight" && !busy && Strategy::Normal.next(&t, &env).is_some() {
            e.prevent_default();
            leptos::task::spawn_local(self.clone().run(Mode::Step));
        }
        if e.key() == "ArrowLeft" && !busy && idx > Step::START {
            e.prevent_default();
            self.back();
        }
    }

    /// Scrolls the workbench to the top of the window.
    fn reveal(&self) {
        let opts = web_sys::ScrollIntoViewOptions::new();
        opts.set_behavior(if Motion::enabled() {
            web_sys::ScrollBehavior::Smooth
        } else {
            web_sys::ScrollBehavior::Auto
        });
        opts.set_block(web_sys::ScrollLogicalPosition::Start);
        if let Some(root) = self.root() {
            root.scroll_into_view_with_scroll_into_view_options(&opts);
        }
    }

    /// Redraws the binding links on the next frame, after a resize or once the fonts load.
    fn redraw(self: &Rc<Self>) {
        let Some(window) = web_sys::window() else { return };
        let _ = window.cancel_animation_frame(self.raf().get());
        let me = self.clone();
        self.raf().set(
            window
                .request_animation_frame(
                    Closure::once_into_js(move || {
                        me.links();
                        if me.session().capture().is_some()
                            && let Some(panel) = me.q(&Class::Capture.into())
                            && let (Some(stage), Some(line)) =
                                (Doc::q(&panel, &Class::Stage.into()), Doc::q(&panel, &Class::Line.into()))
                        {
                            Links::draw(&stage, &line, true);
                        }
                    })
                    .unchecked_ref(),
                )
                .unwrap_or(0),
        );
    }

    /// Listeners that outlive the view: the session, the keyboard, and the fonts.
    fn listen(self: &Rc<Self>) {
        let me = self.clone();
        self.session().on(move |e| match e {
            Event::Reveal => me.reveal(),
            Event::Load => {
                *me.note().borrow_mut() = None;
                me.render_source();
                me.render();
            }
            Event::Step => me.render(),
        });
        let me = self.clone();
        let keys = Closure::<dyn Fn(web_sys::KeyboardEvent)>::new(move |e: web_sys::KeyboardEvent| me.key(&e));
        if let Some(doc) = web_sys::window().as_ref().and_then(web_sys::Window::document) {
            let _ = doc.add_event_listener_with_callback("keydown", keys.as_ref().unchecked_ref());
            let me = self.clone();
            let ready = Closure::<dyn FnMut(JsValue)>::new(move |_| me.redraw());
            if let Ok(fonts) = doc.fonts().ready() {
                let _ = fonts.then(&ready);
            }
            ready.forget();
        }
        keys.forget();
    }

    /// Watches the stage's box once the view is in the page.
    fn observe(self: &Rc<Self>) {
        let me = self.clone();
        let resized = Closure::<dyn Fn(JsValue)>::new(move |_| me.redraw());
        if let (Ok(observer), Some(parent)) =
            (web_sys::ResizeObserver::new(resized.as_ref().unchecked_ref()), Doc::above(self.stage()))
        {
            observer.observe(&parent);
        }
        resized.forget();
    }
}

#[component]
pub fn Workbench() -> impl IntoView {
    let anchor = NodeRef::<html::Div>::new();
    let bench = Rc::new(Bench {
        session: expect_context::<StoredValue<Session, LocalStorage>>().get_value(),
        anchor,
        arcs: Cell::new(true),
        db: Cell::new(false),
        hot: RefCell::new(None),
        running: Cell::new(None),
        stop: Cell::new(false),
        note: RefCell::new(None),
        raf: Cell::new(0),
    });
    bench.listen();
    let [b0, b1, b2, b3, b4, b5, b6, b7, b8] = std::array::from_fn(|_| bench.clone());
    anchor.on_load(move |_| b0.observe());
    let act = move |a: Act| {
        let b = b7.clone();
        move |_: web_sys::MouseEvent| b.act(a)
    };
    let opt = move |o: Opt| {
        let b = b8.clone();
        move |e: web_sys::Event| b.toggle(&e, o)
    };
    let cls = |cs: &[Class]| Attr::Class(cs.to_vec()).to_string();
    view! {
        <div class=Class::Label.to_string()>"Workbench"</div>
        <div class=Class::Program.to_string() node_ref=anchor>
            <div class=Class::Notes.to_string()></div>
            <div class=Class::Defs.to_string() hidden>
                <div class=Class::DefsList.to_string()></div>
            </div>
        </div>
        <div class=Class::Rule.to_string() aria-live="polite"></div>
        <div class=Class::Scroll.to_string()>
            <div class=Class::Stage.to_string()>
                <svg class=Class::Arcs.to_string() aria-hidden="true"></svg>
                <div
                    class=cls(&[Class::Line, Class::Tm])
                    on:mouseover=move |e| b1.over(&e)
                    on:mouseleave=move |_| b2.leave()
                    on:focusin=move |e| b3.focus(&e)
                    on:click=move |e| b4.click(&e)
                ></div>
            </div>
        </div>
        <div class=Class::Status.to_string()></div>
        <div class=Class::Controls.to_string()>
            <button type="button" class=cls(&[Class::Btn, Class::Primary]) data-act=Act::Step.to_string() on:click=act(Act::Step)>
                "Step"
            </button>
            <button type="button" class=Class::Btn.to_string() data-act=Act::Whnf.to_string() on:click=act(Act::Whnf)>
                "To WHNF"
            </button>
            <button type="button" class=Class::Btn.to_string() data-act=Act::Nf.to_string() on:click=act(Act::Nf)>
                "Normalize"
            </button>
            <button type="button" class=Class::Btn.to_string() data-act=Act::Back.to_string() on:click=act(Act::Back)>
                "Back"
            </button>
            <button type="button" class=Class::Btn.to_string() data-act=Act::Reset.to_string() on:click=act(Act::Reset)>
                "Reset"
            </button>
            <span class=Class::Grow.to_string()></span>
            <label class=Class::Toggle.to_string()>
                <input type="checkbox" data-opt=Opt::Arcs.to_string() checked on:change=opt(Opt::Arcs)/>
                " Binding links"
            </label>
            <label class=Class::Toggle.to_string()>
                <input type="checkbox" data-opt=Opt::Db.to_string() on:change=opt(Opt::Db)/>
                " de Bruijn"
            </label>
        </div>
        <div class=Class::Pane.to_string()>
            <div class=Class::Tabs.to_string() role="tablist">
                <button type="button" role="tab" class=cls(&[Class::Leaf, Class::On]) aria-selected="true" data-act=Act::Trace.to_string() on:click=act(Act::Trace)>
                    "Trace"
                </button>
                <button type="button" role="tab" class=Class::Leaf.to_string() aria-selected="false" data-act=Act::Why.to_string() hidden on:click=act(Act::Why)>
                    "Why α fired"
                </button>
                <button type="button" role="tab" class=Class::Leaf.to_string() aria-selected="false" data-act=Act::Source.to_string() on:click=act(Act::Source)>
                    "Edit source"
                </button>
            </div>
            <div class=Class::Trace.to_string() role="tabpanel">
                <ol on:click=move |e| b5.pick(&e)></ol>
            </div>
            <div class=Class::Capture.to_string() role="tabpanel" hidden>
                <p>
                    <b>"Why α fired first."</b>
                    " Without renaming, substitution gives the term below. The dashed link is the argument’s free variable, caught by an inner binder, which changes what the term means."
                </p>
                <div class=Class::Scroll.to_string()>
                    <div class=cls(&[Class::Stage, Class::Small])>
                        <svg class=Class::Arcs.to_string() aria-hidden="true"></svg>
                        <div class=cls(&[Class::Line, Class::Tm])></div>
                    </div>
                </div>
            </div>
            <div class=Class::Src.to_string() role="tabpanel" hidden>
            <textarea spellcheck="false" rows="5" aria-label="Program source"></textarea>
            <div class=Class::SrcRow.to_string()>
                <button type="button" class=cls(&[Class::Btn, Class::Primary]) data-act=Act::Load.to_string() on:click=move |_| b6.act(Act::Load)>
                    "Load"
                </button>
                <p class=Class::Syntax.to_string()>
                    <code>"λx. t"</code> " or " <code>"fun x => t"</code> " · " <code>"let x := v; t"</code> " · "
                    <code>"(a, b)"</code> " · " <code>"p.1"</code> " · " <code>"Nat.rec z s n"</code> " · numerals · "
                    <code>"def name := t"</code> " on its own line · " <code>"--"</code> " comments"
                </p>
            </div>
            <p class=Class::Err.to_string() hidden></p>
            </div>
        </div>
    }
}
