# engine/media

The part of the engine that reads the pictures, films and sounds of a program that plays, and that plays its
sound (`87-files`). It is the only one that depends on the crates image, moxcms, rust_h264, symphonia and cpal
([ADR-0160](../../docs/decisions/ADR-0160.md)), and a workspace of its own with its own `Cargo.lock`, so the
engine in the folder above builds and runs without a crate from outside.

What a program computes, the engine alone says. It asks this part for what stands in a file and gives it the
voices of each tick (`fugator::media`, `fugator::medium::Inside`), and nothing here changes a value, but which
picture of a film stands until the next one is unpacked (FILE-06).

```
Cargo.toml          the five crates; no other one without a decision (ADR-0059 sentence 2)
src/lib.rs          Files: what the engine is given, and what is done where a crate breaks off
src/main.rs         the command fugator-media
src/still.rs        a picture out of a file, upright (FILE-39)
src/colours.rs      its colours as light with the primaries of sRGB (FILE-38), also those of a film
src/pictures.rs     an Image, and Images with the neighbours of the picture that stands (FILE-37)
src/film.rs         a Video: threads that unpack ahead of the program, also backwards
src/plan.rs         which picture of a film stands when
src/container.rs    what MP4 and MOV say of what stands in them
src/h264.rs         the pictures of H.264
src/hap.rs          the pictures of HAP, HAP Alpha, HAP Q and HAP Q Alpha
src/sound.rs        a Sound, and the sound of a film: samples in blocks, a little ahead of what is heard
src/resample.rs     samples between the samples of a file
src/mixer.rs        voices as samples for a device
src/speaker.rs      the outputs for sound of this computer
tests/media/        what it reads, as the engine asks for it; tests/files/ holds small files, and says how
                    they were made
../deny.toml        the licences a crate may carry (ADR-0083)
```

## The command

`fugator-media` is `fugator` with pictures, films and sound (`../README.md`, "The command"): `run`, `play` and
`mcp` with the same arguments and answers of the same form. Only `play` opens files and outputs. In this folder

```
cargo run --release --locked -- play ../show.fuga --size 1280x720
```

builds and starts it. On Linux that needs the library ALSA of the system (`libasound2-dev` on Debian and Ubuntu).
It computes on the CPU; no program has the GPU and this part together yet.

## What it reads

| Source | Read | Not read |
| --- | --- | --- |
| `Image`, `Images` | PNG, JPEG and WebP | everything else, such as HEIC of a telephone, TIFF, GIF |
| `Video` | MP4 and MOV with H.264 (4:2:0 and 4:2:2, 8 and 10 bits), MOV with HAP, HAP Alpha, HAP Q or HAP Q Alpha | HEVC, AV1, ProRes, DNxHD, HAP R, H.264 in 4:4:4 or with HDR (PQ, HLG), fragmented files, films put together from several parts by their list of edits |
| `Sound`, and beside a film | WAV, FLAC, MP3, Ogg with Vorbis, AAC in MP4, M4A and ADTS; one or two channels | Opus, AC-3, ALAC, more than two channels |

What is not read counts as a file that no one can read, and `play` says why. A film whose sound is not read is
shown without it, and `play` says so. Where a picture in the middle of a film or a stretch of a sound is broken,
the one before it stands or it is silent there, and `play` says that once.

- **Colours.** An ICC profile in a picture counts; without one its numbers are sRGB. Other notes on the colours,
  such as `gAMA` or `cICP` in a PNG, are not read. A colour beyond sRGB goes to its edge, as a `Color` from a file
  lies between 0 and 1.
- **Colours of a film.** H.264 says itself which primaries and which matrix it has; where it does not, films from
  720 rows on count as BT.709 and smaller ones as BT.601. The numbers of a film in BT.709 or BT.601 get the curve
  of sRGB, as programs that play films show them. HAP has numbers of sRGB, and its opacity is not multiplied in.
- **Shape.** Texels count as square, whatever a film says of their shape, and one with interlaced rows shows both
  together.
- **How long.** A film begins at the time 0 of its list of edits and lasts as long as its pictures; its sound ends
  with them. One whose pictures last differently long, as those of telephones do, says a rate of 240 in a second.
  An MP3 without a note on its length is counted through once.
- **Again.** When the file of a film is replaced, the new one goes on where the old one stands. A folder of
  pictures that changes keeps the pictures that are the same.
- **At the next start.** Of a picture, a film or a sound no copy is kept, as it is of a `File`: one that cannot be
  read when the program begins is not there. FILE-47 does not say clearly whether it means these too.

An `Image` keeps its file and what it is on up to four rasters. Of a folder the pictures stay that the program shows
and those beside them; half a second after no one reads them any more they go. For a film 3 to 12 pictures are ready
ahead of each place at which the program shows it, up to 256 MB of them, and go when no one has read it for a second;
pictures that come too late are left out. A sound keeps up to 12 MB of its samples, about half a minute.

`:preload :on-cue` is taken like `:on-use`: no rule says yet which cue needs a file (FILE-40).

## What it plays

- A voice goes on by itself at the pace of the device (FILE-08, FILE-11). A tick says when it begins, stops or goes
  elsewhere, and how loud it is. Where the clock of the device and that of the computer part, all voices go up to a
  thousandth faster or slower, too little to hear, so that sound and picture stay together.
- All sound comes a fixed short time after its tick: what the device takes at once, 512 samples if it can, and
  12 milliseconds more, and what the device itself needs. A tick that comes later still finds the voice where it
  should be; one that begins then begins later, up to 40 milliseconds, and does not lack its first stroke.
- A voice fades in and out over 5 milliseconds, which is less than a block of 256 samples (FILE-09, FILE-12,
  DEVICE-64). At the very begin of a sound nothing fades in.
- A device that has the rate of the file gets its samples as they are. Otherwise a sine of up to 15 000 Hz stays
  within a thousandth of itself, and what the device cannot play is left out.
- An `AudioOut` opens the device with the name behind `:device`, or the one of the system. Where it cannot have the
  `:rate`, it plays at its own. The program hears of a device that is not there or goes as of every other one
  (DEVICE-52), and it is tried again every second.
- What an island in the clock of samples gives to an `AudioOut`, no one plays yet: only voices of `audio`.

## What is checked

`tests/files/README.md` says what the small files of the tests hold: pictures and tones that are known, so the
tests compare numbers. The mixer is tested at a device that is only computed, with ticks that come late or not at
all and with a clock that runs faster or slower. Beyond that, films, pictures and sounds in all these formats were
compared with what FFmpeg 6.1 gives: H.264 differs by at most 1 of 255 before the light is computed, HAP by at most
3, a sound by less than a hundred-thousandth, and a WAV or FLAC not at all. No test here hears a real device.

```
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --release --locked
cargo deny --locked check licenses
```
