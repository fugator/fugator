//! `fugator-media`: the engine with the commands of `fugator`, which reads pictures, films and sounds and plays sound.

use std::process::ExitCode;
use std::sync::Arc;

use fugator::line::Engine;
use fugator::media::Media;
use fugator_media::Files;

fn main() -> ExitCode {
    let engine = Engine {
        name: "fugator-media",
        device: None,
        media: Some(|| Arc::new(Files::default()) as Arc<dyn Media>),
    };
    engine.called()
}
