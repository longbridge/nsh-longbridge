//! Press feedback: a control sinks while held. And what a control tells
//! the app about a press ([`PressInfo`]) and the focus coming and going,
//! heard on the root of the `nsh/base` component it is drawn on.

use std::rc::Rc;

use nsh_core::{element::StyleRefinement, prelude::*};

use super::size::pointer;

/// How far a button sinks while pressed.
pub const BUTTON_SCALE: f32 = 0.97;
/// How far a small control (a checkbox, a radio) sinks while pressed.
pub const SMALL_SCALE: f32 = 0.9;

/// The pressed style: sinks to `scale` while held, unless `idle` (disabled,
/// loading) or the user asked for reduced motion. Use it in the control's
/// `.active(..)`.
pub fn press(
    s: StyleRefinement,
    scale: f32,
    idle: impl Fn() -> bool + Copy + 'static,
) -> StyleRefinement {
    s.scale(move || {
        if idle() || reduce_motion() {
            1.0_f32
        } else {
            scale
        }
    })
}

/// What made a press.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PressSource {
    /// A mouse, a touchpad or a pen.
    #[default]
    Pointer,
    /// A finger: every pointer press on a touch screen (where the library
    /// takes its touch sizes).
    Touch,
    /// No pointer: the keyboard (Enter or Space while focused) or an
    /// assistive technology's activation.
    Keyboard,
}

nsh_core::static_reactive!(PressSource: PressSource);

/// How a press was made (`onPressInfo`): a menu opened from the keyboard
/// puts the focus on its first item, one opened by a pointer does not; a
/// double click differs from a click.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, JsObject)]
#[non_exhaustive]
pub struct PressInfo {
    /// What made it: `pointer`, `touch` or `keyboard`.
    pub source: PressSource,
    /// Consecutive clicks at the same place: 1 for a click, 2 for a double
    /// click; 0 when no pointer made it (`source` is `keyboard`), as NSH's
    /// `PressEvent`.
    pub click_count: u32,
}

impl PressInfo {
    /// The info of a press with `clicks` consecutive clicks (0: no
    /// pointer made it), on this device.
    pub fn new(clicks: u32) -> Self {
        let source = if clicks == 0 {
            PressSource::Keyboard
        } else if pointer() {
            PressSource::Pointer
        } else {
            PressSource::Touch
        };
        Self {
            source,
            click_count: clicks,
        }
    }

    /// Whether no pointer made the press (the keyboard, an assistive
    /// technology).
    pub fn from_keyboard(&self) -> bool {
        self.source == PressSource::Keyboard
    }
}

/// What a control tells the app besides its own events: how each press
/// was made, and the keyboard focus coming and going.
#[derive(Clone, Default)]
pub(crate) struct Reports {
    /// Hears how each press was made (`onPressInfo`).
    pub(crate) on_press_info: Option<Rc<dyn Fn(PressInfo)>>,
    /// Hears the keyboard focus coming (`true`) and going (`onFocus`,
    /// `onBlur`).
    pub(crate) on_focus_change: Option<Rc<dyn Fn(bool)>>,
}

impl Reports {
    /// Reports to `on_press_info` and `on_focus_change`.
    pub(crate) fn new(
        on_press_info: impl Fn(PressInfo) + 'static,
        on_focus_change: impl Fn(bool) + 'static,
    ) -> Self {
        Self {
            on_press_info: Some(Rc::new(on_press_info)),
            on_focus_change: Some(Rc::new(on_focus_change)),
        }
    }

    /// Hears them on `control`'s root: each press with how it was made,
    /// after the control's own press handling and never while `idle` (a
    /// disabled root takes no presses anyway), and the keyboard focus
    /// coming onto it and leaving it, as a view's `on_focus` and `on_blur`.
    ///
    /// `nsh/base`'s components report a press without its data and no
    /// focus, so this listens on the root itself, through the listener
    /// hook NSH's own component listeners (`on_mouse_enter`, ..) are made
    /// of.
    pub(crate) fn listen<B: ComponentBuilder>(
        self,
        control: B,
        idle: impl Fn() -> bool + 'static,
    ) -> B {
        let control = match self.on_press_info {
            Some(report) => control.__listen(
                EventKind::Press,
                Listener::from(move |payload: &EventPayload| {
                    if idle() {
                        return;
                    }
                    let clicks = match payload {
                        EventPayload::Press(press) => press.clicks,
                        _ => 0,
                    };
                    report(PressInfo::new(clicks));
                }),
            ),
            None => control,
        };
        match self.on_focus_change {
            Some(report) => {
                let blur = report.clone();
                control
                    .__listen(
                        EventKind::Focus,
                        Listener::from(move |_: &EventPayload| report(true)),
                    )
                    .__listen(
                        EventKind::Blur,
                        Listener::from(move |_: &EventPayload| blur(false)),
                    )
            }
            None => control,
        }
    }
}
