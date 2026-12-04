//! `Tree` in a headless engine: what screen readers get, a press that
//! selects and expands, the keys (forwarded from `nsh/base`) and their
//! events, a controlled state, a disabled tree, `revealItem`, the rows'
//! heights by size with a pointer and on a touch screen, the indentation of
//! a level, the selected and hover fills from the tokens (and a scope's),
//! the keyboard's ring inside the row, the app's `renderItem` and `empty`.

mod common;

use std::time::Duration;

use common::{bounds, css, fill, light, size, start, start_styled, style};
use nsh_core::prelude::*;
use nsh_longbridge::{
    ScopeTokens, Size, TreeApi, TreeEntry, TreeItem,
    components::tree::{TREE_ITEM_HOVER, TREE_ITEM_SELECTED},
    foundation::menu::MENU_ITEM_FOCUS,
    theme_scope, tree,
};
use nsh_testing::Headless;

/// src (lib.rs, ui (tree.rs)), docs (old.md disabled, guide.md),
/// README.md.
fn file_items() -> Vec<TreeItem> {
    vec![
        TreeItem::new("src", "src")
            .child(TreeItem::new("src/lib.rs", "lib.rs"))
            .child(TreeItem::new("src/ui", "ui").child(TreeItem::new("src/ui/tree.rs", "tree.rs"))),
        TreeItem::new("docs", "docs")
            .child(TreeItem::new("docs/old.md", "old.md").disabled(true))
            .child(TreeItem::new("docs/guide.md", "guide.md")),
        TreeItem::new("README.md", "README.md"),
    ]
}

/// An uncontrolled tree (`src` expanded at first) writing down what it
/// reports as `log:…`; F5 reveals `src/ui/tree.rs` through the ref.
#[component]
fn Files() -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    let push = move |s: String| log.update(|l| l.push(s));
    let r = component_ref::<nsh_longbridge::Tree>();
    on_key("f5", move |_| {
        if let Some(api) = r.api::<TreeApi>() {
            api.reveal_item("src/ui/tree.rs".into());
        }
    });
    view()
        .p(px(20.0))
        .child(
            tree()
                .component_ref(&r)
                .app_class(Some("h-[300px] w-[240px]".into()))
                .items(file_items())
                .default_expanded(vec![SharedString::from("src")])
                .accessibility_label("Files")
                .on_expanded_change(move |ids: &Vec<SharedString>| {
                    push(format!("expanded={}", ids.join(",")))
                })
                .on_selected_change(move |id: &SharedString| push(format!("selected={id}")))
                .on_expand(move |id: &SharedString| push(format!("expand={id}")))
                .on_collapse(move |id: &SharedString| push(format!("collapse={id}")))
                .on_action(move |id: &SharedString| push(format!("action={id}"))),
        )
        .child(text(move || format!("log:{}", log.get().join(" "))))
}

fn log(app: &Headless) -> String {
    app.screen()
        .texts()
        .into_iter()
        .find_map(|t| t.strip_prefix("log:").map(str::to_owned))
        .unwrap_or_default()
}

fn settle(app: &mut Headless) {
    app.run_for(Duration::from_millis(300)).unwrap();
}

#[test]
fn screen_readers_hear_a_tree_of_items_with_levels_and_states() {
    let app = start::<Files>(true);
    let screen = app.screen();
    assert_eq!(screen.count("role:tree[Files]"), Ok(1));
    // src expanded: src, lib.rs, ui, docs, README.md.
    assert_eq!(screen.count("role:treeitem"), Ok(5));
    assert_eq!(
        screen.accessibility_level("role:treeitem[src]"),
        Ok(Some(1))
    );
    assert_eq!(
        screen.accessibility_level("role:treeitem[lib.rs]"),
        Ok(Some(2))
    );
    let state = |label: &str| {
        screen
            .accessibility_state(&format!("role:treeitem[{label}]"))
            .unwrap()
    };
    assert_eq!(state("src").expanded, Some(true));
    assert_eq!(state("docs").expanded, Some(false));
    assert_eq!(state("README.md").expanded, None);
    // The chevrons and the guides say nothing: one label per row.
    assert!(!screen.matches("role:image").unwrap_or(false));
}

#[test]
fn a_press_selects_a_row_and_expands_a_folder() {
    let mut app = start::<Files>(true);
    app.press("role:treeitem[docs]").unwrap();
    app.wait_for("role:treeitem[guide.md]").unwrap();
    assert!(app.screen().selected("role:treeitem[docs]").unwrap());
    assert_eq!(log(&app), "selected=docs expanded=src,docs expand=docs");
    // A disabled item takes no press.
    assert!(!app.screen().enabled("role:treeitem[old.md]").unwrap());
    app.wait(Duration::from_millis(600)).unwrap();
    assert!(app.press("role:treeitem[old.md]").is_err());
    settle(&mut app);
    assert_eq!(log(&app), "selected=docs expanded=src,docs expand=docs");
}

#[test]
fn the_keys_move_the_selection_expand_collapse_and_act() {
    let mut app = start::<Files>(true);
    app.press("role:treeitem[lib.rs]").unwrap();
    settle(&mut app);
    app.press_key("ArrowDown").unwrap();
    settle(&mut app);
    assert!(app.screen().selected("role:treeitem[ui]").unwrap());
    // Right expands, then goes to the first child; Return acts on a leaf.
    app.press_key("ArrowRight").unwrap();
    app.wait_for("role:treeitem[tree.rs]").unwrap();
    app.press_key("ArrowRight").unwrap();
    settle(&mut app);
    assert!(app.screen().selected("role:treeitem[tree.rs]").unwrap());
    app.press_key("Enter").unwrap();
    settle(&mut app);
    assert!(log(&app).ends_with("selected=src/ui/tree.rs action=src/ui/tree.rs"));
    // Left goes to the parent, then collapses it.
    app.press_key("ArrowLeft").unwrap();
    app.press_key("ArrowLeft").unwrap();
    app.wait_for_gone("role:treeitem[tree.rs]", Duration::from_secs(5))
        .unwrap();
    assert!(log(&app).ends_with("selected=src/ui expanded=src collapse=src/ui"));
    // Home and End; typeahead.
    app.press_key("End").unwrap();
    settle(&mut app);
    assert!(app.screen().selected("role:treeitem[README.md]").unwrap());
    app.press_key("Home").unwrap();
    settle(&mut app);
    assert!(app.screen().selected("role:treeitem[src]").unwrap());
    app.press_key("d").unwrap();
    settle(&mut app);
    assert!(app.screen().selected("role:treeitem[docs]").unwrap());
}

#[test]
fn reveal_item_expands_the_items_above_it() {
    let mut app = start::<Files>(true);
    app.press_key("F5").unwrap();
    app.wait_for("role:treeitem[tree.rs]").unwrap();
    assert_eq!(log(&app), "expanded=src,src/ui expand=src/ui");
}

/// A tree whose state the app sets and does not follow: `docs/guide.md`
/// selected, `docs` expanded.
#[component]
fn Fixed() -> impl IntoElement {
    let heard = signal(0_u32);
    view()
        .child(
            tree()
                .app_class(Some("h-[200px] w-[200px]".into()))
                .items(file_items())
                .expanded(Some(vec![SharedString::from("docs")]))
                .selected(Some(SharedString::from("docs/guide.md")))
                .on_selected_change(move |_: &SharedString| heard.update(|n| *n += 1))
                .on_expanded_change(move |_: &Vec<SharedString>| heard.update(|n| *n += 1)),
        )
        .child(text(move || format!("heard:{}", heard.get())))
}

#[test]
fn a_controlled_state_is_the_apps() {
    let mut app = start::<Fixed>(true);
    assert!(app.screen().selected("role:treeitem[guide.md]").unwrap());
    assert!(!app.screen().matches("role:treeitem[lib.rs]").unwrap());
    app.press("role:treeitem[src]").unwrap();
    app.wait_for("text:heard:2").unwrap();
    settle(&mut app);
    // Reported, not followed: the app did not set them.
    assert!(app.screen().selected("role:treeitem[guide.md]").unwrap());
    assert!(!app.screen().selected("role:treeitem[src]").unwrap());
    assert!(!app.screen().matches("role:treeitem[lib.rs]").unwrap());
}

/// A disabled tree.
#[component]
fn Disabled() -> impl IntoElement {
    tree()
        .app_class(Some("h-[200px] w-[200px]".into()))
        .items(file_items())
        .disabled(true)
        .accessibility_label("Off")
}

#[test]
fn a_disabled_tree_takes_no_press_and_is_dimmed() {
    let (mut app, styles) = start_styled::<Disabled>(true);
    // Every row is disabled for screen readers and takes no press.
    assert!(!app.screen().enabled("role:treeitem[docs]").unwrap());
    assert!(app.press("role:treeitem[docs]").is_err());
    settle(&mut app);
    assert!(!app.screen().matches("role:treeitem[guide.md]").unwrap());
    assert!(!app.screen().selected("role:treeitem[docs]").unwrap());
    assert_eq!(style(&app, &styles, "role:treeitem[docs]").opacity, 0.5);
}

/// The same items at each size, `docs` selected.
#[component]
fn Sizes() -> impl IntoElement {
    let at = |size: Size, id: &'static str| {
        tree()
            .test_id(id)
            .size(size)
            .app_class(Some("h-[120px] w-[200px]".into()))
            .items(vec![
                TreeItem::new(format!("{id}-a"), format!("{id} a"))
                    .child(TreeItem::new(format!("{id}-b"), format!("{id} b"))),
            ])
            .default_expanded(vec![SharedString::from(format!("{id}-a"))])
            .default_selected(Some(SharedString::from(format!("{id}-a"))))
    };
    view()
        .flex_row()
        .child(at(Size::Xs, "xs"))
        .child(at(Size::Sm, "sm"))
        .child(at(Size::Md, "md"))
        .child(at(Size::Lg, "lg"))
}

#[test]
fn rows_take_the_control_heights_by_size() {
    let app = start::<Sizes>(true);
    for (id, height) in [("xs", 24.0), ("sm", 28.0), ("md", 32.0), ("lg", 36.0)] {
        assert_eq!(
            size(&app, &format!("role:treeitem[{id} a]")).1,
            height,
            "{id}"
        );
    }
    let touch = start::<Sizes>(false);
    for (id, height) in [("xs", 44.0), ("sm", 44.0), ("md", 44.0), ("lg", 48.0)] {
        assert_eq!(
            size(&touch, &format!("role:treeitem[{id} a]")).1,
            height,
            "{id}"
        );
    }
}

/// Rows the app makes taller and square with `itemClass`; `docs`
/// expanded, `old.md` disabled.
#[component]
fn Restyled() -> impl IntoElement {
    view().p(px(20.0)).child(
        tree()
            .app_class(Some("h-[300px] w-[240px]".into()))
            .items(file_items())
            .default_expanded(vec![SharedString::from("docs")])
            .item_class(Some("h-[48px] px-[12px] rounded-none".into())),
    )
}

#[test]
fn an_item_class_overrides_the_rows_geometry() {
    let app = start::<Restyled>(true);
    assert_eq!(size(&app, "role:treeitem[docs]").1, 48.0);
    // The label stays in the middle of the taller row, the padding the
    // app's: 12, then the chevron (16) and the gap (4).
    let row = bounds(&app, "role:treeitem[docs]");
    let label = bounds(&app, "text:docs");
    let middle = |b: &Bounds<Points>| b.origin.y.0 + b.size.height.0 / 2.0;
    assert!((middle(&row) - middle(&label)).abs() < 1.0);
    assert_eq!(label.origin.x.0 - row.origin.x.0, 12.0 + 16.0 + 4.0);
}

#[test]
fn a_disabled_row_takes_no_hover_fill() {
    let mut app = start::<Restyled>(true);
    app.hover("role:treeitem[old.md]").unwrap();
    settle(&mut app);
    assert_eq!(fill(&app, "role:treeitem[old.md]"), None);
    // An enabled row under the pointer does.
    app.hover("role:treeitem[guide.md]").unwrap();
    settle(&mut app);
    assert_eq!(
        fill(&app, "role:treeitem[guide.md]"),
        light(TREE_ITEM_HOVER)
    );
}

#[test]
fn a_level_indents_by_a_chevron_and_the_gap() {
    let app = start::<Sizes>(true);
    // md: the chevron 16, the gap 4. The labels are the rows' texts.
    let x = |label: &str| bounds(&app, &format!("text:{label}")).origin.x.0;
    assert_eq!(x("md b") - x("md a"), 20.0);
    // sm: 14 + 4.
    assert_eq!(x("sm b") - x("sm a"), 18.0);
}

#[test]
fn the_selected_row_takes_the_menu_highlight_and_hover_half_of_it() {
    let mut app = start::<Sizes>(true);
    assert_eq!(light(TREE_ITEM_SELECTED), light(MENU_ITEM_FOCUS));
    assert_eq!(fill(&app, "role:treeitem[md a]"), light(TREE_ITEM_SELECTED));
    assert_eq!(fill(&app, "role:treeitem[md b]"), None);
    app.hover("role:treeitem[md b]").unwrap();
    settle(&mut app);
    assert_eq!(fill(&app, "role:treeitem[md b]"), light(TREE_ITEM_HOVER));
    // Selected under the pointer: still the selected fill.
    app.hover("role:treeitem[md a]").unwrap();
    settle(&mut app);
    assert_eq!(fill(&app, "role:treeitem[md a]"), light(TREE_ITEM_SELECTED));
}

/// A tree in a scope that changes the selected fill.
#[component]
fn Scoped() -> impl IntoElement {
    theme_scope()
        .tokens(ScopeTokens::new().set("tree-item-selected", "#2563eb"))
        .child(
            tree()
                .app_class(Some("h-[120px] w-[200px]".into()))
                .items(file_items())
                .default_selected(Some(SharedString::from("docs"))),
        )
}

#[test]
fn a_scope_reaches_the_selected_fill() {
    let app = start::<Scoped>(true);
    assert_eq!(fill(&app, "role:treeitem[docs]"), css("#2563eb"));
}

#[test]
fn the_keys_row_shows_a_ring_inside_it() {
    let (mut app, styles) = start_styled::<Files>(true);
    app.press_key("Tab").unwrap();
    app.press_key("ArrowDown").unwrap();
    settle(&mut app);
    assert!(app.screen().selected("role:treeitem[src]").unwrap());
    let ring = style(&app, &styles, "role:treeitem[src]")
        .effects
        .and_then(|e| e.box_shadows.iter().find(|b| b.inset).cloned());
    let ring = ring.expect("an inset ring on the keys' row");
    assert_eq!(ring.spread, px(3.0));
}

/// Rows drawn by the app (an icon mark before the label) and an empty
/// tree with the app's words.
#[component]
fn Custom() -> impl IntoElement {
    view()
        .child(
            tree()
                .app_class(Some("h-[120px] w-[200px]".into()))
                .items(file_items())
                .render_item(|entry: &TreeEntry| {
                    view()
                        .flex_row()
                        .child(text(if entry.folder { "[d]" } else { "[f]" }))
                        .child(text(entry.label.clone()))
                })
                .accessibility_label("Custom"),
        )
        .child(
            tree()
                .app_class(Some("h-[60px] w-[200px]".into()))
                .empty(text("Nothing here")),
        )
}

#[test]
fn render_item_draws_the_content_and_empty_shows_without_rows() {
    let app = start::<Custom>(true);
    assert!(app.shows("[d]"));
    // Screen readers still hear the item's label.
    assert!(app.screen().matches("role:treeitem[docs]").unwrap());
    assert!(app.shows("Nothing here"));
}
