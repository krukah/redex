use std::cell::Cell;
use std::cell::RefCell;

use explore::*;
use leptos::html;
use leptos::prelude::*;
use markup::*;
use motion::*;
use strategy::*;
use term::*;
use units::*;
use wasm_bindgen::JsCast;
use web_sys::Element;

use crate::*;

/// The graph widget's own state.
pub(crate) struct Board {
    session: Session,
    anchor: NodeRef<html::Div>,
    chart: RefCell<Option<Chart>>,
    sel: Cell<Option<Id>>,
    route: Cell<Option<Strategy>>,
    plate: Plate,
}

impl Board {
    pub(crate) fn new(
        session: Session,
        anchor: NodeRef<html::Div>,
        chart: RefCell<Option<Chart>>,
        sel: Cell<Option<Id>>,
        route: Cell<Option<Strategy>>,
        plate: Plate,
    ) -> Self {
        Self {
            session,
            anchor,
            chart,
            sel,
            route,
            plate,
        }
    }

    /// The entrance: marks fade in row by row, then the edges leaving them draw.
    const ROW: Ms = Ms::new(70.0);

    pub(crate) fn session(&self) -> &Session {
        &self.session
    }

    fn chart(&self) -> &RefCell<Option<Chart>> {
        &self.chart
    }

    fn sel(&self) -> &Cell<Option<Id>> {
        &self.sel
    }

    fn route(&self) -> &Cell<Option<Strategy>> {
        &self.route
    }

    fn q(&self, sel: &Query) -> Option<Element> {
        Doc::above(self.anchor().get_untracked()).and_then(|r| Doc::q(&r, sel))
    }

    pub(crate) fn anchor(&self) -> NodeRef<html::Div> {
        self.anchor
    }

    fn svg(&self) -> Option<Element> {
        self.q(&Class::Gsvg.into())
    }

    pub(crate) fn build(&self, start: &Term) {
        *self.chart().borrow_mut() = Some(Chart::new(start, &self.session().env(), self.plate()));
        self.sel().set(None);
        self.draw();
    }

    fn plate(&self) -> Plate {
        self.plate
    }

    fn draw(&self) {
        let Some(svg) = self.svg() else { return };
        if let Some(chart) = self.chart().borrow().as_ref() {
            let (w, h) = (Num::Js(chart.plot().width()), Num::Js(chart.plot().height()));
            Doc::put(&svg, &Attr::Width(w));
            Doc::put(&svg, &Attr::Height(h));
            Doc::put(&svg, &Attr::ViewBox(Num::Js(Px::ZERO), Num::Js(Px::ZERO), w, h));
            Doc::fill(&svg, &chart.svg(self.sel().get()));
            let row = |e: &Element| {
                Self::ROW
                    * e.dyn_ref::<web_sys::SvgElement>()
                        .and_then(|s| s.style().get_property_value("--d").ok())
                        .and_then(|d| d.trim().parse::<f64>().ok())
                        .unwrap_or(0.0)
            };
            leptos::task::spawn_local(
                Motion::all(
                    Doc::all(&svg, &Class::Gn.into())
                        .iter()
                        .map(|g| Motion::after(row(g), Motion::enter(g, Tween::default().ms(Ms::new(400.0)))))
                        .chain(Doc::all(&svg, &Class::Ge.into()).iter().map(|p| {
                            Motion::after(row(p) + Ms::new(90.0), Motion::draw(p, Tween::default().ms(Ms::new(500.0))))
                        }))
                        .collect(),
                )
                .play(Clock::default()),
            );
            if let Some(stats) = self.q(&Class::Gstats.into()) {
                stats.set_text_content(Some(&chart.stats()));
            }
        }
        self.render_routes();
        self.render_sel();
        self.mark();
    }

    fn render_routes(&self) {
        if let Some(pills) = self.q(&Query::Has(Data::Routes)) {
            Doc::fill(&pills, &Chart::pills(self.route().get()));
        }
        let (band, note) = self
            .chart()
            .borrow()
            .as_ref()
            .map_or_else(|| (Node::none(), String::new()), |c| c.band(self.route().get()));
        if let Some(g) = self.q(&Query::from(Class::Gsvg).within(Class::Routes.into())) {
            Doc::fill(&g, &band);
        }
        if let Some(n) = self.q(&Class::RouteNote.into()) {
            n.set_text_content(Some(&note));
        }
    }

    fn render_sel(&self) {
        if let (Some(b), Some(c)) = (self.q(&Class::Gsel.into()), self.chart().borrow().as_ref()) {
            Doc::fill(&b, &c.selected(self.sel().get()));
        }
    }

    fn select(&self, i: Id) {
        self.sel().set(Some(i));
        if let Some(svg) = self.svg() {
            Doc::all(&svg, &Class::Gn.into())
                .iter()
                .for_each(|g| Doc::toggle(g, Class::Sel, Doc::read::<Id>(g, Data::Id) == Some(i)));
        }
        self.render_sel();
    }

    /// The workbench's position: its term gets a halo, the steps it walked are marked.
    pub(crate) fn mark(&self) {
        let chart = self.chart().borrow();
        let (Some(chart), Some(svg)) = (chart.as_ref(), self.svg()) else {
            return;
        };
        let id = |t: &Term| chart.graph().find(&t.key());
        let hist = self.session().history();
        let here = id(hist[self.session().idx().get()].term());
        let walked = (1..=self.session().idx().get())
            .filter_map(|i| Some((id(hist[i - 1].term())?, id(hist[i].term())?)))
            .filter(|(a, b)| a != b)
            .collect::<Vec<(Id, Id)>>();
        Doc::all(&svg, &Class::Gn.into())
            .iter()
            .for_each(|g| Doc::toggle(g, Class::Here, here.is_some() && Doc::read::<Id>(g, Data::Id) == here));
        Doc::all(&svg, &Class::Ge.into()).iter().for_each(|g| {
            Doc::toggle(
                g,
                Class::Walked,
                Doc::read::<Id>(g, Data::From)
                    .zip(Doc::read::<Id>(g, Data::To))
                    .is_some_and(|e| walked.contains(&e)),
            );
        });
    }

    pub(crate) fn show_tip(&self, g: Option<Element>) {
        let Some(tip) = self
            .q(&Class::Tip.into())
            .and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok())
        else {
            return;
        };
        let Some(g) = g else {
            tip.set_hidden(true);
            return;
        };
        let Some(i) = Doc::read::<Id>(&g, Data::Id) else {
            return;
        };
        if let Some(c) = self.chart().borrow().as_ref() {
            Doc::fill(&tip, &c.tip(i));
        }
        tip.set_hidden(false);
        let (Some(wrap), Some(hit)) = (self.q(&Class::Gwrap.into()), Doc::q(&g, &Class::Hit.into())) else {
            return;
        };
        let (wrap, r) = (wrap.get_bounding_client_rect(), hit.get_bounding_client_rect());
        let (tw, th) = (Px::new(f64::from(tip.offset_width())), Px::new(f64::from(tip.offset_height())));
        let left = (Px::new(r.left() - wrap.left() + r.width() / 2.0) - tw / 2.0)
            .max(Px::new(8.0))
            .min(Px::new(wrap.width()) - tw - Px::new(8.0));
        let top = if Px::new(r.top() - wrap.top()) < th + Px::new(12.0) {
            Px::new(r.bottom() - wrap.top() + 6.0)
        } else {
            Px::new(r.top() - wrap.top()) - th - Px::new(6.0)
        };
        Prop::Left.set(&tip, &format!("{left}px"));
        Prop::Top.set(&tip, &format!("{top}px"));
    }

    fn open(&self, i: Id) {
        if self.session().busy() {
            return;
        }
        let Some(chain) = self.chart().borrow().as_ref().map(|c| c.chain(i)) else {
            return;
        };
        self.session().replace_history(chain);
        self.session().reveal();
    }

    pub(crate) fn click(&self, e: &web_sys::Event) {
        let Some(target) = Doc::target(e) else { return };
        match Doc::closest(&target, &Query::Has(Data::Act)).and_then(|a| Doc::read::<Act>(&a, Data::Act)) {
            Some(Act::Rebuild) => self.build(&self.session().term()),
            Some(Act::Open) => {
                if let Some(i) = self.sel().get() {
                    self.open(i);
                }
            }
            _ => {}
        }
        if let Some(pill) = Doc::closest(&target, &Query::Has(Data::Route)) {
            self.route().set(Doc::read::<Strategy>(&pill, Data::Route));
            self.render_routes();
        }
    }

    pub(crate) fn mark_of(e: &web_sys::Event) -> Option<Element> {
        Doc::target(e).and_then(|t| Doc::closest(&t, &Class::Gn.into()))
    }

    pub(crate) fn key(&self, e: &web_sys::KeyboardEvent) {
        if let Some(i) = Self::mark_of(e).and_then(|g| Doc::read::<Id>(&g, Data::Id))
            && (e.key() == "Enter" || e.key() == " ")
        {
            e.prevent_default();
            self.select(i);
        }
    }

    pub(crate) fn pick(&self, e: &web_sys::Event) {
        if let Some(i) = Self::mark_of(e).and_then(|g| Doc::read::<Id>(&g, Data::Id)) {
            self.select(i);
        }
    }
}
