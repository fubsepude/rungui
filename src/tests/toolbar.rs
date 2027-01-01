//! Toolbar tests against the mock backend.

use crate::backend::mock::{self, widget};
use crate::*;
use std::cell::Cell;
use std::rc::Rc;

fn init() {
    let _ = App::new("test");
}

#[test]
fn items_are_not_laid_out_by_the_core() {
    init();
    let win = Window::new("w");
    win.set_size(400, 200);
    let root = VBox::new(win);
    win.show();
    let bar = ToolBar::new(root);
    let play = ToolButton::new(bar, "Play");
    let monitor = ToolCheck::new(bar, "Monitor");
    let status = Label::new(root, "Ready");
    mock::pump();
    assert_eq!(widget(bar.id()).unwrap().kind, Some(Kind::ToolBar));
    assert_eq!(widget(play.id()).unwrap().parent, Some(bar.id()));
    assert_eq!(widget(monitor.id()).unwrap().kind, Some(Kind::ToolCheck));
    assert_eq!(widget(play.id()).unwrap().bounds_pushes, 0);
    assert_eq!(widget(monitor.id()).unwrap().bounds_pushes, 0);
    assert!(widget(bar.id()).unwrap().bounds_pushes > 0);
    assert!(widget(status.id()).unwrap().bounds_pushes > 0);
}

#[test]
fn toolbar_items_can_only_go_in_a_toolbar() {
    init();
    let win = Window::new("w");
    let root = VBox::new(win);
    let bad = ToolButton::new(root, "Nope");
    assert_eq!(bad.id(), WidgetId::DEAD);
    let bar = ToolBar::new(root);
    assert_ne!(bar.id(), WidgetId::DEAD);
}

#[test]
fn clicks_and_toggles_reach_the_handlers() {
    init();
    let win = Window::new("w");
    let bar = ToolBar::new(win);
    let play = ToolButton::new(bar, "Play");
    let repeat = ToolCheck::new(bar, "Repeat");
    let clicks = Rc::new(Cell::new(0));
    let c = Rc::clone(&clicks);
    play.on_click(move || c.set(c.get() + 1));
    let seen = Rc::new(Cell::new(None));
    let s = Rc::clone(&seen);
    repeat.on_toggle(move |v| s.set(Some(v)));
    mock::user_click(play.id());
    mock::user(repeat.id(), Event::Toggled(true));
    assert_eq!(clicks.get(), 1);
    assert_eq!(seen.get(), Some(true));
    assert!(repeat.checked());
    repeat.set_checked(false);
    assert!(!repeat.checked());
    assert_eq!(seen.get(), Some(true), "set_checked does not fire");
}

#[test]
fn presses_and_releases_reach_the_press_handler() {
    init();
    let win = Window::new("w");
    let bar = ToolBar::new(win);
    let rewind = ToolButton::new(bar, "Rewind");
    let seen = Rc::new(std::cell::RefCell::new(Vec::new()));
    let s = Rc::clone(&seen);
    rewind.on_press(move |down| s.borrow_mut().push(down));
    mock::user(rewind.id(), Event::Pressed(true));
    mock::user(rewind.id(), Event::Pressed(false));
    assert_eq!(*seen.borrow(), vec![true, false]);
}

#[test]
fn text_and_enabled_reach_the_backend_and_the_bar_has_width() {
    init();
    let win = Window::new("w");
    win.set_size(400, 200);
    win.show();
    let bar = ToolBar::new(win);
    let play = ToolButton::new(bar, "Play");
    play.set_text("Playback");
    assert_eq!(play.text(), "Playback");
    assert_eq!(widget(play.id()).unwrap().text, "Playback");
    play.set_enabled(false);
    assert!(!widget(play.id()).unwrap().enabled);
    mock::pump();
    assert!(widget(bar.id()).unwrap().bounds.w > 0);
}
