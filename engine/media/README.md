# engine/media

The part of the engine that reads the pictures, films, sounds, fonts and models of a program that plays, that plays its sound
(`87-files`), that opens its microphones, instruments for MIDI and cameras (`86-devices`), and that exchanges pictures
with other programs over NDI (`99-ndi`). It is the only one that
depends on the crates image, moxcms, rust_h264, symphonia and cpal ([ADR-0160](../../docs/decisions/ADR-0160.md)), on
midir and nokhwa ([ADR-0173](../../docs/decisions/ADR-0173.md)), on harfrust and skrifa
([ADR-0179](../../docs/decisions/ADR-0179.md)), on ufbx ([ADR-0201](../../docs/decisions/ADR-0201.md)), and on grafton-ndi ([ADR-0203](../../docs/decisions/ADR-0203.md)), and a workspace of its own with its own `Cargo.lock`, so the engine in the
folder above builds and runs without a crate from outside.

What a program computes, the engine alone says. It asks this part for what stands in a file or comes from a device and
gives it the voices and messages of each tick (`fugator::media`, `fugator::medium::Inside`), and nothing here changes a
value, but which picture of a film stands until the next one is unpacked (FILE-06).

```
Cargo.toml          the ten crates; no other one without a decision (ADR-0059 sentence 2)
src/lib.rs          Files: what the engine and the window are given, and what is done where a crate breaks off
src/main.rs         the command fugator-media
src/still.rs        a picture out of a file, upright (FILE-39)
src/colours.rs      its colours as light with the primaries of sRGB (FILE-38), also those of a film
src/pictures.rs     an Image, and Images with the neighbours of the picture that stands (FILE-37)
src/font.rs         a Font, and Inter: which pictures stand for a text, and what they look like
src/figure/         a Model: mod.rs makes the figure, the same for both formats; gltf.rs with json.rs reads glTF, fbx.rs
                    FBX; solid.rs computes how things stand in space
src/film.rs         a Video: threads that unpack ahead of the program, also backwards
src/plan.rs         which picture of a film stands when
src/container.rs    what MP4 and MOV say of what stands in them
src/h264.rs         the pictures of H.264
src/hap.rs          the pictures of HAP, HAP Alpha, HAP Q and HAP Q Alpha
src/sound.rs        a Sound, and the sound of a film: samples in blocks, a little ahead of what is heard
src/places.rs       the sample at any place of a sound, for the islands that compute with it
src/resample.rs     samples between the samples of a file
src/mixer.rs        voices as samples for a device
src/stream.rs       samples that an island computes, for the same device
src/device.rs       the devices for sound of this computer
src/speaker.rs      its outputs
src/microphone.rs   its microphones, and what else gives sound to it
src/later.rs        what a microphone hears, sample by sample for the islands that compute with it
src/line.rs         a channel of an input for sound with a timecode, and when each sample was heard
src/midi.rs         its instruments for MIDI, and what it plays on them
src/camera.rs       its cameras: which way each delivers, and its pictures on the raster of the program
src/ndi.rs          the sources of NDI in the network, and what an NdiOut sends there
src/held.rs         a device that stays on the thread that has opened it
font/               Inter, which the engine brings along, its licence, how the file was made, and what it looks like
tests/media/        what it reads, as the engine asks for it; tests/files/ holds small files, and says how
                    they were made
../deny.toml        the licences a crate may carry (ADR-0083)
```

## The command

`fugator-media` is `fugator` with pictures, films and sound (`../README.md`, "The command"): `run`, `play` and
`mcp` with the same arguments and answers of the same form; `--help` names the formats. `run` opens files only to
say which are missing or cannot be read, and only `play` shows and plays them. In this folder

```
cargo run --release --locked -- play ../show.fuga --size 1280x720
```

builds and starts it. On Linux that needs the library ALSA of the system and, for the cameras, libclang (`libasound2-dev`
and `libclang-dev` on Debian and Ubuntu).
It computes on the CPU, and it has no window: `--pictures` writes what the program shows, so far only rasters of
`Float`. [../window/](../window/README.md) has this part, too, and the GPU beside it.

## What it reads

| Source | Read | Not read |
| --- | --- | --- |
| `Image`, `Images` | PNG, JPEG and WebP | everything else, such as HEIC of a telephone, TIFF, GIF |
| `Video` | MP4 and MOV with H.264 (4:2:0 and 4:2:2, 8 and 10 bits), MOV with HAP, HAP Alpha, HAP Q or HAP Q Alpha | HEVC, AV1, ProRes, DNxHD, HAP R, H.264 in 4:4:4 or with HDR (PQ, HLG), fragmented files, films put together from several parts by their list of edits |
| `Sound`, and beside a film | WAV, FLAC, MP3, Ogg with Vorbis, AAC in MP4, M4A and ADTS; one or two channels | Opus, AC-3, ALAC, more than two channels |
| `Font` | TrueType and OpenType, one font in each file, with outlines as TrueType or PostScript have them | collections (`.ttc`), WOFF; pictures of points or with colours of their own, which count as none (LETTER-05) |
| `Model` | FBX (as binary and as text) and glTF 2.0 as `.glb` and `.gltf`, with pictures as PNG, JPEG and WebP in the file or beside it | USD, OBJ and others; glTF packed with Draco or meshopt |

What is not read counts as a file that no one can read, and `play` says why. A film whose sound is not read is
shown without it, and `play` says so. Where a picture in the middle of a film or a stretch of a sound is broken,
the one before it stands or it is silent there, and `play` says that once.

- **Colours.** An ICC profile in a picture counts; without one its numbers are sRGB. Other notes on the colours,
  such as `gAMA` or `cICP` in a PNG, are not read. A colour beyond sRGB goes to its edge, as a `Color` from a file
  lies between 0 and 1.
- **Colours of a film.** H.264 says itself which primaries and which matrix it has; where it does not, films from
  720 rows on count as BT.709 and smaller ones as BT.601. The numbers of a film in BT.709 or BT.601 get the curve
  of sRGB, as programs that play films show them (MEDIA-03). HAP has numbers of sRGB, and its opacity is not multiplied in.
- **Shape.** Texels count as square, whatever a film says of their shape, and one with interlaced rows shows both
  together.
- **How long.** A film begins at the time 0 of its list of edits and lasts as long as its pictures; its sound ends
  with them. One whose pictures last differently long, as those of telephones do, says a rate of 240 in a second,
  and each of its pictures stands from the nearest of these times on, up to 2.1 milliseconds before its own.
  An MP3 without a note on its length is counted through once.
- **Again.** When the file of a film is replaced, the new one goes on where the old one stands: with the clock of the
  show, or at the time that the program read last. A folder of pictures that changes keeps the pictures that are the same.
- **At the next start.** Of a picture, a film or a sound no copy is kept, as it is of a `File`: one that cannot be
  read when the program begins is not there (MEDIA-04).

## Text

A text without a `Font` stands in Inter 4.001 in its regular weight (LETTER-02), which has the letters of Latin, Greek and
Cyrillic, but none of Hebrew, Arabic, or of the scripts of India and East Asia, and no emoji. A sign that neither the font
of a text nor Inter has is an empty box (LETTER-04): Inter's own picture for that is a sheet full of small signs, and
`font/make.py` puts the box in its place. White space that neither has, such as U+2028, is as wide as a
space, and one sees nothing there. That a box stands there, no one says; `play` says it only of a font that cannot be read.

![A text in Inter, and one of `hud` in the corner](font/sample.png)

- What a font does with signs side by side holds, such as ligatures, kerning and the forms of Arabic letters, by its rules
  for the script; those for one language, and features that one has to ask for, do not. A font whose shapes can vary, as
  between thin and bold, stands in the one that it begins with.
- Signs from two fonts do not join, and neither do those of two scripts.
- Nothing is fitted to the texels (hinting): a small text looks as a large one that is far away.
- A recording holds only that a `Font` was there. `run` takes the one that stands in its file now, and Inter where none does.

## Models

A `Model` gives joints, motions, parts and pictures (`870-models`). What else stands in such a file does not arrive: lights,
cameras, how rough or shiny a material is, and shapes that melt into one another (morph targets, blend shapes), of which
the one of the file stands still.

- `play` says what does not arrive as it stands in the file: a picture that is missing or cannot be read, and a joint with
  another size along each axis on which something hangs (MODEL-19).
- glTF is read here, in Rust alone. FBX is read by ufbx, which is written in C, so the building needs a compiler for C.
- A picture that an FBX names lies where the file says, or beside it. One in another folder of the computer on which it was
  made is looked for by its name beside the model.
- A figure has at most 2.8 million triangles, and its motions together 4.2 million postures of a joint, such as 100 joints
  for 11 minutes. Parts times joints are at most 8.4 million, as each part has a `bind` for every joint. A file has at most
  2 GB. What has more is no figure (MODEL-04), and `play` says what there is too much of.
- Textures of an FBX that name the same file have one picture. Where an FBX itself holds different pictures under one such
  name, all of them show the first, as ufbx joins them.
- A recording holds the joints, motions, colours, `bind` and the sizes of the pictures of a figure, and not its triangles, as
  a program can do nothing with these but draw them. So `run` computes the same with it and shows no figure. The line of a long
  motion is long: one of 18 seconds with 69 joints takes some 10 MB.

## How long things stay

An `Image` keeps its file and what it is on up to four rasters. Of a folder the pictures stay that the program shows
and those beside them; half a second after no one reads them any more they go, but for those that the program read
last. Where each texel of a body asks for another picture of a folder, all of them count as read, also without a GPU
([../README.md](../README.md), "Pictures, films and sound"). For a film 3 to 12 pictures are ready ahead of each place at which the program shows it, beside the one that
stands there and the one before it: all these take up to 256 MB, or more where that is not enough for three ahead at
each place, such as 330 MB for four places in a film of 1920 x 1080 texels. What a picture in HAP takes in blocks counts,
too. They go when no one has read the film for a
second, but for the one that was shown last. All this stays for four ticks at least of the island that read it, as
these may be slow. A sound keeps up to 12 MB of its samples, about half a minute.

How long a jump in a film takes, during which the last picture stands (FILE-06), depends on how it is packed:

- In HAP each picture stands for itself, so a jump takes no longer than one picture.
- In H.264 all pictures from the last whole one on are unpacked first. Encoders often write one in 250: with 1920 x
  1080 texels a jump then takes some 3 seconds on four processors. Meanwhile the program goes on, and pictures that
  would come too late are left out. Backwards such a film mostly stands still, and where a program jumps in each tick
  no new picture comes until it rests. For both, write a film with a whole picture in every tenth, or as HAP.
- A picture in HAP is unpacked only as far as its blocks where a GPU shows it, which does the rest itself
  ([gpu/](../gpu/README.md), "What goes up and what comes back"). A film does not know who reads it. So it unpacks its
  pictures to their texels ahead of the program until four ticks have shown it, and from then on only where someone reads the
  texels on the CPU, up to 600 ticks after the last time. Whoever does so for the first time later than that waits in this
  tick until one picture is unpacked, or a few, as those that are ready then stand in blocks, too.
- So much time takes a picture of a film in HAP on four processors that other work shared, from the file to where a GPU
  takes it, and to its texels on the CPU, as each did before, in the mean of 30:

  | | 1920 x 1080 | 3840 x 2160 |
  | --- | --- | --- |
  | HAP, for a GPU | 2 ms | 6 ms |
  | HAP, on the CPU | 17 ms | 53 ms |
  | HAP Q, for a GPU | 3 ms | 12 ms |
  | HAP Q, on the CPU | 23 ms | 100 ms |

  What the shader takes on a card was not measured.
- At most four threads unpack one film, each at a place of its own. A program that shows it at more places at once
  sees the last pictures stand.

`:preload :on-cue` is taken like `:on-use`: no rule says yet which cue needs a file (FILE-40).

## What it plays

- A voice goes on by itself at the pace of the device (FILE-08, FILE-11). A tick says when it begins, stops or goes
  elsewhere, how loud it is and where it lies between the left and the right. Both change from tick to tick in a
  straight line, also where a `pan` comes or goes (FILE-23, STEREO-54, STEREO-62). Where the clock of the device and
  that of the computer part, all voices go up to a thousandth faster or slower, too little to hear, so that sound and
  picture stay together.
- All sound comes a fixed short time after its tick: what the device takes at once, 512 samples if it can, and
  12 milliseconds more, and what the device itself needs. A tick that comes later still finds the voice where it
  should be (FILE-11). Where a voice really is, is compared with the time that the program names, and beyond 40
  milliseconds it goes there (FILE-08, FILE-09); so far, one that begins late lacks nothing of its first stroke.
- Ticks that come late and catch up again are not heard, if they do so within some four seconds or regain 40
  milliseconds in each quarter of a second. Where they stay behind or are slower than that, as in a program that is
  too slow, all sound goes back to where the program is, with a fade, and so again each time.
- A voice fades in and out over 5 milliseconds, which is less than a block of 256 samples (FILE-09, FILE-12,
  DEVICE-64). At the very begin of a sound nothing fades in.
- A device that has the rate of the file gets its samples as they are. Otherwise a sine of up to 15 000 Hz stays
  within a thousandth of itself, and what the device cannot play is left out.
- An island in the clock of samples reads the samples of a file as they are if it has as many in a second, and otherwise
  what lies between them, computed as for a device (FILE-19). Half a second behind the place that it reads and a sixth
  of a second before it at the least are unpacked beside the ticks, less of a file with more samples in a second than
  48 000. Nothing waits for them: where a program goes to a place far away, it is silent there for some milliseconds, and
  also where it reads at more than some twenty places at once, and at some ten of a file with 192 000 samples a second.
- An `AudioOut` opens the device that is meant behind `:device` (see "Which device"), or the one of the system. Where it cannot have the
  `:rate`, it plays at its own. The program hears of a device that is not there or goes as of every other one
  (DEVICE-52), and it is tried again every second.
- The samples that an island computes for an `AudioOut` (DEVICE-76) come as they are, if the device has the rate of the
  island and its clock runs as that of the computer; otherwise what lies between them is computed as for a file. For an
  island with less than some 500 samples a second that is rough, as it takes sixteen of them ahead.
- They come tick by tick, for a hundredth of a second each time, and there are no more than that: where the next ones come
  later than the device waits for them, the last one fades out, and as soon as they are there, they go on where they
  stopped. So the sound waits longer from then on, up to 40 milliseconds: once that is as much as the ticks are late, no
  gap is heard any more. Beyond it the sound goes to where the program is, with a fade. A device that takes nothing for a
  second loses what came meanwhile.
- Where the island gives no sample, the last one fades out in 5 milliseconds, or in a block of the island if that is
  shorter (DEVICE-64), and what begins behind that lacks nothing of its first stroke. After a swap that gives the island
  another rate the new samples begin once those before are played.
- A sample beyond -1.0 or 1.0 is played as that (DEVICE-79), and one that is not finite is silence, with a fade before
  and behind it (DEVICE-98), on the left and on the right each for itself. With one channel that holds for the middle of
  both (DEVICE-78).

## What it hears

- An `AudioIn` opens the device that is meant behind `:device`, or the one of the system, in the same way. With
  `:channels 1` it hears the first channel of a device that has more, with `:channels 2` the first two (PLUG-14). One from which
  nothing has come for three seconds, not even silence, is gone, also where the system does not say so (PLUG-15).
- An island in the clock of samples gets each sample of the device once and in its order, as it is where the rate of the
  device is that of the island, and otherwise what lies between them, computed as for a file (DEVICE-20). What is no
  number is silence. For an island with fewer samples in a second what is too high for it is taken out, down to one in
  128 of the device; below that a little of it is left, as computing the rest would hold up the tick.
- They come later than they were heard: by a tick of `show`, a block of the island, what the device brings at once, 256
  samples if it can, and 4 milliseconds more. With a block of 256 samples that is some 25 milliseconds, and an
  `AudioOut` adds what it needs itself. That is enough for a hall or a filter, and too much for someone who hears their own
  voice through it. Islands with the same rate and the same block hear the same at the same time; one with a longer
  block hears it later, and makes the others no later.
- Where the device brings them later than ever before, or a tick is too early for them, the last ones are heard once
  more, with a fade of 5 milliseconds, and from then on all come that much later. Where the clock of the device and that
  of the computer part, they come up to a fifth of a percent faster or slower for some seconds now and then, too little
  to hear, and then as they are again.
- A tick that comes late finds what was heard meanwhile, of up to 10 seconds. Where the program stays behind by more than
  a tenth of a second for four seconds and does not catch up, it goes on with what is heard now.
- Where nothing comes for a twentieth of a second, the last sample fades out, and what comes then fades in; of what was
  heard before nothing comes again. An island whose block lasts longer than that notices only a longer pause, as what it
  hears is later, and goes over a shorter one without a fade.

## A timecode

- LTC comes on one channel of an input for sound, which is opened as for an `AudioIn`, beside it if both mean the same one.
  It goes at the rate that it has, as on macOS another one would hold for all that is open on it. If it has fewer channels
  than `:channel` says, `play` says so, and the next one that is meant is tried; but on Linux the input that the system
  takes, without a `:device`, may say yes to any number of channels and mix them itself. So a `:channel` needs a `:device`
  there. Whether a device can
  be open twice is up to the system: Windows and macOS allow it, on Linux PipeWire and PulseAudio do.
- The system hands samples on in blocks, now a little earlier and now a little later. Their number says when each was
  heard: as if all had come as fast as the fastest of the last one to two seconds. Where some were lost, that is noticed
  with the second block after them.
- MIDI timecode comes beside the notes of an instrument. Of the messages of the system only those that name a time are
  handed on: that for a quarter of a picture, and that for a whole time at once. On Linux an instrument is opened once
  more for that, as the crate gives nothing more of one that breaks off in a long message.
- None of this has been tried with a desk, a cable or an interface yet, only with sound and messages that the tests make.

## Which device

- A text behind `:device` means the devices that the system calls just so, and where there is none, those in whose name it
  stands (PLUG-01): `"Keystation"` is a `Keystation 49 MK3`. A number counts all devices of the kind, from 0, in the order
  in which the system names them (PLUG-04). A `MidiIn` stands for all that are meant, everything else for the first of
  them that can be opened, and it stays with that one as long as it is there (PLUG-02). Where there is none, `play` says
  which there are.
- Linux writes `K3:K3 MIDI 1 24:0` for an instrument: the name of the box, that of its port, and numbers that may be others
  when it is plugged in again. So no such name is just `K3`, and `"K3"` means a `K3 Mini` as well; `"K3:"` does not. The
  first instrument there, number 0, is most often `Midi Through`, on which nobody plays.

## Instruments and cameras

- **MIDI.** Without a `:device` a `MidiIn` hears every instrument but `Midi Through` and the `MidiOut` of the engine
  itself. Another program that gives notes counts as an instrument.
- A thread looks ten times a second what has come and gone, as one that comes back can look as if it had never been away.
  `play` says it again when a `MidiIn` stands for others than before, and of one that cannot be opened why. A `MidiIn`
  without a `:device` and a `Bindings` open one instrument after the other: one whose driver does not answer holds up the
  others behind it. One that is plugged in again in that time may stay silent until the program has let go of it.
- With Windows a device for MIDI belongs to one program. In it an instrument is open once for all that listen to it, such
  as a `MidiIn` and a `Bindings`; a second `MidiOut` to one device is told that it cannot be opened. On macOS an
  instrument that is plugged in while the program plays may stay unseen until the next start.
- **A camera.** Without a `:device` the first that can be opened counts, in the order of the system. On Linux a camera has
  a second device that gives no pictures; what `udev` knows says which it is, and no number counts it. Where nobody says
  that, as in a container, it counts. A camera delivers in some ways, each with a size, a rate and a format. The one that is
  taken has pictures at least as large as `:size` if there is one, then as many in a second as `:fps` says, or 30, then as
  few texels as possible. So `:fps` is a wish: `play` says which size and rate it has become.
- Its pictures come in YUYV, NV12 or as JPEG (MJPEG); a camera that has none of these, such as one with H.264 alone, is
  gone, and `play` says why. Their numbers count as those of a film with the differences of BT.601 and the primaries of
  sRGB, as a camera for a computer has them where it says nothing (PLUG-05). What a system says otherwise is not read.
- One thread takes the pictures and another one lays the newest on the raster, so that none waits for one before it. For
  one of 1920 x 1080 texels that took 30 to 50 ms on four processors that had other work as well; a camera that is faster
  than that has pictures left out.
- On Linux one camera after the other is opened, each once the one before has delivered or two seconds have passed: two
  declarations that mean the same one would take the memory for its pictures from each other.
- A camera that delivers nothing for five seconds counts as gone, and so does one that says so. It is opened again as soon
  as it is there. On macOS one that is pulled out stays open until the program ends, and a second one of its name is then
  not found.
- **macOS asks a person** whether a program may see. From a terminal the terminal has that permission; whoever makes an
  app of the engine needs `NSCameraUsageDescription` in its `Info.plist`. Until someone has said yes, the camera is gone,
  and `play` says that.

## NDI

NDI® is a registered trademark of Vizrt NDI AB, <https://ndi.video>.

- **What the computer needs.** An `NdiIn` and an `NdiOut` need the library of NDI, version 6. It is no part of this
  repository nor of what we hand on (ADR-0203): whoever wants NDI installs NDI Tools or the NDI Runtime from
  <https://ndi.video> on each computer that sends or receives, and agrees there to its licence. grafton-ndi looks for it
  beside the program, then in the folder that the variable `NDI_RUNTIME_DIR_V6` names, and then where the system looks.
  Without it both kinds of device are gone for the program, `play` says why and where to get it, and looks again every
  second; the show goes on.
- **An `NdiIn`.** The sources of the network count in the order of their names (NDI-06), and those that this program
  sends itself do not (NDI-05), also for ten seconds after an `NdiOut` was closed, as a network may still name it then.
  Another program with an outlet of the same name on the same computer is taken for the program's own. They make
  themselves known only after a while, so the first look at them takes a second and a half. A source that comes later
  changes nothing for an `NdiIn` that is open, but its number may mean another one at the next start.
- One thread takes the pictures and another one lays the newest on the raster of `:size`, as with a camera. Red, green,
  blue and the opacity come as 8 bits each, whatever the source sends. An interlaced picture is made whole by NDI.
- A source is there once its first picture has come; one that gives none within two seconds is looked for again. It counts
  as gone when it is not reached any more for five seconds, or sends for so long only what cannot be read. One that is
  there and sends nothing new is not gone: its last picture stands.
- **An `NdiOut`.** One thread makes bytes of the newest picture that the program gave, and another one sends what is there
  each time that a picture is due (NDI-12). So a tick waits for neither. Where they do not keep up, or the program
  gives more pictures than `:fps` says, pictures are left
  out. NDI takes no picture with an odd width: with one the `NdiOut` is gone, and `play` says so. A picture of another size than `:size` lies on it as `:fit` at the `output` says, as a whole where that is left out (NDI-11), and beside it all is transparent (NDI-15).
- Whoever opens a second `NdiOut` with the same name leaves it to NDI how the two are told apart; `play` says the name
  under which each is seen.

## What is checked

`tests/files/README.md` says what the small files of the tests hold: pictures, tones and signs that are known, so the
tests compare numbers. The mixer is tested at a device that is only computed, with ticks that come late or not at
all and with a clock that runs faster or slower. Beyond that, films, pictures and sounds in all these formats were
compared with what FFmpeg 6.1 gives: H.264 differs by at most 1 of 255 before the light is computed, HAP by at most
3, a sound by less than a hundred-thousandth, and a WAV or FLAC not at all. No test here hears a real device, sees with
a camera or plays an instrument: what comes from them is made by the test, and nobody has tried real ones yet. Of NDI
the tests see the bytes, the names and the times alone. A whole performance was played against a stand-in for its library
that lies outside of this repository, with a source, a swap and `Panic`, and none yet against NDI itself.

```
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --release --locked
cargo deny --locked check licenses
```
