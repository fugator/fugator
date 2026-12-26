//! The names of the keys, as the W3C has them (DEVICE-29), and what is typed with them.

use fugator_window::keys::{name, typed};
use winit::keyboard::{Key, ModifiersState, NamedKey, NativeKey};

#[test]
fn a_key_is_called_as_the_w3c_calls_it() {
    let named = [
        (NamedKey::Shift, "Shift"),
        (NamedKey::Enter, "Enter"),
        (NamedKey::ArrowLeft, "ArrowLeft"),
        (NamedKey::Backspace, "Backspace"),
        (NamedKey::AltGraph, "AltGraph"),
        (NamedKey::F1, "F1"),
        (NamedKey::MediaPlayPause, "MediaPlayPause"),
        // Here winit has names of its own.
        (NamedKey::Space, " "),
        (NamedKey::Super, "Meta"),
    ];
    for (key, called) in named {
        assert_eq!(name(&Key::Named(key)), called);
    }
    for typed in ["a", "A", "\u{e4}", "1"] {
        assert_eq!(name(&Key::Character(typed.into())), typed);
    }
    assert_eq!(name(&Key::Dead(Some('^'))), "Dead");
    let unknown = Key::Unidentified(NativeKey::Unidentified);
    assert_eq!(name(&unknown), "Unidentified");
}

#[test]
fn only_what_one_sees_is_typed() {
    let nothing = ModifiersState::empty();
    let (control, alt) = (ModifiersState::CONTROL, ModifiersState::ALT);
    assert_eq!(typed("a", nothing), "a");
    assert_eq!(typed(" ", nothing), " ");
    for only_steers in ["", "\r", "\t", "\u{8}", "\u{1b}", "\u{7f}"] {
        assert_eq!(typed(only_steers, nothing), "");
    }
    assert_eq!(typed("a", control), "");
    assert_eq!(typed("a", ModifiersState::SUPER), "");
    // AltGr with Windows.
    assert_eq!(typed("@", control | alt), "@");
}
