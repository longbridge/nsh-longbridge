//! `Pagination` in a headless engine: the landmark and the items' names
//! and states, a press reporting the page, the current page's outline and
//! the others' ghost look (in a forced appearance too), the ends dimmed,
//! item heights on a pointer and on a touch screen, Previous's and
//! Next's padding and gap as a Button's with an icon at each size, and a
//! focused page's edge on a touch screen.

mod common;

use std::time::Duration;

use common::{bounds, fill, light, start};
use nsh_core::{NodeId, prelude::*, tailwind::state};
use nsh_longbridge::{
    ScopeTokens, Size, ThemeAppearance,
    components::button::{BUTTON_BORDER_FOCUS, BUTTON_OUTLINE},
    pagination, theme_scope,
};
use nsh_testing::Headless;

/// Ten pages, the app keeping the page; a second one forced to dark.
#[component]
fn Pages() -> impl IntoElement {
    let page = signal(1u32);
    view()
        .child(
            pagination()
                .page(page)
                .total_pages(10)
                .on_change(move |next: &u32| page.set(*next)),
        )
        .child(text(move || format!("page:{}", page.get())))
        .child(
            theme_scope()
                .appearance(ThemeAppearance::Dark)
                .tokens(ScopeTokens::new())
                .child(
                    pagination()
                        .page(2)
                        .total_pages(3)
                        .accessibility_label("Dark pages"),
                ),
        )
}

fn opacity(app: &Headless, selector: &str) -> f32 {
    app.screen().view_style(selector).unwrap().unwrap().opacity
}

#[test]
fn screen_readers_get_the_landmark_and_the_items() {
    let app = start::<Pages>(true);
    let screen = app.screen();
    assert!(screen.matches("role:navigation[Pagination]").unwrap());
    assert!(
        screen
            .matches("role:navigation[Pagination] >> role:button[Go to previous page]")
            .unwrap()
    );
    assert!(
        screen
            .matches("role:navigation[Pagination] >> role:button[Go to next page]")
            .unwrap()
    );
    let one = screen
        .accessibility_state("role:navigation[Pagination] >> role:button[1]")
        .unwrap();
    assert!(one.selected);
    assert!(
        screen
            .accessibility_state("role:navigation[Pagination] >> role:button[Go to previous page]")
            .unwrap()
            .disabled
    );
    assert!(screen.shows("Previous"), "the word shows in a wide window");
}

#[test]
fn a_press_reports_the_page() {
    let mut app = start::<Pages>(true);
    app.press("role:navigation[Pagination] >> role:button[3]")
        .unwrap();
    app.wait_for("text:page:3").unwrap();
    app.press("role:navigation[Pagination] >> role:button[Go to next page]")
        .unwrap();
    app.wait_for("text:page:4").unwrap();
}

/// ★ NSH gaps 1: the current page draws the outline look and the others
/// the ghost look, in a forced appearance too; Previous at page 1 is
/// dimmed.
#[test]
fn the_current_page_is_outlined_and_the_ends_dimmed() {
    let mut app = start::<Pages>(true);
    app.run_for(Duration::from_millis(300)).unwrap();
    let current = "role:navigation[Pagination] >> role:button[1]";
    let other = "role:navigation[Pagination] >> role:button[2]";
    assert_eq!(fill(&app, current), light(BUTTON_OUTLINE));
    assert_eq!(fill(&app, other), None);
    let previous = "role:navigation[Pagination] >> role:button[Go to previous page]";
    assert_eq!(opacity(&app, previous), 0.5);
    assert_eq!(
        opacity(
            &app,
            "role:navigation[Pagination] >> role:button[Go to next page]"
        ),
        1.0
    );
    let dark = fill(&app, "role:navigation[Dark pages] >> role:button[2]");
    assert_eq!(dark, Some(common::dark(BUTTON_OUTLINE).0));
}

#[test]
fn items_are_the_button_height() {
    let desktop = start::<Pages>(true);
    let page = "role:navigation[Pagination] >> role:button[2]";
    assert_eq!(bounds(&desktop, page).size.height.0, 32.0);
    assert_eq!(bounds(&desktop, page).size.width.0, 32.0);
    let touch = start::<Pages>(false);
    assert_eq!(bounds(&touch, page).size.height.0, 40.0);
}

/// A pager of each size.
#[component]
fn Sizes() -> impl IntoElement {
    let one = |size: Size, name: &'static str| {
        pagination()
            .page(2)
            .total_pages(3)
            .size(size)
            .accessibility_label(name)
    };
    view()
        .child(one(Size::Xs, "xs"))
        .child(one(Size::Sm, "sm"))
        .child(one(Size::Md, "md"))
        .child(one(Size::Lg, "lg"))
}

/// The start and end of `node`.
fn span(app: &Headless, node: NodeId) -> (f32, f32) {
    let b = bounds(app, &format!("view:{node}"));
    (b.origin.x.0, b.origin.x.0 + b.size.width.0)
}

/// The row holding the word `word` in the pager `name`, and the views in
/// it in order (the chevron and the word).
fn step(app: &Headless, name: &str, word: &str) -> (NodeId, Vec<NodeId>) {
    let screen = app.screen();
    let word = screen
        .id(&format!("role:navigation[{name}] >> text:{word}"))
        .unwrap();
    let nodes = screen.layout_nodes();
    let row = nodes.iter().find(|n| n.id == word).unwrap().parent;
    let parts = nodes
        .iter()
        .filter(|n| n.parent == row)
        .map(|n| n.id)
        .collect();
    (row, parts)
}

/// Previous and Next are drawn as a ghost Button with an icon of their
/// size: its padding (6 / 10 / 12 / 16) and its gap (4 / 4 / 8 / 8).
#[test]
fn previous_and_next_take_a_button_with_an_icons_padding_and_gap() {
    let app = start::<Sizes>(true);
    for (name, padding, gap) in [
        ("xs", 6.0, 4.0),
        ("sm", 10.0, 4.0),
        ("md", 12.0, 8.0),
        ("lg", 16.0, 8.0),
    ] {
        let (row, parts) = step(&app, name, "Previous");
        let (row, chevron, word) = (span(&app, row), span(&app, parts[0]), span(&app, parts[1]));
        assert_eq!(chevron.0 - row.0, padding, "{name}: Previous's padding");
        assert_eq!(word.0 - chevron.1, gap, "{name}: Previous's gap");
        assert_eq!(row.1 - word.1, padding, "{name}: Previous's end padding");
        let (row, parts) = step(&app, name, "Next");
        let (row, word, chevron) = (span(&app, row), span(&app, parts[0]), span(&app, parts[1]));
        assert_eq!(word.0 - row.0, padding, "{name}: Next's padding");
        assert_eq!(chevron.0 - word.1, gap, "{name}: Next's gap");
        assert_eq!(row.1 - chevron.1, padding, "{name}: Next's end padding");
    }
}

/// The inside edge the host last got for `node`: an inset shadow that
/// spreads, in a color that shows.
fn inset_edge(styles: &common::Styles, node: NodeId) -> Option<nsh_core::BoxShadow> {
    let styles = styles.lock().unwrap();
    styles
        .get(&node)?
        .effects
        .as_ref()?
        .box_shadows
        .iter()
        .find(|b| b.inset && b.spread > px(0.0) && b.color.0 & 0xff != 0)
        .cloned()
}

/// On a touch screen focus is the edge alone: a ghost page, which has
/// none, takes a `border-width` edge of `button-border-focus` inside it
/// while focused, taking no room; the current page keeps its own edge,
/// turned `button-border-focus`, and no second one. (Tab on a phone moves
/// between fields only, so the focus is given as the platform reports
/// it: an iPad's keyboard reaches pages.)
#[test]
fn a_focused_page_shows_an_edge_on_a_touch_screen() {
    let (mut app, styles) = common::start_styled::<Pages>(false);
    let page = |n: u32| format!("role:navigation[Pagination] >> role:button[{n}]");
    let current = app.screen().id(&page(1)).unwrap();
    let other = app.screen().id(&page(2)).unwrap();
    let size = common::size(&app, &page(2));
    assert_eq!(inset_edge(&styles, other), None);
    let focused = state::FOCUSED | state::FOCUS_VISIBLE;
    app.engine().control().set_states(other, focused);
    app.run_for(Duration::from_millis(300)).unwrap();
    let edge = inset_edge(&styles, other).expect("an edge while focused");
    assert_eq!(edge.spread.0, 1.0);
    assert_eq!(Some(edge.color.0), light(BUTTON_BORDER_FOCUS));
    assert_eq!(common::size(&app, &page(2)), size, "no room taken");
    app.engine().control().set_states(other, 0);
    app.engine()
        .control()
        .set_states(current, state::SELECTED | focused);
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(inset_edge(&styles, other), None);
    assert_eq!(inset_edge(&styles, current), None, "its own edge only");
    let edge = common::style(&app, &styles, &page(1)).borders;
    assert_eq!(Some(edge.colors[0].0), light(BUTTON_BORDER_FOCUS));
}
