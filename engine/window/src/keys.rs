//! How a key is called: as `KeyboardEvent.key` of the standard for browsers has it, in lower case, and `space` for the
//! space bar (CUE-41, CUE-42).

use winit::keyboard::{Key, NamedKey};

/// The name of this key; none where the system gives it none.
pub fn named(key: &Key) -> Option<String> {
    match key {
        Key::Character(text) => Some(text.to_lowercase()),
        // winit calls each other one as the standard does, but for the key with the sign of the system.
        Key::Named(NamedKey::Super) => Some("meta".to_string()),
        Key::Named(name) => Some(format!("{name:?}").to_lowercase()),
        Key::Dead(_) => Some("dead".to_string()),
        Key::Unidentified(_) => None,
    }
}
