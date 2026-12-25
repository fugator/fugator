//! The command `fugator-media`, as a whole.

use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use super::Folder;

/// Shows a film and plays its sound and another one.
const PROGRAM: &str = r#"(Video film :file "steady.mp4" :loop true)
(Sound ton :file "tone.ogg")
(AudioOut boxen)
(let [t (+ (prev t (seconds 0.0)) tick-dt)
      bild (texture film t)]
  (do
    (output boxen (+ (audio film t) (* 0.5 (audio ton t))))
    (generate (rel 1.0) (fn [p] (let [c (sample bild p.uv)] c.r)))))
"#;

fn fugator(folder: &Path, args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_fugator-media"));
    command.args(args).current_dir(folder).stdin(Stdio::null());
    command.output().unwrap()
}

/// What each tick gives to the output for sound.
fn sounds(of: &Output) -> Vec<String> {
    let text = String::from_utf8_lossy(&of.stdout);
    let ticks = text.lines().filter(|line| line.starts_with("tick"));
    let sounds = ticks.filter_map(|line| Some(line[line.find("Ton[")?..].to_string()));
    sounds.collect()
}

#[test]
fn a_film_and_a_sound_play_and_the_recording_gives_the_same_sound_without_the_files() {
    let folder = Folder::new();
    let files = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/files");
    for file in ["steady.mp4", "tone.ogg"] {
        fs::copy(files.join(file), folder.0.join(file)).unwrap();
    }
    fs::write(folder.0.join("show.fuga"), PROGRAM).unwrap();
    let size = ["--size", "64x48", "--ticks", "40"];
    let mut args = vec!["play", "show.fuga", "--pictures", "out"];
    args.extend(["--record", "evening.fuga"]);
    args.extend(size);
    let played = fugator(&folder.0, &args);
    let said = String::from_utf8_lossy(&played.stderr).into_owned();
    assert!(played.status.success(), "{said}");
    assert!(said.contains("film: steady.mp4, 64 x 48"), "{said}");
    assert!(said.contains("ton: tone.ogg, 0.50 s"), "{said}");
    // Whether this computer has an output for sound, the program does not notice.
    assert!(said.contains(" boxen: "), "{said}");
    let picture = |k: u32| fs::read(folder.0.join(format!("out/{k:06}.png"))).unwrap();
    assert!(picture(1) != picture(40));
    let heard = sounds(&played);
    assert_eq!(heard.len(), 40);
    // The recording holds how long both are, and for the film its size, but not the texels.
    for file in ["steady.mp4", "tone.ogg"] {
        fs::remove_file(folder.0.join(file)).unwrap();
    }
    let mut args = vec!["run", "evening.fuga"];
    args.extend(size);
    let again = fugator(&folder.0, &args);
    assert!(again.status.success());
    assert!(sounds(&again) == heard);
}
