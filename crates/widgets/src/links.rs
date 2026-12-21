use markup::*;
use units::*;
use web_sys::Element;

use crate::*;

/// One arc from each bound occurrence up to its binder. Both ends rise to a shared apex; longer
/// links rise higher, never past the ceiling.
pub(crate) struct Links;

impl Links {
    pub(crate) fn draw(stage: &Element, line: &Element, on: bool) {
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
