// Copyright 2023 System76 <info@system76.com>
// SPDX-License-Identifier: MPL-2.0

//! Subscribe to common application keyboard shortcuts.

use iced::{Event, Rectangle, Subscription, Vector, event, keyboard, window};
use iced_core::keyboard::key::Named;
use iced_core::widget::Id;
use iced_core::widget::operation::{Focusable, Operation, Outcome, Scrollable, TextInput};
use iced_futures::event::listen_raw;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    Escape,
    FocusNext,
    FocusPrevious,
    Fullscreen,
    Search,
}

#[cold]
pub fn subscription() -> Subscription<Action> {
    subscription_with_window().map(|(_, action)| action)
}

/// Like [`subscription`], with the window that has the keyboard.
#[cold]
pub fn subscription_with_window() -> Subscription<(window::Id, Action)> {
    listen_raw(|event, status, window| action(event, status).map(|action| (window, action)))
}

/// Limits `operation`, which otherwise runs on all of an application's windows,
/// to one of them: Tab shouldn't move the focus to another window.
pub fn in_window<T: 'static>(
    window: window::Id,
    operation: impl Operation<T> + 'static,
) -> impl Operation<T> {
    InWindow {
        window,
        current: None,
        operation: Box::new(operation),
    }
}

struct InWindow<T> {
    window: window::Id,
    /// The window the operation is running on.
    current: Option<window::Id>,
    operation: Box<dyn Operation<T>>,
}

impl<T> InWindow<T> {
    fn applies(&self) -> bool {
        self.current == Some(self.window)
    }
}

impl<T: 'static> Operation<T> for InWindow<T> {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<T>)) {
        if self.applies() {
            // Only where the operation itself goes further.
            let mut goes_further = false;
            self.operation.traverse(&mut |_| goes_further = true);
            if goes_further {
                operate(self);
            }
        }
    }

    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        if self.applies() {
            self.operation.container(id, bounds);
        }
    }

    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        content_bounds: Rectangle,
        translation: Vector,
        state: &mut dyn Scrollable,
    ) {
        if self.applies() {
            self.operation
                .scrollable(id, bounds, content_bounds, translation, state);
        }
    }

    fn focusable(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        if self.applies() {
            self.operation.focusable(id, bounds, state);
        }
    }

    fn text_input(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn TextInput) {
        if self.applies() {
            self.operation.text_input(id, bounds, state);
        }
    }

    fn text(&mut self, id: Option<&Id>, bounds: Rectangle, text: &str) {
        if self.applies() {
            self.operation.text(id, bounds, text);
        }
    }

    fn custom(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn std::any::Any) {
        if self.applies() {
            self.operation.custom(id, bounds, state);
        }
    }

    fn finish(&self) -> Outcome<T> {
        match self.operation.finish() {
            Outcome::Chain(next) => Outcome::Chain(Box::new(Self {
                window: self.window,
                current: None,
                operation: next,
            })),
            outcome => outcome,
        }
    }

    fn set_window_id(&mut self, id: window::Id) {
        self.current = Some(id);
        self.operation.set_window_id(id);
    }

    fn pre_operation(&mut self, id: Option<&Id>) {
        if self.applies() {
            self.operation.pre_operation(id);
        }
    }
}

fn action(event: Event, status: event::Status) -> Option<Action> {
    if event::Status::Ignored != status {
        return None;
    }

    match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(key),
            modifiers,
            ..
        }) => match key {
            Named::Tab if !modifiers.control() => {
                return Some(if modifiers.shift() {
                    Action::FocusPrevious
                } else {
                    Action::FocusNext
                });
            }

            Named::Escape => {
                return Some(Action::Escape);
            }

            Named::F11 => {
                return Some(Action::Fullscreen);
            }

            _ => (),
        },
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Character(c),
            modifiers,
            ..
        }) if c == "f" && modifiers.control() => {
            return Some(Action::Search);
        }

        _ => (),
    }

    None
}
