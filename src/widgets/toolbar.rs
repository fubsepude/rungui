//! Toolbars: a row of push and toggle items, usually at the top of a window.

use super::*;

impl ToolBar {
    /// A toolbar inside `parent` (a window, box or group). Add its items with [`ToolButton::new`]
    /// and [`ToolCheck::new`]. The items are laid out by the toolbar, not by the parent.
    pub fn new(parent: impl Into<WidgetId>) -> ToolBar {
        make(ToolBar::from_id, Kind::ToolBar, parent, |_| {})
    }
}

impl ToolButton {
    /// A push item of `toolbar` with this caption (`&` is not a mnemonic here).
    pub fn new(toolbar: impl Into<WidgetId>, text: &str) -> ToolButton {
        make(ToolButton::from_id, Kind::ToolButton, toolbar, |n| {
            n.text = text.to_string()
        })
    }
    /// Change the caption.
    pub fn set_text(&self, t: &str) {
        set_text(self.id(), t, true)
    }
    /// The caption.
    pub fn text(&self) -> String {
        text_of(self.id())
    }
    /// Run `f` when the item is clicked.
    pub fn on_click(&self, mut f: impl FnMut() + 'static) {
        on(self.id(), Ev::Click, move |_| f())
    }
    /// Run `f` with `true` when the mouse presses the item and `false` when it lets go, so a
    /// hold can repeat an action. Keyboard activation only fires [`ToolButton::on_click`].
    pub fn on_press(&self, mut f: impl FnMut(bool) + 'static) {
        on(self.id(), Ev::Pressed, move |e| {
            if let Event::Pressed(down) = e {
                f(*down)
            }
        })
    }
}

impl ToolCheck {
    /// A toggle item of `toolbar` with this caption.
    pub fn new(toolbar: impl Into<WidgetId>, text: &str) -> ToolCheck {
        make(ToolCheck::from_id, Kind::ToolCheck, toolbar, |n| {
            n.text = text.to_string()
        })
    }
    /// Change the caption.
    pub fn set_text(&self, t: &str) {
        set_text(self.id(), t, true)
    }
    /// The caption.
    pub fn text(&self) -> String {
        text_of(self.id())
    }
    /// Set the pressed state (no callback fires).
    pub fn set_checked(&self, v: bool) {
        set_checked(self.id(), v)
    }
    /// Whether the item is pressed.
    pub fn checked(&self) -> bool {
        checked(self.id())
    }
    /// Run `f` with the new state when the user toggles the item.
    pub fn on_toggle(&self, f: impl FnMut(bool) + 'static) {
        on_toggle(self.id(), f)
    }
}
