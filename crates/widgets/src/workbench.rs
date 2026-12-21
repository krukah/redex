use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

use leptos::html;
use leptos::prelude::*;
use markup::*;

use crate::*;

#[component]
pub fn Workbench() -> impl IntoView {
    let anchor = NodeRef::<html::Div>::new();
    let bench = Rc::new(Bench::new(
        expect_context::<StoredValue<Session, LocalStorage>>().get_value(),
        anchor,
        Cell::new(true),
        Cell::new(false),
        RefCell::new(None),
        Cell::new(None),
        Cell::new(false),
        RefCell::new(None),
        Cell::new(0),
    ));
    bench.listen();
    let [b0, b1, b2, b3, b4] = std::array::from_fn(|_| bench.clone());
    anchor.on_load(move |_| b0.observe());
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
        {bench.controls()}
        {bench.pane()}
    }
}
