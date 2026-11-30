//! `Spinner` in a headless engine: its size by `size` and from the control
//! it is in, its color in and out of the library's parts, what screen
//! readers get, and when it turns (not out of sight, not paused).

mod common;

use std::sync::{Arc, Mutex};

use common::{dark, size, start, start_dark, stroke};
use nsh_core::{
    Color, MountItem, Size as Viewport,
    animation::AnimationOp,
    platform::{Lifecycle, Os},
    prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_longbridge::{
    ScopeTokens, Size, button, card, foundation::motion, spinner, theme::semantic, theme_scope,
};
use nsh_testing::Headless;

/// Spinners of each size, one without, one with a label, and one inside a
/// small button.
#[component]
fn Spinners() -> impl IntoElement {
    view()
        .items_start()
        .gap(px(8.0))
        .child(spinner().test_id("xs").size(Size::Xs))
        .child(spinner().test_id("sm").size(Size::Sm))
        .child(spinner().test_id("md"))
        .child(spinner().test_id("lg").size(Size::Lg))
        .child(
            spinner()
                .test_id("orders")
                .accessibility_label("Loading orders"),
        )
        .child(
            button()
                .size(Size::Sm)
                .child(spinner().test_id("in-button"))
                .child("Syncing"),
        )
}

#[test]
fn its_side_follows_size_and_the_control_around_it() {
    for desktop in [true, false] {
        let app = start::<Spinners>(desktop);
        assert_eq!(size(&app, "id:xs"), (12.0, 12.0));
        assert_eq!(size(&app, "id:sm"), (14.0, 14.0));
        assert_eq!(size(&app, "id:md"), (16.0, 16.0));
        assert_eq!(size(&app, "id:lg"), (16.0, 16.0));
        assert_eq!(size(&app, "id:in-button"), (14.0, 14.0));
    }
}

#[test]
fn screen_readers_hear_a_busy_progress_indicator() {
    let app = start::<Spinners>(true);
    let screen = app.screen();
    assert!(screen.matches("role:progressbar[Loading]").unwrap());
    let orders = screen
        .accessibility_state("role:progressbar[Loading orders]")
        .unwrap();
    assert!(orders.busy);
}

/// A spinner in a plain view, one in a button, one in a card, and one
/// given a color by a class.
#[component]
fn Colors() -> impl IntoElement {
    view()
        .items_start()
        .gap(px(8.0))
        .child(view().child(spinner().test_id("plain")))
        .child(
            button()
                .child(spinner().test_id("in-button"))
                .child("Saving"),
        )
        .child(card().child(spinner().test_id("in-card")))
        .child(
            view().child(
                spinner()
                    .test_id("classed")
                    .app_class(Some("text-red-500".into())),
            ),
        )
}

#[test]
fn outside_the_librarys_parts_it_is_foreground_not_black() {
    let (app, strokes) = start_dark::<Colors>();
    assert_eq!(
        stroke(&app, &strokes, "id:plain"),
        dark(semantic::FOREGROUND)
    );
}

#[test]
fn inside_a_button_or_a_card_it_takes_their_text_color() {
    let (app, strokes) = start_dark::<Colors>();
    let in_button = stroke(&app, &strokes, "id:in-button");
    assert_eq!(in_button, dark(semantic::PRIMARY_FOREGROUND));
    assert_ne!(in_button, dark(semantic::FOREGROUND));
    assert_eq!(
        stroke(&app, &strokes, "id:in-card"),
        dark(semantic::CARD_FOREGROUND)
    );
}

#[test]
fn a_class_color_goes_over_foreground() {
    let (app, strokes) = start_dark::<Colors>();
    assert_eq!(
        stroke(&app, &strokes, "id:classed"),
        Color::parse("oklch(63.7% 0.237 25.331)").unwrap()
    );
}

/// A spinner and a view whose press pauses the library's loops (and lets
/// them go on at the next).
#[component]
fn Pausable() -> impl IntoElement {
    let hidden = signal(false);
    motion::set_loops_paused(move || hidden.get());
    view().items_start().gap(px(8.0)).child(spinner()).child(
        view()
            .test_id("hide")
            .size(px(40.0))
            .on_press(move || hidden.update(|h| *h = !*h)),
    )
}

/// A spinner in a scope that stills it.
#[component]
fn Stilled() -> impl IntoElement {
    theme_scope()
        .tokens(ScopeTokens::new().set("spinner-animate", "0"))
        .child(spinner())
}

/// How many endless turns `app` started and how many stops it sent, from
/// its first frame.
type Turns = Arc<Mutex<(usize, usize)>>;

fn start_turning<C: Component<Props = ()>>() -> (Headless, Turns) {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = Os::MacOs;
    let mut app = Headless::start(config).unwrap();
    let turns = Turns::default();
    let seen = turns.clone();
    app.observe(move |_, batch| {
        let mut turns = seen.lock().unwrap();
        for item in &batch.items {
            match item {
                MountItem::Animation(AnimationOp::StartComposite { .. }) => turns.0 += 1,
                MountItem::Animation(
                    AnimationOp::Stop { .. } | AnimationOp::StopAnimation { .. },
                ) => turns.1 += 1,
                _ => {}
            }
        }
    });
    app.first_render().unwrap();
    (app, turns)
}

fn started(turns: &Turns) -> usize {
    turns.lock().unwrap().0
}

fn stopped(turns: &Turns) -> bool {
    turns.lock().unwrap().1 > 0
}

#[test]
fn it_turns_unless_its_token_says_no() {
    let (_app, turns) = start_turning::<Pausable>();
    assert_eq!(started(&turns), 1);
    assert!(!stopped(&turns));
    let (_app, turns) = start_turning::<Stilled>();
    assert_eq!(started(&turns), 0, "spinner-animate: 0 in a scope");
}

/// Nobody sees a hidden app's spinner: it stops, and turns again when the
/// app shows. Losing the focus alone changes nothing.
#[test]
fn it_stops_while_the_app_is_out_of_sight() {
    let (mut app, turns) = start_turning::<Pausable>();
    app.set_environment("behind", |e| e.lifecycle = Lifecycle::Inactive)
        .unwrap();
    assert_eq!(started(&turns), 1, "visible, without the focus");
    assert!(!stopped(&turns));
    app.set_environment("hidden", |e| e.lifecycle = Lifecycle::Background)
        .unwrap();
    assert!(stopped(&turns));
    assert_eq!(started(&turns), 1);
    app.set_environment("shown", |e| e.lifecycle = Lifecycle::Active)
        .unwrap();
    assert_eq!(started(&turns), 2);
}

#[test]
fn the_app_pauses_the_loops_and_lets_them_go_on() {
    let (mut app, turns) = start_turning::<Pausable>();
    app.press("id:hide").unwrap();
    assert!(stopped(&turns));
    assert_eq!(started(&turns), 1);
    app.press("id:hide").unwrap();
    assert_eq!(started(&turns), 2);
}

/// It keeps turning with reduced motion: a still spinner looks stuck.
#[test]
fn it_turns_with_reduced_motion() {
    let (mut app, turns) = start_turning::<Pausable>();
    app.set_environment("reduce motion", |e| e.reduce_motion = true)
        .unwrap();
    assert_eq!(started(&turns), 1);
    assert!(!stopped(&turns));
}
