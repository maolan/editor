use std::time::Duration;

use maolan_widgets::iced::{Subscription, keyboard, time, window};

use crate::message::Message;
use crate::state::EditApp;

pub fn subscription(app: &EditApp) -> Subscription<Message> {
    let mut subscriptions = Vec::new();
    if app.standalone_ready {
        subscriptions.push(keyboard::listen().map(keyboard_message));
    }
    subscriptions.push(window::close_requests().map(Message::WindowCloseRequested));
    if app.playing {
        subscriptions.push(time::every(Duration::from_millis(40)).map(|_| Message::PlaybackTick));
    }
    Subscription::batch(subscriptions)
}

fn keyboard_message(event: keyboard::Event) -> Message {
    match event {
        keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(keyboard::key::Named::Space),
            modifiers,
            repeat: false,
            ..
        } if modifiers.is_empty() => Message::TogglePlayback,
        keyboard::Event::KeyPressed {
            key: keyboard::Key::Character(c),
            modifiers,
            repeat: false,
            ..
        } if modifiers.is_empty() && c.as_str() == "z" => Message::JumpToNextZeroCrossing,
        keyboard::Event::KeyPressed {
            key: keyboard::Key::Character(c),
            modifiers,
            repeat: false,
            ..
        } if modifiers.is_empty() && c.as_str() == "s" => Message::ToggleSnapToZeroCrossing,
        keyboard::Event::KeyPressed {
            key: keyboard::Key::Character(c),
            modifiers,
            repeat: false,
            ..
        } if modifiers.command() => match c.as_str() {
            "a" | "A" => Message::SelectAll,
            "c" | "C" => Message::CopySelection,
            "x" | "X" => Message::CutSelection,
            "v" | "V" => Message::PasteSelection,
            "t" | "T" => Message::TrimSelection,
            "n" | "N" => Message::NormalizeSelection,
            "z" | "Z" if modifiers.shift() => Message::Redo,
            "z" | "Z" => Message::Undo,
            "y" | "Y" => Message::Redo,
            _ => Message::None,
        },
        keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(keyboard::key::Named::Delete),
            repeat: false,
            ..
        } => Message::DeleteSelection,
        keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(keyboard::key::Named::Escape),
            repeat: false,
            ..
        } => Message::MarkerNameCancel,
        _ => Message::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use maolan_widgets::iced::keyboard::{Location, Modifiers, key};

    fn character_key_press(character: &str, modifiers: Modifiers, repeat: bool) -> keyboard::Event {
        let key = keyboard::Key::Character(character.into());
        keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
            location: Location::Standard,
            modifiers,
            text: Some(character.into()),
            repeat,
        }
    }

    #[test]
    fn command_a_selects_all_for_both_cases() {
        for character in ["a", "A"] {
            assert!(matches!(
                keyboard_message(character_key_press(character, Modifiers::COMMAND, false)),
                Message::SelectAll
            ));
        }
    }

    #[test]
    fn plain_a_does_not_select_all() {
        assert!(matches!(
            keyboard_message(character_key_press("a", Modifiers::empty(), false)),
            Message::None
        ));
    }

    #[test]
    fn repeated_command_a_is_ignored() {
        assert!(matches!(
            keyboard_message(character_key_press("a", Modifiers::COMMAND, true)),
            Message::None
        ));
    }
}
