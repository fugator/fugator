//! What happens to a key of the window, as a `Keyboard` of the program hears it (DEVICE-28 to DEVICE-31), and how the desk
//! calls it.

use fugator::keys::Stroke;
use winit::event::KeyEvent;
use winit::keyboard::{Key, ModifiersState, NamedKey, PhysicalKey};

/// What happens to this key while these others are held.
pub fn stroke(event: &KeyEvent, modifiers: ModifiersState) -> Stroke {
    let place = place(event.physical_key);
    if !event.state.is_pressed() {
        return Stroke::Up { place };
    }
    Stroke::Down {
        place,
        name: name(&event.logical_key),
        text: typed(event.text.as_deref().unwrap_or_default(), modifiers),
        is_again: event.repeat,
    }
}

/// Which key of the keyboard it is.
fn place(key: PhysicalKey) -> String {
    match key {
        PhysicalKey::Code(code) => format!("{code:?}"),
        PhysicalKey::Unidentified(code) => format!("{code:?}"),
    }
}

/// The name of a key as the W3C has it (`KeyboardEvent.key`): what it types, or what stands on it.
pub fn name(key: &Key) -> String {
    match key {
        Key::Character(typed) => typed.to_string(),
        // winit calls these otherwise than the W3C: the key with the sign of the system, and the long one.
        Key::Named(NamedKey::Super) => "Meta".to_string(),
        Key::Named(NamedKey::Space) => " ".to_string(),
        Key::Named(named) => format!("{named:?}"),
        Key::Dead(_) => "Dead".to_string(),
        Key::Unidentified(_) => "Unidentified".to_string(),
    }
}

/// The word of a key in a `(key …)` of the desk, without its colon: its name in small letters, and `space` for the space
/// bar (CUE-41, CUE-42); none where the system gives it none.
pub fn word(key: &Key) -> Option<String> {
    match key {
        Key::Unidentified(_) => None,
        Key::Named(NamedKey::Space) => Some("space".to_string()),
        key => Some(name(key).to_lowercase()),
    }
}

/// What is typed: no sign that only steers, such as that of Enter, and nothing where the key gives a command.
pub fn typed(text: &str, modifiers: ModifiersState) -> String {
    // Control and Alt together are the AltGr of Windows, with which one types.
    let is_control = modifiers.control_key() && !modifiers.alt_key();
    match is_control || modifiers.super_key() {
        true => String::new(),
        false => text.chars().filter(|c| !c.is_control()).collect(),
    }
}
