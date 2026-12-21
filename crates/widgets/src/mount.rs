use examples::*;
use leptos::prelude::*;
use markup::*;
use wasm_bindgen::JsCast;

use crate::*;

/// Mounts every `[data-redex]` element in a scope with one shared session.
pub struct Mount;

impl Mount {
    /// `data-redex="rules|examples|workbench|graph|race"` picks the widget; `data-example="<id>"` on any of
    /// them picks the first example (default: beta).
    #[must_use]
    pub fn all(scope: &web_sys::Element) -> Session {
        let session = Session::default();
        let stored = StoredValue::new_local(session.clone());
        let els = Doc::all(scope, &Query::Has(Data::Redex))
            .into_iter()
            .filter_map(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
            .collect::<Vec<web_sys::HtmlElement>>();
        els.iter().for_each(|el| {
            let Some(widget) = Doc::read::<Widget>(el, Data::Redex) else {
                return;
            };
            Doc::add(el, &[Class::Redex]);
            leptos::mount::mount_to(el.clone(), move || {
                provide_context(stored);
                match widget {
                    Widget::Rules => view! { <Deck shelf=Shelf::Rules/> }.into_any(),
                    Widget::Examples => view! { <Deck shelf=Shelf::Examples/> }.into_any(),
                    Widget::Workbench => view! { <Workbench/> }.into_any(),
                    Widget::Graph => view! { <Paths/> }.into_any(),
                    Widget::Race => view! { <Lanes/> }.into_any(),
                }
            })
            .forget();
        });
        if let Some(ex) = Example::find(
            &els.iter()
                .find_map(|el| el.get_attribute(Data::Example.name()).filter(|e| !e.is_empty()))
                .unwrap_or_else(|| "beta".to_string()),
        ) {
            session.load_example(ex);
        }
        session
    }

    #[must_use]
    pub fn page() -> Option<Session> {
        web_sys::window()?
            .document()?
            .document_element()
            .map(|root| Self::all(&root))
    }
}
