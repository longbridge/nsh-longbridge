//! Where a list opens against what opened it, in a headless engine, at
//! every size: the titles of a `Select`'s and a `Combobox`'s list start
//! where the field's text does (the Design Guides' "Inputs and lists share
//! padding"), group headings too; the chosen row's check stands under the
//! `Select`'s chevron; each list's start edge is its field's; and a
//! `DropdownMenu` opens on its trigger's start edge. A list opened from a
//! field that does not line up is a defect: a new field that opens a list
//! adds its case here.

mod common;

use std::{
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};

use common::{bounds, length, start};
use nsh_core::{NodeId, geometry::Bounds, prelude::*};
use nsh_longbridge::{
    ButtonVariant, SelectItem, Size, button, combobox, components::input::padding_token,
    dropdown_menu, dropdown_menu_item, select, theme::semantic::BORDER_WIDTH,
};
use nsh_testing::Headless;

const SIZES: [Size; 4] = [Size::Xs, Size::Sm, Size::Md, Size::Lg];

/// The size the fixtures below take: one app per size.
static SIZE: AtomicUsize = AtomicUsize::new(0);

fn size() -> Size {
    SIZES[SIZE.load(Ordering::SeqCst)]
}

fn items() -> Vec<SelectItem> {
    vec![
        SelectItem::new("apple", "Apple").group("Fruits"),
        SelectItem::new("banana", "Banana").group("Fruits"),
    ]
}

/// A select of [`size`] with "Apple" chosen, on a side of its trigger.
#[component]
fn Chosen() -> impl IntoElement {
    view().pt(px(40.0)).pl(px(40.0)).child(
        select()
            .items(items())
            .size(size())
            .cover(Some(false))
            .default_value(Some(SharedString::from("apple")))
            .accessibility_label("Fruit")
            .app_class(Some("w-[180px]".into())),
    )
}

/// A combobox of [`size`].
#[component]
fn Typed() -> impl IntoElement {
    view().pt(px(40.0)).pl(px(40.0)).w(px(300.0)).child(
        combobox()
            .items(items())
            .size(size())
            .placeholder("Pick a fruit")
            .accessibility_label("Fruit"),
    )
}

/// A dropdown menu on an outline button.
#[component]
fn Menu() -> impl IntoElement {
    view().pt(px(40.0)).pl(px(120.0)).items_start().child(
        dropdown_menu()
            .trigger(button().variant(ButtonVariant::Outline).child("Open"))
            .child(dropdown_menu_item().child("Profile"))
            .child(dropdown_menu_item().child("A much longer item")),
    )
}

fn each_size(mut check: impl FnMut(Size)) {
    for (i, size) in SIZES.into_iter().enumerate() {
        SIZE.store(i, Ordering::SeqCst);
        check(size);
    }
}

fn open(app: &mut Headless, selector: &str) {
    app.press(selector).unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
}

/// The children of `selector`'s view, from its start to its end, with
/// their bounds.
fn children(app: &Headless, selector: &str) -> Vec<(NodeId, Bounds<Points>)> {
    let screen = app.screen();
    let parent = screen.id(selector).unwrap();
    let mut children: Vec<_> = screen
        .layout_nodes()
        .into_iter()
        .filter(|n| n.parent == parent)
        .map(|n| (n.id, n.bounds))
        .collect();
    children.sort_by(|a, b| a.1.origin.x.0.total_cmp(&b.1.origin.x.0));
    children
}

/// The surface (the nearest view around `selector` with a fill).
fn surface(app: &Headless, selector: &str) -> Bounds<Points> {
    let nodes = app.screen().layout_nodes();
    let mut at = app.screen().id(selector).unwrap();
    loop {
        let parent = nodes.iter().find(|n| n.id == at).unwrap().parent;
        let style = app.screen().view_style(&format!("view:{parent}")).unwrap();
        if style.is_some_and(|s| s.background_color.is_some()) {
            return nodes.iter().find(|n| n.id == parent).unwrap().bounds;
        }
        at = parent;
    }
}

#[test]
fn a_selects_titles_and_headings_start_where_its_value_does() {
    each_size(|size| {
        let mut app = start::<Chosen>(true);
        let trigger = bounds(&app, "role:combobox[Fruit]");
        let value = bounds(&app, "text:Apple").origin.x;
        assert_eq!(
            (value - trigger.origin.x).0,
            length(BORDER_WIDTH) + length(padding_token(size)),
            "{size:?}"
        );
        open(&mut app, "role:combobox[Fruit]");
        let list = surface(&app, "role:option[Banana]");
        assert_eq!(list.origin.x, trigger.origin.x, "{size:?}: the start edge");
        assert_eq!(
            bounds(&app, "text:Banana").origin.x,
            value,
            "{size:?}: a title"
        );
        assert_eq!(
            bounds(&app, "text:Fruits").origin.x,
            value,
            "{size:?}: a heading"
        );
    });
}

#[test]
fn the_chosen_rows_check_stands_under_the_selects_chevron() {
    each_size(|size| {
        let mut app = start::<Chosen>(true);
        let chevron = children(&app, "role:combobox[Fruit]").last().unwrap().1;
        open(&mut app, "role:combobox[Fruit]");
        // The row's content (wrapped by the row) is the title, then the check.
        let mut content = children(&app, "role:option[Apple]");
        while content.len() == 1 {
            content = children(&app, &format!("view:{}", content[0].0));
        }
        let check = content.last().unwrap().1;
        assert_eq!(check.origin.x, chevron.origin.x, "{size:?}");
        assert_eq!(check.size.width, chevron.size.width, "{size:?}");
    });
}

#[test]
fn a_comboboxs_titles_start_where_its_text_does() {
    each_size(|size| {
        let mut app = start::<Typed>(true);
        // The input inside the field's edge, its text after its padding.
        let input = bounds(&app, "role:combobox[Fruit]");
        let field = input.origin.x.0 - length(BORDER_WIDTH);
        let text = input.origin.x.0 + length(padding_token(size));
        open(&mut app, "role:combobox[Fruit]");
        let list = surface(&app, "role:option[Banana]");
        assert_eq!(list.origin.x.0, field, "{size:?}: the start edge");
        assert_eq!(
            bounds(&app, "text:Banana").origin.x.0,
            text,
            "{size:?}: a title"
        );
    });
}

#[test]
fn a_dropdown_menu_opens_on_its_triggers_start_edge() {
    let mut app = start::<Menu>(true);
    let trigger = bounds(&app, "role:button[Open]");
    open(&mut app, "role:button[Open]");
    let menu = surface(&app, "role:menuitem[Profile]");
    assert_eq!(menu.origin.x, trigger.origin.x);
    assert!(menu.origin.y > trigger.origin.y + trigger.size.height);
}
