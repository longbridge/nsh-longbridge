//! What the component tests share: a headless engine on a desktop or a
//! phone, reading a view's size, fill and corner radius, a token's value,
//! and the color a drawing strokes in the dark appearance.

#![allow(dead_code, unreachable_pub)]

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use nsh_core::{
    Color, MountItem, NodeId, Size as Viewport, ViewStyle,
    canvas::{CanvasOp, Paint},
    platform::{ColorScheme, Os, SizeClass},
    prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;
use nsh_ui::theme::{Token, kind};

/// `C` on an 800 × 600 window of a Mac (`desktop`) or an iPhone, with a
/// clock the test moves.
pub fn start<C: Component<Props = ()>>(desktop: bool) -> Headless {
    start_on::<C>(if desktop { Os::MacOs } else { Os::Ios })
}

/// The width class of the tests' 800-point window on `os`: compact on iOS,
/// where these tests stand for a phone. An iPhone regular in both width and
/// height is a foldable's inner screen, whose menus are popups (nsh#6690).
/// Elsewhere the window's own.
pub fn width_class(os: Os) -> Option<SizeClass> {
    (os == Os::Ios).then_some(SizeClass::Compact)
}

/// `C` as [`start`] makes it, on `os`: for what differs between
/// platforms, such as the keyboard's focus showing a tooltip, which it
/// does not on macOS and iOS.
pub fn start_on<C: Component<Props = ()>>(os: Os) -> Headless {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = os;
    config.environment.horizontal_size_class = width_class(os);
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

/// `C` as [`start`] makes it on a desktop, in a right-to-left layout.
pub fn start_rtl<C: Component<Props = ()>>() -> Headless {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = Os::MacOs;
    config.environment.rtl = true;
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

/// The TSX app at `entry` (from the crate's root), with `nsh/base` and
/// the library as its UI sets, as [`start`] makes it.
pub fn start_tsx(entry: &str, desktop: bool) -> Headless {
    let sets = vec![nsh_base::registry(), nsh_ui::registry()];
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(entry);
    let bundle = nsh_testing::compile_tsx(&path, &sets).unwrap();
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ui_sets: sets,
        ..EngineConfig::new(bundle)
    };
    config.environment.os = if desktop { Os::MacOs } else { Os::Ios };
    config.environment.horizontal_size_class = width_class(config.environment.os);
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

/// Where `selector` is.
pub fn bounds(app: &Headless, selector: &str) -> nsh_core::geometry::Bounds<Points> {
    app.screen()
        .layout(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("no {selector}"))
        .bounds
}

/// The width and height of `selector`.
pub fn size(app: &Headless, selector: &str) -> (f32, f32) {
    let b = bounds(app, selector);
    (b.size.width.0, b.size.height.0)
}

/// The fill of `selector` (`None`: transparent).
pub fn fill(app: &Headless, selector: &str) -> Option<u32> {
    app.screen()
        .view_style(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("no {selector}"))
        .background_color
}

/// What `token` resolves to with `nsh/base`'s default theme, in the light
/// appearance, as a fill reads.
pub fn light(token: Token<kind::Color>) -> Option<u32> {
    let tokens = nsh_base::Theme::default().into_tokens();
    let c = nsh_ui::theme::resolve_color_in(&tokens, &[], true, token);
    Some(nsh_core::Color::from(c.light).0).filter(|c| c & 0xff != 0)
}

/// What `token` resolves to with `nsh/base`'s default theme, with a
/// pointer.
pub fn length(token: Token<kind::Length>) -> f32 {
    let tokens = nsh_base::Theme::default().into_tokens();
    nsh_ui::theme::resolve_number_in(&tokens, &[], true, token)
}

/// Every view's style as the host last got it, by node.
pub type Styles = Arc<Mutex<HashMap<NodeId, ViewStyle>>>;

/// Keeps every style `app` sends from now on (call it before the first
/// render to have them all).
pub fn watch_styles(app: &mut Headless) -> Styles {
    let styles = Styles::default();
    let seen = styles.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::ViewStyle { id, style } = item {
                seen.lock().unwrap().insert(*id, (**style).clone());
            }
        }
    });
    styles
}

/// `C` as [`start`] makes it, with every style it sends kept from the
/// first frame.
pub fn start_styled<C: Component<Props = ()>>(desktop: bool) -> (Headless, Styles) {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = if desktop { Os::MacOs } else { Os::Ios };
    config.environment.horizontal_size_class = width_class(config.environment.os);
    let mut app = Headless::start(config).unwrap();
    let styles = watch_styles(&mut app);
    app.first_render().unwrap();
    (app, styles)
}

/// The style the host last got for `selector`.
pub fn style(app: &Headless, styles: &Styles, selector: &str) -> ViewStyle {
    let id = app.screen().id(selector).unwrap();
    styles
        .lock()
        .unwrap()
        .get(&id)
        .cloned()
        .unwrap_or_else(|| panic!("no style for {selector}"))
}

/// The corner radius the host last got for `selector`.
pub fn radius(app: &Headless, styles: &Styles, selector: &str) -> f32 {
    style(app, styles, selector).border_radius.0
}

/// A CSS color as a fill reads.
pub fn css(color: &str) -> Option<u32> {
    Some(nsh_core::Color::parse(color).unwrap().0)
}

/// The color each drawing strokes in, by node.
pub type Strokes = Arc<Mutex<HashMap<NodeId, Option<Color>>>>;

/// `C` as [`start`] makes it on a desktop, in the dark appearance, with the
/// color each drawing strokes in (an svg's `currentColor`), as the host
/// gets it.
pub fn start_dark<C: Component<Props = ()>>() -> (Headless, Strokes) {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = Os::MacOs;
    config.environment.color_scheme = ColorScheme::Dark;
    let mut app = Headless::start(config).unwrap();
    let strokes = watch_strokes(&mut app);
    app.first_render().unwrap();
    (app, strokes)
}

/// The TSX app at `entry` as [`start_tsx`] makes it on a desktop, in the
/// dark appearance, with the color each drawing strokes in.
pub fn start_tsx_dark(entry: &str) -> (Headless, Strokes) {
    let sets = vec![nsh_base::registry(), nsh_ui::registry()];
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(entry);
    let bundle = nsh_testing::compile_tsx(&path, &sets).unwrap();
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ui_sets: sets,
        ..EngineConfig::new(bundle)
    };
    config.environment.os = Os::MacOs;
    config.environment.color_scheme = ColorScheme::Dark;
    let mut app = Headless::start(config).unwrap();
    let strokes = watch_strokes(&mut app);
    app.first_render().unwrap();
    (app, strokes)
}

/// Keeps the color each drawing `app` sends from now on strokes in.
pub fn watch_strokes(app: &mut Headless) -> Strokes {
    let strokes = Strokes::default();
    let seen = strokes.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::Canvas { id, drawing } = item {
                let stroke = drawing.ops.iter().find_map(|op| match op {
                    CanvasOp::StrokeStyle(Paint::Color(c)) => Some(*c),
                    _ => None,
                });
                seen.lock().unwrap().insert(*id, stroke);
            }
        }
    });
    strokes
}

/// The color the drawing at `selector` strokes in.
pub fn stroke(app: &Headless, strokes: &Strokes, selector: &str) -> Color {
    let node = app.screen().id(selector).unwrap();
    strokes.lock().unwrap()[&node].unwrap_or_else(|| panic!("{selector} strokes nothing"))
}

/// What `token` resolves to with `nsh/base`'s default theme, in the dark
/// appearance.
pub fn dark(token: Token<kind::Color>) -> Color {
    let tokens = nsh_base::Theme::default().into_tokens();
    let c = nsh_ui::theme::resolve_color_in(&tokens, &[], true, token);
    Color::from(c.dark)
}

/// The text showing `words`: its paragraph's strut, the line height the
/// platforms lay every line of it at, is at least its words' own line
/// height. A shorter strut cuts the words on the platforms, while the
/// headless layout lays each span at its own line height and shows
/// nothing wrong.
pub fn assert_strut_fits_words(app: &Headless, words: &str) {
    let nodes = app.screen().layout_nodes();
    let text = nodes
        .iter()
        .filter_map(|n| n.text.as_ref())
        .find(|t| t.text.text == words)
        .unwrap_or_else(|| panic!("no text {words:?}"));
    let strut = text
        .text
        .paragraph_strut
        .as_ref()
        .unwrap_or_else(|| panic!("{words:?}: no strut"));
    let line = text
        .text
        .spans
        .iter()
        .map(|span| span.style.line_height.0)
        .fold(0.0_f32, f32::max);
    assert!(
        strut.line_height.0 >= line,
        "{words:?}: its strut's line height {} is shorter than its words' {line}",
        strut.line_height.0
    );
}

/// The element `selector` names is placed as it is, beside the text
/// showing `words`: both in the same view, not in a text (where it would
/// be an attachment on the text's line).
pub fn assert_beside_words(app: &Headless, selector: &str, words: &str) {
    let nodes = app.screen().layout_nodes();
    let of = app.screen().id(selector).unwrap();
    let node = |id: NodeId| {
        nodes
            .iter()
            .find(|n| n.id == id)
            .unwrap_or_else(|| panic!("no view {id}"))
    };
    let element = node(of);
    let text = nodes
        .iter()
        .find(|n| n.text.as_ref().is_some_and(|t| t.text.text == words))
        .unwrap_or_else(|| panic!("no text {words:?}"));
    assert_eq!(
        element.parent, text.parent,
        "{selector} is beside the text {words:?}"
    );
    assert!(
        node(element.parent).text.is_none(),
        "{selector} is not in a text"
    );
}

/// Moves the keyboard focus to the next control (Tab) and lets its focus
/// look settle.
pub fn tab(app: &mut Headless) {
    app.press_key("Tab").unwrap();
    app.run_for(std::time::Duration::from_millis(300)).unwrap();
}

/// The focus ring among the shadows the host last got for `node`: the one
/// that spreads, in a color that shows (`None`: no ring).
pub fn focus_ring(styles: &Styles, node: NodeId) -> Option<nsh_core::BoxShadow> {
    let styles = styles.lock().unwrap();
    styles
        .get(&node)?
        .effects
        .as_ref()?
        .box_shadows
        .iter()
        .find(|b| b.spread > px(0.0) && b.color.0 & 0xff != 0)
        .cloned()
}

/// The names of the buttons on the screen, in the order screen readers meet
/// them.
pub fn button_order(app: &Headless) -> Vec<String> {
    let mut names = Vec::new();
    let mut rest = vec![app.screen().accessibility(None).unwrap().unwrap()];
    while let Some(node) = rest.pop() {
        if node.role == Some(AccessibilityRole::Button) {
            names.push(node.name);
        }
        rest.extend(node.children.into_iter().rev());
    }
    names
}

/// The parent of the node `selector` names.
pub fn parent_of(app: &Headless, selector: &str) -> NodeId {
    let id = app.screen().id(selector).unwrap();
    app.screen()
        .layout_nodes()
        .iter()
        .find(|n| n.id == id)
        .unwrap()
        .parent
}

/// Whether the view `over` is drawn over the view `under`: the branch
/// holding `over` comes after the one holding `under` where the two meet
/// (a later child is drawn over the ones before it, and a popup opened in
/// a dialog is a later layer of the dialog's modal).
pub fn drawn_over(app: &Headless, over: &str, under: &str) -> bool {
    let nodes = app.screen().layout_nodes();
    let chain = |selector: &str| {
        let mut id = app.screen().id(selector).unwrap();
        let mut chain = vec![id];
        while let Some(node) = nodes.iter().find(|n| n.id == id) {
            id = node.parent;
            chain.push(id);
        }
        chain.reverse();
        chain
    };
    let (a, b) = (chain(over), chain(under));
    let shared = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let place = |id: NodeId| nodes.iter().position(|n| n.id == id).unwrap();
    place(a[shared]) > place(b[shared])
}

/// Tabs to the first control on the screen and then to the second, and
/// checks the focus ring each draws while focused, on the node `frame`
/// finds for it (the control, or the frame that draws its look): the
/// first's outside its edge (the default), the second's inside it (a
/// `ring-inset` class), of the same width and color; and the first's gone
/// once the focus left it.
pub fn assert_rings_outside_then_inside(
    app: &mut Headless,
    styles: &Styles,
    frame: impl Fn(&Headless, &str) -> NodeId,
) {
    let outside = frame(app, "Outside");
    let inside = frame(app, "Inside");
    tab(app);
    let ring = focus_ring(styles, outside).expect("a ring around the first control");
    assert!(!ring.inset, "outside by default: {ring:?}");
    tab(app);
    let inner = focus_ring(styles, inside).expect("a ring in the second control");
    assert!(inner.inset, "inside the edge: {inner:?}");
    assert_eq!((inner.spread, inner.color), (ring.spread, ring.color));
    assert!(focus_ring(styles, outside).is_none());
}

/// The warnings the library has logged in this test process (debug
/// builds' `log::warn!`), from the first call on: it installs a logger
/// that keeps them. Tests run side by side, so a test looks for its own
/// words.
pub fn warnings() -> Vec<String> {
    struct Keep;
    static KEPT: Mutex<Vec<String>> = Mutex::new(Vec::new());
    static KEEP: Keep = Keep;
    impl log::Log for Keep {
        fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
            metadata.level() <= log::Level::Warn
        }
        fn log(&self, record: &log::Record<'_>) {
            if self.enabled(record.metadata()) {
                KEPT.lock().unwrap().push(record.args().to_string());
            }
        }
        fn flush(&self) {}
    }
    static INSTALL: std::sync::Once = std::sync::Once::new();
    INSTALL.call_once(|| {
        log::set_logger(&KEEP).expect("another logger is installed");
        log::set_max_level(log::LevelFilter::Warn);
    });
    KEPT.lock().unwrap().clone()
}

/// Whether a warning holding `words` was logged ([`warnings`]).
pub fn warned(words: &str) -> bool {
    warnings().iter().any(|w| w.contains(words))
}

/// Counts, from here on, the panics of a signal read or written after its
/// owner was disposed. The engine catches a component's panic and carries
/// on (headless, a binding's is only logged; on the web it stops the app),
/// so only the panic hook sees one.
pub fn disposed_reads() -> &'static std::sync::atomic::AtomicUsize {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DISPOSED: AtomicUsize = AtomicUsize::new(0);
    static HOOK: std::sync::Once = std::sync::Once::new();
    HOOK.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if info.to_string().contains("after its owner was disposed") {
                DISPOSED.fetch_add(1, Ordering::SeqCst);
            }
            previous(info);
        }));
    });
    &DISPOSED
}
