use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

use examples::*;
use leptos::prelude::*;
use markup::*;
use strategy::*;

use crate::*;

/// One lane of the race: a strategy and what it is like.
#[derive(Debug, Clone, Copy)]
pub struct Lane {
    strategy: Strategy,
    sub: &'static str,
}

impl Lane {
    pub(crate) const fn new(strategy: Strategy, sub: &'static str) -> Self {
        Self { strategy, sub }
    }

    pub(crate) fn strategy(&self) -> Strategy {
        self.strategy
    }

    pub(crate) fn sub(&self) -> &'static str {
        self.sub
    }
}

#[component]
#[must_use]
#[expect(
    clippy::must_use_candidate,
    reason = "#[component] copies this fn to a pub __component_ twin and drops #[must_use] there"
)]
pub fn Lanes() -> impl IntoView {
    let stand = Rc::new(Stand::new(
        expect_context::<StoredValue<Session, LocalStorage>>().get_value(),
        NodeRef::new(),
        Cell::new(Race::find("dup").expect("the dup race exists")),
        Cell::new(false),
        RefCell::new(None),
    ));
    let me = stand.clone();
    stand.session().on(move |e| {
        if !me.drawn().get() || (e == Event::Load && me.pick().get().src().is_none()) {
            me.render(false);
        }
    });
    let late = stand.clone();
    stand.anchor().on_load(move |_| {
        if !late.drawn().get() {
            late.render(false);
        }
    });
    let (b1, b2) = (stand.clone(), stand.clone());
    view! {
        <div class=Class::RaceBar.to_string() node_ref=stand.anchor() on:click=move |e| b1.click(&e)>
            <div class=Class::Pills.to_string()></div>
            <button type="button" class=Attr::Class(vec![Class::Btn, Class::Primary]).to_string() data-act=Act::Race.to_string()>
                "Race"
            </button>
        </div>
        <div class=Class::Lanes.to_string() on:click=move |e| b2.click(&e)></div>
    }
}
