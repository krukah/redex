use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

use examples::*;
use leptos::html;
use leptos::prelude::*;
use markup::*;
use motion::*;
use strategy::*;
use units::*;
use web_sys::Element;

use crate::*;

/// The race widget's own state.
pub(crate) struct Stand {
    session: Session,
    anchor: NodeRef<html::Div>,
    pick: Cell<Race>,
    drawn: Cell<bool>,
    timer: RefCell<Option<gloo_timers::callback::Timeout>>,
}

impl Stand {
    pub(crate) fn new(
        session: Session,
        anchor: NodeRef<html::Div>,
        pick: Cell<Race>,
        drawn: Cell<bool>,
        timer: RefCell<Option<gloo_timers::callback::Timeout>>,
    ) -> Self {
        Self {
            session,
            anchor,
            pick,
            drawn,
            timer,
        }
    }

    pub(crate) fn session(&self) -> &Session {
        &self.session
    }

    pub(crate) fn pick(&self) -> &Cell<Race> {
        &self.pick
    }

    pub(crate) fn drawn(&self) -> &Cell<bool> {
        &self.drawn
    }

    fn timer(&self) -> &RefCell<Option<gloo_timers::callback::Timeout>> {
        &self.timer
    }

    pub(crate) fn anchor(&self) -> NodeRef<html::Div> {
        self.anchor
    }

    fn q(&self, sel: Class) -> Option<Element> {
        Doc::above(self.anchor().get_untracked()).and_then(|r| Doc::q(&r, &sel.into()))
    }

    pub(crate) fn render(self: &Rc<Self>, animate: bool) {
        self.timer().borrow_mut().take();
        self.drawn().set(true);
        let pick = self.pick().get();
        if let Some(pills) = self.q(Class::Pills) {
            Doc::fill(&pills, &Course::pills(pick));
        }
        let Some(lanes) = self.q(Class::Lanes) else {
            return;
        };
        let Some(src) = Course::source(pick, self.session()) else {
            Doc::fill(&lanes, &Node::none());
            return;
        };
        let runs = Course::runs(&src);
        Doc::fill(&lanes, &Course::lanes(&runs, &src.1));
        if !animate || !Motion::enabled() {
            return;
        }
        let heat = Heat::new(Doc::all(&lanes, &Class::Lane.into()), runs);
        heat.lanes().iter().for_each(|l| {
            Doc::all(l, &Tag::Li.into())
                .iter()
                .filter(|li| Doc::read::<Step>(li, Data::I).is_some_and(|i| i > Step::START))
                .for_each(|li| Doc::add(li, &[Class::Pending]));
            if let Some(c) = Doc::q(l, &Class::Count.into()) {
                Doc::fill(&c, &Node::text(Step::START));
            }
        });
        self.schedule(Rc::new(heat), Step::ONE, Course::FIRST);
    }

    fn schedule(self: &Rc<Self>, heat: Rc<Heat>, i: Step, after: Ms) {
        let me = self.clone();
        *self.timer().borrow_mut() =
            Some(gloo_timers::callback::Timeout::new(after.whole(), move || me.tick(&heat, i)));
    }

    fn tick(self: &Rc<Self>, heat: &Rc<Heat>, i: Step) {
        heat.lanes().iter().zip(heat.runs()).for_each(|(l, run)| {
            if let Some(li) = Doc::q(l, &Query::from(Tag::Li).and(Query::is(Data::I, &i))) {
                Doc::remove(&li, &[Class::Pending]);
                leptos::task::spawn_local(
                    Motion::enter(&li, Tween::default().ms(Ms::new(300.0))).play(Clock::default()),
                );
                if let Some(ol) = Doc::q(l, &Tag::Ol.into()) {
                    ol.set_scroll_top(ol.scroll_height());
                }
            }
            if let Some(c) = Doc::q(l, &Class::Count.into()) {
                Doc::fill(&c, &if i <= run.steps() { Node::text(i) } else { Course::count(run) });
            }
        });
        if i < heat.last() {
            self.schedule(heat.clone(), i.next(), Course::TICK);
        }
    }

    pub(crate) fn click(self: &Rc<Self>, e: &web_sys::Event) {
        let Some(target) = Doc::target(e) else { return };
        if let Some(race) =
            Doc::closest(&target, &Query::Has(Data::Race)).and_then(|p| Doc::read::<Race>(&p, Data::Race))
        {
            self.pick().set(race);
            self.render(true);
        }
        if Doc::closest(&target, &Query::is(Data::Act, &Act::Race)).is_some() {
            self.render(true);
        }
    }
}
