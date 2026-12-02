//! `Shimmer` in a headless engine: the words and the highlight's copy of
//! them in their colors, the copy lying exactly over the words (one line
//! or several), screen readers hearing the words once, the highlight
//! sweeping where masks are drawn and pulsing where they are not, in the
//! reading direction, and when it is still (reduced motion, out of sight,
//! paused, its token).

mod common;

use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
};

use common::{css, dark, start, start_dark, start_rtl};
use nsh_core::{
    Color, MountItem, Size as Viewport,
    animation::{AnimationOp, Composite, Driver},
    platform::{Lifecycle, Os},
    prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_longbridge::{
    ScopeTokens,
    components::shimmer::{SHIMMER_FOREGROUND, SHIMMER_HIGHLIGHT_FOREGROUND},
    foundation::motion,
    shimmer, theme_scope,
};
use nsh_testing::Headless;

const WORDS: &str = "Thinking…";
const LONG: &str = "Reading the quarterly report and the notes from the review…";

/// One line, a line that wraps in a narrow column, one in a scope with
/// its own colors, and a view whose press pauses the library's loops (and
/// lets them go on at the next).
#[component]
fn Words() -> impl IntoElement {
    let hidden = signal(false);
    motion::set_loops_paused(move || hidden.get());
    view()
        .items_start()
        .gap(px(8.0))
        .p(px(10.0))
        .child(shimmer().test_id("one").children(WORDS))
        .child(
            view()
                .w(px(120.0))
                .child(shimmer().test_id("long").children(LONG)),
        )
        .child(
            theme_scope()
                .tokens(
                    ScopeTokens::new()
                        .set("shimmer-foreground", "#93c5fd")
                        .set("shimmer-highlight-foreground", "#1d4ed8"),
                )
                .child(shimmer().test_id("scoped").children("Scoped")),
        )
        .child(
            view()
                .test_id("hide")
                .size(px(40.0))
                .on_press(move || hidden.update(|h| *h = !*h)),
        )
}

/// A shimmer in a scope that stills it.
#[component]
fn Stilled() -> impl IntoElement {
    theme_scope()
        .tokens(ScopeTokens::new().set("shimmer-animate", "0"))
        .child(shimmer().children(WORDS))
}

/// A shimmer whose words change on a press.
#[component]
fn Changing() -> impl IntoElement {
    let words = signal(SharedString::from("Thinking…"));
    view()
        .items_start()
        .child(shimmer().test_id("one").children(move || words.get()))
        .child(
            view()
                .test_id("next")
                .size(px(40.0))
                .on_press(move || words.set("Searching twelve sources…".into())),
        )
}

/// The frame of the `n`th text showing `words` (0: the words, 1: the
/// highlight's copy).
fn copy_bounds(app: &Headless, words: &str, n: usize) -> Bounds<Points> {
    app.screen()
        .layout(&format!("text:{words} >> nth={n}"))
        .unwrap()
        .unwrap_or_else(|| panic!("no text {n} of {words}"))
        .bounds
}

#[test]
fn the_highlights_copy_lies_over_the_words() {
    let app = start::<Words>(true);
    assert_eq!(app.screen().count(&format!("text:{WORDS}")), Ok(2));
    assert_eq!(copy_bounds(&app, WORDS, 0), copy_bounds(&app, WORDS, 1));
    // Wrapped the same way in a narrow column: as many lines, as tall.
    let (words, copy) = (copy_bounds(&app, LONG, 0), copy_bounds(&app, LONG, 1));
    assert!(words.size.height.0 > 40.0, "it wraps: {words:?}");
    assert_eq!(words, copy);
}

#[test]
fn it_is_as_wide_as_its_words() {
    let app = start::<Words>(true);
    let root = app.screen().layout("id:one").unwrap().unwrap().bounds;
    assert_eq!(root, copy_bounds(&app, WORDS, 0));
}

/// The words in `shimmer-foreground`, the copy in
/// `shimmer-highlight-foreground`; a scope's colors reach both.
#[test]
fn its_colors_are_its_tokens_and_a_scope_reaches_them() {
    let (app, _) = start_dark::<Words>();
    let color = |selector: &str| app.screen().span_style(selector).unwrap().color;
    assert_eq!(
        color(&format!("text:{WORDS} >> nth=0")),
        dark(SHIMMER_FOREGROUND)
    );
    assert_eq!(
        color(&format!("text:{WORDS} >> nth=1")),
        dark(SHIMMER_HIGHLIGHT_FOREGROUND)
    );
    assert_eq!(Some(color("text:Scoped >> nth=0").0), css("#93c5fd"));
    assert_eq!(Some(color("text:Scoped >> nth=1").0), css("#1d4ed8"));
    assert_ne!(dark(SHIMMER_FOREGROUND), Color::default());
}

/// The highlight's copy is hidden from screen readers; the words are not.
#[test]
fn screen_readers_hear_the_words_once() {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<Words>())
    };
    config.environment.os = Os::MacOs;
    let mut app = Headless::start(config).unwrap();
    let hidden = Arc::new(Mutex::new(HashSet::new()));
    let seen = hidden.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::ViewProps { id, props } = item
                && props.accessibility.hidden
            {
                seen.lock().unwrap().insert(*id);
            }
        }
    });
    app.first_render().unwrap();
    let id = |n: usize| {
        app.screen()
            .id(&format!("text:{WORDS} >> nth={n}"))
            .unwrap()
    };
    let hidden = hidden.lock().unwrap();
    assert!(!hidden.contains(&id(0)), "the words");
    assert!(hidden.contains(&id(1)), "the highlight's copy");
}

/// What `app` started and stopped from its first frame: each endless
/// animation of a value, by the values its runs move to.
#[derive(Default)]
struct Seen {
    starts: Vec<Vec<f32>>,
    stops: usize,
    masks: usize,
}

type Runs = Arc<Mutex<Seen>>;

/// The targets of a composite's runs, in order.
fn targets(c: &Composite, out: &mut Vec<f32>) {
    match c {
        Composite::Run {
            driver: Driver::Timing { to, .. },
            ..
        } => out.push(*to),
        Composite::Run { .. } | Composite::Delay(_) => {}
        Composite::Sequence(all) | Composite::Parallel { children: all, .. } => {
            all.iter().for_each(|c| targets(c, out))
        }
        Composite::Loop { child, .. } => targets(child, out),
    }
}

fn start_on<C: Component<Props = ()>>(os: Os, rtl: bool) -> (Headless, Runs) {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = os;
    config.environment.rtl = rtl;
    let mut app = Headless::start(config).unwrap();
    let runs = Runs::default();
    let seen = runs.clone();
    app.observe(move |_, batch| {
        let mut seen = seen.lock().unwrap();
        for item in &batch.items {
            match item {
                MountItem::Animation(AnimationOp::StartComposite { spec, .. }) => {
                    if matches!(
                        spec,
                        Composite::Loop {
                            iterations: None,
                            ..
                        }
                    ) {
                        let mut to = Vec::new();
                        targets(spec, &mut to);
                        seen.starts.push(to);
                    }
                }
                MountItem::Animation(AnimationOp::Stop { .. }) => seen.stops += 1,
                MountItem::ViewStyle { style, .. }
                    if style
                        .effects
                        .as_ref()
                        .is_some_and(|e| !e.mask_images.is_empty()) =>
                {
                    seen.masks += 1
                }
                _ => {}
            }
        }
    });
    app.first_render().unwrap();
    (app, runs)
}

fn started(runs: &Runs) -> Vec<Vec<f32>> {
    runs.lock().unwrap().starts.clone()
}

/// Where masks are drawn, each highlight sweeps from fully before its
/// words (the band's width, 64, before their start) to their end, in a
/// left-to-right layout.
#[test]
fn it_sweeps_across_the_words_where_masks_are_drawn() {
    let (app, runs) = start_on::<Words>(Os::MacOs, false);
    let one = copy_bounds(&app, WORDS, 0).size.width.0;
    let starts = started(&runs);
    assert_eq!(starts.len(), 3, "{starts:?}");
    assert!(
        starts
            .iter()
            .any(|to| to.first() == Some(&-64.0) && to.last() == Some(&one)),
        "{starts:?}"
    );
    assert!(runs.lock().unwrap().masks >= 3, "each band fades its edges");
}

/// In a right-to-left layout it sweeps from the words' end (on the
/// right) to fully before their start.
#[test]
fn it_sweeps_in_the_reading_direction() {
    let (app, runs) = start_on::<Words>(Os::MacOs, true);
    let one = copy_bounds(&app, WORDS, 0).size.width.0;
    assert!(
        started(&runs)
            .iter()
            .any(|to| to.first() == Some(&one) && to.last() == Some(&-64.0)),
        "{:?}",
        started(&runs)
    );
}

/// Windows draws no masks: the highlight pulses over the whole text.
#[test]
fn it_pulses_where_masks_are_not_drawn() {
    let (_app, runs) = start_on::<Words>(Os::Windows, false);
    let starts = started(&runs);
    assert_eq!(starts.len(), 3, "{starts:?}");
    assert!(
        starts.iter().all(|to| to.ends_with(&[1.0, 0.0])),
        "{starts:?}"
    );
    assert_eq!(runs.lock().unwrap().masks, 0);
}

#[test]
fn it_is_still_with_its_token_at_0() {
    let (_app, runs) = start_on::<Stilled>(Os::MacOs, false);
    assert!(started(&runs).is_empty());
}

#[test]
fn it_is_still_with_reduced_motion_and_follows_the_setting() {
    let (mut app, runs) = start_on::<Words>(Os::MacOs, false);
    let before = runs.lock().unwrap().stops;
    app.set_environment("reduce motion", |e| e.reduce_motion = true)
        .unwrap();
    assert_eq!(runs.lock().unwrap().stops - before, 3);
    assert_eq!(started(&runs).len(), 3);
    app.set_environment("motion again", |e| e.reduce_motion = false)
        .unwrap();
    assert_eq!(started(&runs).len(), 6);
}

/// Nobody sees a hidden app's shimmer: it stops, and sweeps again when the
/// app shows. Losing the focus alone changes nothing.
#[test]
fn it_stops_while_the_app_is_out_of_sight() {
    let (mut app, runs) = start_on::<Words>(Os::MacOs, false);
    let before = runs.lock().unwrap().stops;
    app.set_environment("behind", |e| e.lifecycle = Lifecycle::Inactive)
        .unwrap();
    assert_eq!(
        runs.lock().unwrap().stops,
        before,
        "visible, without the focus"
    );
    app.set_environment("hidden", |e| e.lifecycle = Lifecycle::Background)
        .unwrap();
    assert_eq!(runs.lock().unwrap().stops - before, 3);
    app.set_environment("shown", |e| e.lifecycle = Lifecycle::Active)
        .unwrap();
    assert_eq!(started(&runs).len(), 6);
}

#[test]
fn the_app_pauses_the_loops_and_lets_them_go_on() {
    let (mut app, runs) = start_on::<Words>(Os::MacOs, false);
    let before = runs.lock().unwrap().stops;
    app.press("id:hide").unwrap();
    assert_eq!(runs.lock().unwrap().stops - before, 3);
    app.press("id:hide").unwrap();
    assert_eq!(started(&runs).len(), 6);
}

/// New words: the copy says them too, over them, and the sweep starts
/// again for their width.
#[test]
fn new_words_shimmer_too() {
    let (mut app, runs) = start_on::<Changing>(Os::MacOs, false);
    app.press("id:next").unwrap();
    let words = "Searching twelve sources…";
    assert_eq!(copy_bounds(&app, words, 0), copy_bounds(&app, words, 1));
    let width = copy_bounds(&app, words, 0).size.width.0;
    assert_eq!(started(&runs).last().and_then(|to| to.last()), Some(&width));
}

/// In a right-to-left layout the copy lies over the words too.
#[test]
fn it_lies_over_its_words_right_to_left() {
    let app = start_rtl::<Words>();
    assert_eq!(copy_bounds(&app, WORDS, 0), copy_bounds(&app, WORDS, 1));
    assert_eq!(copy_bounds(&app, LONG, 0), copy_bounds(&app, LONG, 1));
}
