//! How a key is called, held against how the standard for browsers calls it (CUE-41, CUE-42).

use fugator_window::keys::named;
use winit::keyboard::{Key, NamedKey, NativeKey};

#[test]
fn a_key_is_called_as_in_a_browser() {
    let named = |key: Key| named(&key);
    for (key, name) in [
        (NamedKey::Space, "space"),
        (NamedKey::Escape, "escape"),
        (NamedKey::ArrowRight, "arrowright"),
        (NamedKey::PageDown, "pagedown"),
        (NamedKey::F5, "f5"),
        (NamedKey::Shift, "shift"),
        (NamedKey::Super, "meta"),
    ] {
        assert_eq!(named(Key::Named(key)).as_deref(), Some(name));
    }
    // With and without Shift it is the same key.
    for (written, name) in [("T", "t"), ("t", "t"), ("Ä", "ä"), ("1", "1")] {
        let key = Key::Character(written.into());
        assert_eq!(named(key).as_deref(), Some(name));
    }
    assert_eq!(named(Key::Dead(Some('^'))).as_deref(), Some("dead"));
    assert_eq!(named(Key::Unidentified(NativeKey::Unidentified)), None);
}
