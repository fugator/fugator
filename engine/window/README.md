# engine/window

The part of the engine that opens a window ([ADR-0153](../../docs/decisions/ADR-0153.md)), and the only one that depends
on egui, egui-winit and winit ([ADR-0154](../../docs/decisions/ADR-0154.md)) and on egui_tiles
([ADR-0163](../../docs/decisions/ADR-0163.md)). It shows the picture of a program while it performs, and beside it the
Controls, triggers and lists of cues with which one plays it, the graph of its text, the text itself, and a log of what
was told. Its rasters a GPU computes ([../gpu/](../gpu/README.md)), and its pictures, films, sounds and fonts
[../media/](../media/README.md) reads and plays, whose crates nothing here uses. On the picture one draws with the mouse.

It is a workspace of its own with its own `Cargo.lock`, so the engine in the folder above and the parts for the GPU
and for pictures, films and sound build without it.

```
Cargo.toml          egui, egui_tiles, egui-winit and winit, and wgpu to draw what egui says; no other crate from outside
src/main.rs         the command fugator-window
src/shell.rs        the window, as the system gives it
src/projector.rs    the picture in a window of its own, on a projector or a second screen
src/beamers.rs      all such windows, and which of them throws what
src/canvas.rs       the GPU that draws into a window, and how another one takes its place
src/start.rs        the page on which one chooses a program
src/desk.rs         what stands in it and what one does there
src/cues.rs         the lists of cues, and the button for `Panic`
src/learning.rs     which control of a MIDI device moves a Control, and how one says that with a click and a turn
src/press.rs        a button that acts as soon as it is pressed, and one that only acts when it is held
src/sheet.rs        the graph of the program, laid on a sheet that one moves and enlarges
src/sheet/          the wires that one draws in it, the list of new nodes, the parts of a score that one moves, and the
                    text that all of them change
src/text.rs         the text of the program, in which one types
src/text/           a file of it: what is typed there and not sent yet, and how that and a change of others become one;
                    the list of words below the cursor, the line that finds and replaces, the ways from a name to its
                    definition and back, and the line that gives a name another one
src/versions.rs     what the program was before, as pictures, and the way back to them
src/log.rs          what was told of the program, in its order; src/log/view.rs shows it and chooses among it
src/listed.rs       how a node stands in a list, in the graph and in the text
src/mapping.rs      the surfaces that one lays on the picture and on the wall
src/thrown.rs       what the wall shows of them, or their test grid
src/texts.rs        the sentences that explain findings and nodes, which stand in ../../docs/texts/ and not here
src/areas.rs        its areas, and where one has put them
src/kept.rs         what it still knows of them after a restart
src/performer.rs    the program that performs, on a thread of its own
src/keys.rs         what happens to a key, as a `Keyboard` hears it, and how the desk calls it
src/touch.rs        what a finger does on the picture, as a `Touch` hears it
src/mouse.rs        what the mouse draws on the picture, as a `Pen` hears it
src/paint.rs        the piece between egui and wgpu
src/light.rs        the light of a picture, made into the numbers of a screen by the GPU
src/fonts.rs        the fonts, which are those of the computer
src/report.rs       what went wrong, told where nobody reads standard error
tests/desk.rs       a mouse and keys at the desk, and the lines that come out
tests/learning.rs   a click beside a Control and a turn at a device, and the line for it in the file
tests/versions.rs   versions that are kept, and a mouse that goes back to them
tests/log.rs        what was told stands in the log, and one chooses among it
tests/keys.rs       the names of the keys, and what is typed with them
tests/sheet/        a mouse and a trackpad over the graph
tests/mapping.rs    a mouse and the arrows on the surfaces, and their file
tests/texts.rs      that something is explained about each finding and each node, and that its example performs
tests/kept.rs       what is kept, and files that nobody can read
tests/start.rs      the page on which one chooses a program
tests/paint.rs      the window drawn into a texture by each GPU, and the texels of the picture in it
tests/light.rs      what each GPU makes of light, beside what the CPU makes of it
tests/gpus/         the GPUs of this computer, for these two
tests/performer.rs  a program that performs beside a window, its recording, and its films and sounds
tests/rings.fuga    a program to try the window with
../deny.toml        the licences a crate may carry (ADR-0083)
```

## The command

In this folder

```
cargo run --release --locked -- tests/rings.fuga
```

builds it and opens the window with rings that run outwards, three sliders, a box and a button. `--help`, as any call it
cannot read, says what else it takes. On Linux it needs the library ALSA of the system and libclang to build
(`libasound2-dev` and `libclang-dev` on Debian and Ubuntu). What computes is what `fugator-gpu` takes, a graphics card
before all others, and standard error says which one it is (`../gpu/README.md`, "The command"). The window is drawn by
the first in the same order that can draw into it; that and each one passed over for it stand there, too. It ends with 0
when the window is closed, and with 2 where it cannot open one, or where the program of the call cannot begin and
someone reads standard error.

**Without a program**, as at a double click, it begins with a page: the programs (`*.fuga`) that lie beside
`fugator-window` or in a folder there, each with the comment of its first line. A click opens one, and "programs" at
the lower edge leads back. A file that is a module of another one there stands below these in a line of its own, and
can be opened, too. A program can also be dropped on the window, at any time. The page looks again every second, and
it says which GPU computes and which one draws.

With Windows it is a program without a console, so where nobody reads its standard error, the page says why a program
did not begin, and where there is no window either, the editor opens with the reason (`src/report.rs`). What standard
error is to say, someone has to redirect. The folder that one can hand on is made by [../package](../package/README.md).

**What performs** is what `fugator play` performs, tick by tick, and with what `fugator-media play` reads and plays.
`main` computes a tick for each picture that the screen shows on which its first output is seen, at 144 pictures a second
as at 50, or as many as the program says behind `:rate` (LAG-21, LAG-22). That is the screen of the projector that throws
this output, of several the one with its first part, and without a projector the one with the desk. The window asks the
system for that once a second, so the rate follows it to another screen (LAG-26), and it is 60 where the system names none
and while the window is minimized (LAG-25). The ticks follow the clock of the computer and not the signal of the screen
itself, of which `wgpu` says nothing: where the two run apart by a tiny part, once in many seconds a picture is shown
twice or left out. No rule says that the picture grows with the window. So its size comes from the call, as with `play`,
or else is 1280 by 720, and the window shows it over black as the `:fit` of its `output` says (RASTER-27): with
`:contain`, or where nothing is said, as a whole and as large as it fits (DEVICE-71), with `:cover` over all of the place,
so that what stands over is cut off, and with `:stretch` drawn out to all four edges. That is so in the area "picture",
alone on the screen and on a projector, and a finger is always on the place of the picture that one sees there. A `(still
…)` behind `:fallback` lies there as a whole. Where one picture fades into another that lies otherwise, each stays where
it lies. A window that is slower than the program leaves pictures out, never a tick.

**On several computers** windows show the same at the same time: one is called with `--lead`, the others with
`--follow` and the address of its computer (`../README.md`, "On several computers").

```
fugator-window show.fuga --mode show --lead
fugator-window --follow 192.168.0.10 pictures/
```

A window that leads does so for whatever program performs in it, also for the next one, and says how many follow. One
that follows waits for the leader, also before it is there, and shows its graph, its text and its Controls, too. A
Control that one moves there moves everywhere, and so do `Go` and `PANIC`: they go to the leader and hold for all. The
program changes only at the leader. It performs in the mode of the leader, so in a show its desk begins locked, too.
Where its projectors throw the picture is its own: that is kept in `follower.mapping.json` in its folder. Keys, fingers,
the mouse on the picture and `take the new one all the same` count only at the leader.

**When no picture comes any more**, because the program gives none, hangs or has ended, the last one stays, as long as
someone works on the program. With `--mode rehearsal`, `show` or `installation` the wall goes to what stands behind the
`:fallback` of its output (FALLBACK-01 to FALLBACK-09), such as

```
(Venue foyer (Output wand :display 1 :fallback [:last-frame 2.0 (still "pause.png") 30.0 :black]))
```

and in an installation without one after 30 seconds to black. The output lacks its picture once none has come for a quarter
of a second (FALLBACK-14); a picture that is late counts the same (FALLBACK-04). Until then the last one stays, also where a
chain does not begin with `:last-frame`, and the next one stands there at once, so a program that gives five a second does
not flicker. From one step to the next the wall fades for half a second, and back as long as the picture was missing, at
most half a second (FALLBACK-08). That goes for `main` of a program without a `Venue`, too. The pictures of the files are
read when the show begins and with each new version, beside its ticks, and in a rehearsal also when a file changes
(FILE-66); the chain of a version counts once they are there, and one that does not perform changes nothing. When the show
of a program begins anew, or that of another one in its place, the wall fades to black, until that one gives a picture
(FALLBACK-05). A program that is chosen on the page begins on a black wall. The lamps go on as well, in every mode, and also
while one sees that page (`../src/lighting.rs`).

While someone works on a program, the value of one that gives no picture stands there, also where the version before was a
picture.

The light of a picture goes to the graphics card as the raster holds it, and there the numbers of the screen are made
of it, the same as those of `Picture::rgba`: the CPU would take longer for them than a tick lasts, for a picture of 1920
by 1080 in colour. What a graphics card has computed comes to the CPU before that and goes back; that way is still to
be saved (#757).

**Whoever moves a Control** writes the line that `play` takes on standard input, such as `speed 1.5`, so with
`--record evening.fuga` a performance can be computed again (ADR-0091); one that begins anew writes `evening-2.fuga`.
Where the disk is full, the program performs on, and the desk says behind which tick the recording has ended.
A Control of `Float` or `Int` with a `:range` is a slider, without one a number to drag, a `Bool` is a box. Where the
`:default` is a case of an enum of the program of which no case holds anything, each case is a button, and the one on
which the fader stands is lit. For every other type one types an expression and Enter; above that field stands where a
line or a cue took it last. A number can be typed, too, and counts with Enter. A trigger is a button, and so is each
list of cues: `(Go l)` goes on in it. Where the engine does not take a line, the fader goes back and the reason stands
below. A Control shows where its fader stands, also while a cue moves it, not what `show` sends on its way there under
`:slew`.

**A key** that the program names in its `Bindings` writes its line, such as `Desk (key :space)`, at once and not only with
the next picture (CUE-41). It is called as browsers call it, in lower case, whatever Shift does to it, and one that is held
counts once. The window then does nothing else with it: Escape is `Panic` where the program says so and does not leave the
whole screen, which F11 always does. While one types a text or a number, a key is a letter of that. As long as `Panic` is
on, the picture is black, and a line below says why, or in the view for the show a button (CUE-49).

**A control of a MIDI device** that a `Bind` names moves its fader, too (CUE-39). Beside each Control for which that can
be, a `Float` with a `:range` (CUE-44), stands which one that is, such as `MIDI 7`, or only `MIDI`. One clicks there and
turns a control of any device: the line `(Bind (midi-cc 7) speed)` then stands in the text of the program, as a gesture
in the graph would write it, and `undo` there takes it back. The two belong only to each other from then on. What the
control has moved before it moves no more, and the desk says so. `×` takes it off. Where the two lines for that stand in
two files, it is not written, as no gesture of the graph changes two at once, and the desk says that. As long as it
waits, the line below says which devices it hears, or why there is none; a control counts as turned once it has gone two
steps, so that one that trembles by itself is not taken. It waits until one clicks there once more, presses Escape, or
no longer sees it, and only for so long it listens (`../src/learn.rs`). In the view for the show and at a window that
follows another one there is nothing of it, as it changes the program.

**The graph** is that of the text that performs, as `fugator graph` draws it (`../README.md`, "The graph of a program").
Until one moves it, all of it is seen, or its upper part where the words would be too small else. The mouse drags the
sheet and its wheel enlarges what lies under the pointer. A trackpad moves it with two fingers and enlarges it with a
pinch where the system tells it from a wheel, as macOS does; with Windows two fingers enlarge it, too. The button
"whole", or two clicks beside the graph, shows all of it until one moves it again, and "100%" makes it as large as it is
meant to be read, where what is chosen stays where one sees it, or else what is in the middle. Of a program in several
files each has its part of the graph, and above those behind the first stands the name of the file. A click on a node
lights it with the wires at it, and below stand its line, with the name of its file where there are several, what it
keeps, reads and does, and its text. When a file is saved, the graph follows as soon as the new version performs, and a
sheet that was moved stays where it is.

With Shift a click takes one more node to those that are chosen, or one away from them, and a frame that one draws with
the mouse takes all that it touches in the region in which it begins; from beside the graph these are the definitions
and declarations on the sheet, or where it touches none, the nodes in `main`. Whoever moves one of several nodes that
are chosen moves all of them. A click beside the nodes and Escape let all go.

Delete or Backspace over the graph, or the button "delete" below it, takes what is chosen out of the text, and a hole
`_` stays where it was read. What stood in a node without a name of its own, and is not chosen, stays as a node that
nobody reads; what lies in a region goes with it, and so do an effect, a `fn` and the steps of a `sequence` that stand
in it. With Ctrl, or the button "take out", what comes in at the first wire of a node goes on to where the node was
read; an effect gives nothing, and only goes, as a step of a `sequence` does. A definition or a declaration goes only
where nothing in the program needs it any more, else the line below says what is read, or which error the program would
have. A branch of a `match` and a method are parts of their form and go only with it. In an open `states` or `Timeline`
the keys take away only the part that is chosen there, and the node itself once one has chosen it by its head.

Ctrl+C copies what is chosen, or the button "copy", and Ctrl+X takes it out besides. Ctrl+V puts it in where the pointer
is, into the region that lies there, and the button "paste" in the middle of what one sees; Ctrl+D puts a copy beside at
once. Copies lie to each other as the nodes did, a little farther off where something lies already, and they are chosen,
so that one can move them on. They are joined to each other like the nodes. A wire from elsewhere comes along by its
name: it comes from what is called so where the copy lies, which can be another node, and leaves a hole `_` where
nothing is. A copy of a definition gets a name of its own. Calls that were copied with it call the copy, all others go
on calling the first one. By Ctrl+D it goes into the file of the one it was copied from, of several into that of the
first, and by Ctrl+V into that of the definition nearest to the pointer. The line below says why something does not go
in, as a step of a `sequence` by itself, what a program can hold only once, or a call of a definition that this program
does not have. The clipboard of the computer gets the same words, for the text area or another program. Once that holds
something else, Ctrl+V over the graph says so and puts nothing in.

Ctrl+G, or the button "group", puts the nodes that are chosen into a definition of their own, `(defop group1 …)`, and a
call of it where the last of them lay, with a field in which one types a better name at once. What they read from
outside becomes the parameters, with the types that the checker knows; what stands in one of them and is not chosen gets
a name and goes in as one, too. They need one result: where two of them are read elsewhere, nothing is written, and the
line below says which. Ctrl+Shift+G, or the button "dissolve", puts what a definition does in place of the call that
is chosen; the definition stays for other calls. Both leave what the program gives as it is, but in four things, and
then the line below says so: the numbers of `random` hang on the names around it; what a tick sends or saves comes in
the order of the text, which can be another one then; a name that a `prev` looks back at holds its last value in place
of a number that is not finite; and a definition rests as a whole in a tick in which a value is missing that goes into
it, also where it would not need it. Of one thing it says nothing: an operator that calls itself very often comes to
the limit of that sooner, as the new definition is one call more.

Two clicks on a value in a node, on an open input `_`, or on a node that is itself a value open a field over it, in which
one types something else: a number, a name, or a whole expression. It goes into the text with Enter, or as soon as one
presses something else, and Escape leaves it as it was; a field that one leaves empty gives a hole. What is no
expression is red, and nothing is written. In the same way two clicks on the name of a node, or on the head of a
definition, an island or a declaration, open a field for another name, which then stands wherever the file reads it.
Where another file of the program reads it, too, nothing is written, and the line below says so: "rename" in the text
area writes several files at once. What goes over several lines is typed in the text, and so is a comment and all that
stands in a declaration.

One draws a wire from a pin to another one, in either direction, or lets go of it on a value that stands in a node, or
on the node itself, where it goes to the first input that is open or is one more, as with `+`. Where a wire goes in
already one takes that off, and lets go of it at another end, or where it goes in nowhere, so that a hole `_` stays;
only the wire to the function that a call calls stays where it is. None comes from a step of a `sequence`, such as a
`stay`: what it gives is read only in that `sequence`, under a name in a `let`. Nor does one go in where only a step can
stand; a `wait-for` whose value a `match` takes makes room for one, and what it read stays as a node.
Under the hand the wire is bright where it would go in. With Escape, and where one lets go outside of the graph, all
stays as it was. Each such gesture changes the text at once and writes it into its file (`../README.md`, "A gesture in
the text"), and the program goes on as when a file is saved. The graph shows it before that, also where the version
before plays on because the new one has an error: then the wires and nodes at which the errors stand are red, and the
line below the graph says their codes once one has clicked on the node. Nothing is written where the file holds another
text by now than the graph shows, and that line says so.

A node that needs a name for its new wire gets one from the tool, and that stands in a field at once, marked, so that
one types over it (ADR-0157). What is typed counts everywhere in the text with Enter or as soon as one presses something
else, such as the next pin, and Escape leaves the name of the tool. A name that something else has there already, or
that is none, is red while one types and is not taken: with Enter one types on, and elsewhere the name of the tool
stays.

A new node comes from a list. Two clicks on free ground between the nodes, or in a region, open it there, two clicks
on a wire open it for that wire, and a new wire that one lets go of on free ground opens it for this one. It holds the
nodes of the library by topic and the `defop` of the program and its modules, each with its inputs, and below the list
stand the types of the marked one and what it does, with an example, or for a `defop` the comment above it. One types to search, goes through it with the
arrows, and takes one with Enter or a click; Escape or a click beside it closes it. For a wire it holds only the nodes
with which the checker finds no new error at this place, and the input that the wire goes into is bright. To find that
out takes about a tenth of a second on four slow cores, and some tenths where something reads the new node, in the
largest programs up to a second; meanwhile one can type, and half of the processor stays for the program that performs.

The node goes where the list was opened, with a hole `_` at each other input, and what lay there makes room. On a wire
it goes between the two nodes, and into an input with a value it takes that along. On free ground it gets a name from
the tool that one can type over at once, as with a wire; within a wire it needs none. A wire that leads through the
edge of a region, into a `prev` or to the function that a call calls takes no node, and neither does the ground of a
region that has no body of its own, such as beside the branches in it: there no list opens, and the line below says so.

A `states` is a small node with a sign at the right of its head, and a `Timeline` is its text with one. A click there
opens it, so that one sees the states and the lines between them, or the tracks over their scale of time
(`../README.md`), and another click closes it. As long as it is open, what lies beside it goes to the right and what
lies below it goes down. The places that are kept are those with all closed, so nothing is left of that afterwards, in
the graph or in its file, and one can put nodes somewhere meanwhile. A program begins with all of them closed.

Meanwhile the program shows what it does there. A `states` says which state it holds and for how long, in its node as
long as that is closed and at the box of the state in the open one, or below the diagram where that has no box for it;
the arrow of the line that led there is bright for a moment. On an open `Timeline` a line over the tracks stands where
each `playhead` does. Where such a form runs in several contexts, as in a `for-each`, each of them lights its own box,
with their number behind the time, and each head has a line; a closed `states` says what the first of them holds and in
how many it is so, as in `Rot  1.2 s 3/4`. What is seen is always that of the version whose graph one sees.

Beside the output of each other node stands what it gives just now, ten times in a second: a number with four digits, a
colour as a small field, the size of a list and its first elements, the name of a record, `none` where there is no
value. An event is bright for a moment and then stays with its value. A `Bool` that was true only between two of these
times says `true` in the same way for a second. In a program of more than some 250 expressions, what is there only
between two of these times can be missed. What several calls or elements compute says how many there are, and
between which numbers they lie, `×8 0.1…0.9`; `×8+` says that there may be more places, of which nothing is known. A
node that has given something and that nobody has needed for a second since then, as in a branch that runs no more, says
`off`. One of a branch that nobody has seen run says nothing. The word takes no place from the graph: it is short where
the next node is near, and none is there where the graph is shown so small that one could not read it. Whoever rests the
mouse on a node sees more of the value beside it: all digits, up to sixteen fields, why there is none, for how long it
has not been computed. The button "values" below the graph hides all of that, and then the engine does not gather it. In
`--mode show` and `installation` one sees the graph only in an unlocked window, and nothing is computed for it, so fewer
nodes say something (`../README.md`).

The button "times" beside it shows instead what each node costs, to find out where the time of a tick goes: how long it
takes itself with what it calls, `gpu` before it where the graphics card takes longer and `waits` where the processor
waits longest for that, and behind it the data that it hands on, from 0.1 MB in a tick on. A `~` before a time says that
it is an estimate: the part of the node in what is computed at once for many. A region, such as a `generate` or a
definition, says what all in it takes. The more of the time of a tick that is, the more it stands out: from 1 % on
green, from 5 % yellow, from 20 % red. Beside the button stands what the whole tick takes, and how much of that is in no
node. Whoever rests the mouse on a node sees all its times with their part of the tick, the data in a second, and what
goes to the graphics card and back. The program measures only while this is on; at first it is off. An assistant sees
the same over MCP (`../README.md`, "For a language model").

In an open `Timeline` one takes a Key, a Clip, a loop or a marker with the mouse and moves it along the scale, a Key
also up and down by its value, where that is a number in the text. The end of a Clip that has one of its own, and
either end of a loop, move by themselves. So does the beginning of a Clip, whose picture or sound stays where it is at
each time, as `:from` goes along. At its two upper corners one draws in how it comes and goes, `:fade-in` and
`:fade-out`; back at the edge the word is gone again. While one holds something, a bright line and a number say where it would
stand, and Escape lets it be. The text gets that once one lets go: only the numbers become others, and each stays
written as it was, `4:30` as a time of the clock and `2.5` in seconds. A Key and a Clip stay between those beside them,
and a loop between the others.

What one moves snaps to what is near: within five points of the time of something else it gets that time, to the
millionth of a second. That is a marker, either end of a loop, a Key, a Clip where it begins, has come, begins to go
and ends, 0:00, and a playhead that stands still, but not one that runs. All of a Clip or a loop goes there with its
beginning or its end, whichever is nearer, and a line that is wider and the name of a marker say so. Two Keys of one
track do not snap to one another, and neither do two markers or the beginnings of two Clips of one track, as one of
them would be hidden. What two clicks put in snaps, too, and so do both ends of a loop that one draws. Where nothing
is near it goes in steps, and how large they are goes by how large one sees the scale: the larger it is shown, the
finer they are. With Shift nothing snaps, and the button "snap" below the graph turns that around. There is no
snapping to a beat, as a `Timeline` says none.

Two clicks on the row of a track put a Key there, as high as one has clicked, or a Clip of the source of the one before
it, also where that one goes on until the next one comes, and two clicks on the scale a marker. Along the scale one
draws a loop, and a click on the `+` before it puts a new track below the others, with one Key. Two clicks on a Key give
the way to it the next curve: `:in`, `:out`, `:in-out`, and then none again. Delete, or the button "delete" below the
graph, takes away what one has chosen with a click, a track by its name; the last one of a track stays, and so does the
last one of all, and a track or a marker that the program reads. All of it goes into the file, and back out of it with
"undo", as with a wire. Not there yet are names and values that one types in the score, a new track with Clips, and a
score that is larger than its node.

One takes a node with the mouse, a region such as a `for-each` or a `defop` by its words above, and puts it somewhere
else (ADR-0158). A node without a name goes with the one in whose text it stands: whoever moves `licht` moves the
`(weich ziel)` in it, too. Where it is dropped it stays, and what lies under it makes room. Until one has moved the
first node of a region, all in it are laid out anew with each version of the text; from then on they stay where they
are, and a new one comes beside what it belongs to. Escape takes a node out of the hand again. The button "undo", or
Ctrl+Z over the graph, takes back the last move or gesture, up to a hundred of them until the program begins anew, and
"tidy" lets the whole graph lay itself out again, which "undo" takes back, too. A gesture goes back in its file; where
someone has written another text there meanwhile, those before it cannot be taken back any more. What the program held
and lost with a gesture does not come back with that. A line of the text that goes for a while has its
nodes where they lay when it comes back, or near there where something else lies there by now. That goes by the name, so
another thing that gets it lies there, too; "tidy" forgets all names that are gone.

The places stand in a file beside the program, `malen.layout.json` for `malen.fuga` (`../README.md`), which the window
reads when the program begins and writes when they change; when nothing has a place any more, it removes the file. Who
copies a program with its order copies both. A file that cannot be read holds nothing up: the line below the graph says
so, the graph lays itself out, and the file stays as it is until one moves a node. That line says it, too, when the file
cannot be written, which the window tries again every two seconds. Whoever gives a node another name in an editor finds
that node placed anew, and the others where they were; only where there is no room for its new name between them, what
follows goes down or aside.

**The graph, the text, the versions, the picture, the mapping, the Controls, the cues and the log** are areas that one
moves (ADR-0163). One takes an area by its tab, or all that lie over each other by the bar beside their tabs, and lets
go at an edge of another area, so that it lies beside it, above or below, or in its middle or among its tabs, so that
both lie over each other and a click brings each to the front. The line between two areas moves, too. No area can be
closed. One that has nothing to show, as the Controls of a program without any, is not seen meanwhile and comes back
where it was, in front if it was there. A window begins with the graph above the text in its left half and the picture
above the Controls in the right one, and the mapping lies behind the picture, and the cues, the log and the versions
behind the Controls; when the window becomes larger, each area grows with it.

Where the areas are belongs to the window and not to a program, so they stay when another one is opened, and also after
a restart: as soon as one has let go of an area, that is kept in the file `fugator/areas.txt` where the system has the
settings of programs (`%APPDATA%` with Windows, `~/Library/Application Support` with macOS, else `$XDG_CONFIG_HOME` or
`~/.config`). The button "areas as at first" in the lowest line, which is there once something was moved, brings back
the beginning and removes the file. A file that this window does not understand counts as none and stays as it is until
something is moved, as a later version may have written it. In one from before there was a graph, the graph comes to the
left of what it says, where there was no text yet, that lies behind the graph, where there was no mapping, that lies
behind the picture, and where there were no cues, no log or no versions, those lie behind the Controls.

**The cues** stand below each other as in the text, each with its name, its title and how long it fades. The active one is
marked "now", and a bar says how much of its fade is over since the `Go`; what a new version changes about the active cue
moves in the time of its `:update-fade`, and no bar says so. "next" marks the cue that the next `Go` brings (CUE-14,
CUE-15), also after a new version has taken a cue away (CUE-54). The big button above says that one, too, and sends
`(Go l)` as soon as it is pressed, not when it is let go of. Behind the last cue it does nothing (CUE-17). To reach another
cue (CUE-16), one clicks it and then the button that comes below the list, such as "go to 4  Morning now", so a click on the
list alone changes nothing. What stands there comes from the tick whose picture one sees.

**PANIC** makes the picture black and the sound silent at the first press (CUE-46, CUE-47), in every program, also in one
without `Bindings`. As a second `(Panic)` would end it (CUE-48), the button then has other words and has to be held for 0.8
seconds. The next tick takes it, as it takes every line: in a program that hangs nothing happens until it goes on, and the
button says so and sends no second one meanwhile, however often one presses.

**The view for the show**, behind the button "lock for a show" in the lowest line, holds only what one plays with: the
picture, the Controls below it, and at the right the cues and PANIC, which nothing that is said moves away. The window is
locked then. There is no graph, no text and no mapping, no way to another program, and below stands only what is broken or
gone. A file that is dropped on it is not taken; F11, Escape and closing do nothing to a projector; and the window itself
closes only when one wants it a second time, between one and six seconds after the first. A line below says what was not
done. Where the picture fills the screen, F11 leaves that and nothing else does. The areas are as before when one leaves
that view, for which one holds "hold to unlock" just as long. With `--mode show` and `--mode installation` the window
begins in it, and the lowest line says the mode in every one. The lock is one of this window: a new version from an editor
and a line from elsewhere are taken as before, and with macOS Cmd+Q ends everything unasked. While one finger moves a
Control, a second one presses nothing, as egui hears only the first.

**F11** makes the picture fill the screen on which the window is, without the pointer, and F11 brings everything back to
where it was; Escape does the latter too, unless the program takes that key. There the picture lies as the mapping says,
and without one as its output says.

**The mapping** is an area in which one lays the picture on what stands before the projector: the sides of a cube, a
door, a column. It shows the picture as the program gives it, "the picture", and what the projector throws, "the wall".
"+ surface" adds a surface. In the picture one says which part it shows, and on the wall one drags its corners to where
they shall lie; a flat one is thrown as by a projector that stands at an angle, so that straight lines stay straight.
The numbers behind "grid" divide a surface and give it more points to drag, so that it bends around a column, and "flat"
takes the bends back. "turn" and "mirror" change which corner of the picture lies in which corner of the wall, and "to
the front" brings a surface over the others. What one drags lands on a point of another surface when it comes near, but
not while Alt is down; the arrows move by one texel, with Shift by ten; Escape takes back what one is dragging, and
"undo" or Ctrl+Z the last step for the output that one sees, with what the same step did for other projectors. A program with a `Keyboard` has these keys, so there one has
the mouse and the buttons.

The projector shows at once what one drags here: "projector" below puts the picture on its screen, and everything no
surface covers is black there. "test grid on the wall" shows lines and names in place of the picture there, to measure by.
F11 shows the same on the screen on which the window itself is, but there nothing can be dragged. The tab of the mapping
is always there, also for a program without a picture, which then has nothing to lay on a wall.

The mapping is no part of the program (ADR-0196): `show` paints its picture as before, and no Cue and no Control moves a
point. Nor does the `:fit` of an output: with a surface, and with the test grid, all is counted from where the picture
lies as a whole. So where the program says `:cover`, the first surface brings the whole picture back at first. The mapping
stands in a file beside the program, `malen.mapping.json` for `malen.fuga` (`../src/mapping.rs`), for each output by its
name, and is written as soon as one lets go. Where that fails, a red line below says why, and it is tried again every two
seconds. What another window has written there for another output meanwhile stays. A program without that file throws its
picture as its output says, and "the wall" shows all of it. A file that cannot be read is not written over: the area says
what is wrong with it, and only "replace it" begins anew.

Where a program has several outputs, or several projectors throw the same one, names above the mapping choose whose
surfaces one sees. Two projectors that share a picture each have surfaces of their own: those of the first stand in the
file under the name of the output, those of the second under `wand 2`, and so on. "side by side" gives each of them its
part of the picture, from left to right in this order, as large as it fits its screen; the number beside it says how much
of a part overlaps with the next one. Where two projectors light the same place, each fades out, so that their light
together is that of the picture (ADR-0197). "soft where they overlap" works that out anew after one has changed which
parts they show, and "soft edge" sets it for each side of a surface by hand, in hundredths of the surface. The fade counts
on light, so it needs to know how a projector makes light of a number: "curve of the projector" is 2.2 at first, and
where the seam is brighter or darker than the rest, another number helps. A dark picture still shows the seam, as a
projector also gives a little light for black, and there two of them do.

**"projector"** in the lowest line shows pictures on other screens, too, on as many at once as the computer has, while the
window with the graph and the Controls stays where it is. The list there has every other screen, each with its size and
how many pictures a second it shows, and a window of its own that one puts where one likes. On a screen there is nothing
but the picture, as its output or the mapping says, over black and without the pointer; without a program, and
before its first picture, it is black (DEVICE-69). F11 there makes such a window fill the screen on which it is, or lets
it go again, and so does Escape unless the program takes that key. The keys and fingers there are for the program, too.

A projector that is new throws the first output of the program that no other one throws, and where all are thrown, the
first one once more, for a mapping that shares its picture between them. The list has a line for each projector, in which
one chooses something else for it or closes it. "only in this window" closes all. A projector whose output is gone from
the text keeps its last picture while the program goes on, unless another output has no projector. With another program
they are shared out anew. What stands behind `:display` of an `Output` chooses no screen, as no rule says yet which one
it means, and after a restart one opens the projectors again. Of a program with several outputs the area with the picture
shows the one that one chooses above it, at first that to which the program gave a picture first.

Each window draws at the pace of its own screen and shows the newest picture that is ready then. So a projector with 24
or 50 pictures a second slows down neither the program nor the desk nor another projector, and the wall goes on where the
desk is slow. Nothing makes two projectors change their picture in the same moment, so one can be a picture ahead of the
other. The button says how many pictures each has shown within the last second. Where a screen goes, as when a projector
is switched off, its window is hidden at once, so that it does not lie over the Controls, and the desk says so; when the
screen comes back, the picture is there again, also in another size (DEVICE-74). Under X that part does not work: winit
does not notice there that a screen has gone. Under Wayland no window can be hidden, so it may be seen on another screen
then.

**The keys of the window** are for the `Keyboard` of the program, if it has one (DEVICE-28 to DEVICE-31), and then do
nothing else in the window: a space does not press the button that was used last, and over the graph the buttons do what
Delete and Ctrl+Z do else. F11, and Escape while the picture fills the screen, stay with the window, and so does
everything as long as one types into a field. Whoever goes to another window lets go of every key. `pressed` and
`released` have the names that the W3C gives the keys, such as `"a"`, `"Shift"`, `"ArrowLeft"` or `" "`; `text` has what
is typed, but neither Enter nor what is pressed together with Control or the key of the system (PLUG-11). A key that was
down before the window came to the front counts from when it is pressed anew (PLUG-12, PLUG-13). The window hears all
keyboards as one, so a `Keyboard` with a `:device` of its own is gone.

**The fingers on the picture** are for the `Touch` of the program, if it has one (DEVICE-32, DEVICE-33). On a projector,
and while the picture is alone on the screen, a finger is at the place of the picture that the mapping shows there; one
that goes where the mapping shows nothing stays where it was last until it comes back or is lifted. One that begins on
the picture counts until it is lifted, also where it has left the picture; one that begins elsewhere is for the window,
as a mouse is. A mouse is no finger. The window does not learn from the system whether there is a touch screen, so a
`Touch` is there in every window, nor does it tell two screens apart; and macOS says nothing of fingers.

**The mouse on the picture** draws for the `Pen` of the program, if it has one (SRC-30). A stroke begins where the
left button goes down on the picture and ends when it goes up, also where the mouse has left the picture, or when another
window comes to the front. While the picture is alone on the screen the mouse is at the place of it that the mapping shows
there, as a finger is. On a projector it draws nothing. What the program makes of it is all there is to see: the window itself draws no stroke and no
brush. Every `Pen` hears the same strokes (SRC-32). A tablet draws only where the system lets it move the mouse, and then
like one. On Windows a pen comes to the window as a finger, so it does not draw yet.

**When a file is saved**, the program goes on as the new one, with what it holds, as `play` does it. Where the new one
has an error or something would get lost, the one before plays on, and below stands why; for a loss there is a button
that takes the new one all the same. Where the engine has stopped, or the first program had an error, the next one that
is saved with another text begins anew, and so does the program as its files are, with the button for it.

**The text** of the program stands below the graph at first, each file under its name. One types in it as in any editor,
and nothing half typed performs: only with Ctrl and Enter, with Ctrl and S or with the button "send" it goes into its file,
and from there on it is like any other version that is saved, also with an error in it, where the program before plays on.
A star beside its name says that a file holds something that is not sent. Where that are several, the button "send all",
or the same keys with Shift, sends them at once: no version performs that has one without the other, and where one cannot
be written, none is, and the area says why. These keys count in the line for finding, too, and behind the buttons one
goes on in the text. Enter begins the next line where the form goes on in which one writes, Tab moves on by two, and Ctrl
and Z takes back what one has typed since something else came into the file. What the engine says about a line stands
behind it, and its number has the same colour. The bracket at the cursor and the other one that belongs to it have a
frame. A node on which one clicks in the graph is marked in the text and comes into sight there, in whichever file; the
other way round, a click in the text lights the node that stands there, and brings it into sight if it is not.

Below a word that one types stand those that begin like it, from its second letter on: first the names in the same form,
then what the program defines, also in its other files, then the library with what each node takes and gives. Behind a
colon they are the keywords that the engine knows of the form around it, but for those that it has. Tab takes the marked
one. Up and down go through them, and Enter takes one only behind that: else it begins a line, as without a list. Where
the marked one is what one has typed already, these keys do what they do without a list. Escape closes it, and Ctrl and
space open it wherever a word can stand. What a node of the program takes is known once it is sent.

Ctrl and F open a line above the text for what one looks for, which is at first what is chosen there. All places have a
colour, the line counts them, and Enter or F3 goes to the next one, with Shift to the one before. "whole words" leaves
out what stands within a longer one, but not a name of which a field stands there: `p` is one in `p.uv`, and none in
`a.p`. "replace" puts what stands in the second field in the chosen place and goes on to the next, "all" does so
everywhere in this file, and one step back takes back all of that. Large and small letters are not the same, as in a
program. With "all files", or opened with Shift held, the line looks in every file of the program: behind the last place of
one comes the first of the next, a row below names the files that have some, each with their number, and leads there, and
"all" replaces in every one of them, which it says. Nothing of that performs before it is sent, and one step back takes it
back in all of them.

F12, a click with Ctrl held or the button "definition" leads from a name to the place that gives it: a binding or a
parameter, a definition, a declaration, an output of an island or a module, also in another file, and the graph follows as
with a click. Of a name of the library, which has no such place, it is said what it takes and gives, as in the list of
words. Alt and the left arrow or the button "back" leads to where one was before, step by step, also where lines have come
or gone meanwhile. What one has typed counts, sent or not, as long as it can be read; else it is what the program has.

F2 or the button "rename" opens a line in which the name at the cursor gets another one, in all files of the program and in
every place that means it: behind the prefix of a module and behind `:only`, as a keyword, as a cue or as what an input
reads. What is only called the same stays, as in a comment, in a string or by another binding. The line says in how many
places the name stands. Where the new one is taken, or a word would mean something else by it, or only types say who reads
the name, or a device or a file goes by it, nothing changes and the line says why. What comes of it is typed and not sent:
a star says in which files, "send all" sends it, and Ctrl and Z takes it back in all of them. Where somebody has typed on
in one of the files since, that one keeps what it has, and the area says that the step went back only here. What changes
although every word means the same it says at once, such as other numbers of `random`; what the program would lose, such as
the value of a `Stored`, it says when that is sent, as with any other change.

A gesture in the graph writes into the same file, and so may another editor. The area looks at its files ten times a
second. What has changed there is seen at once, and the cursor stays where it is in the text. What one has typed meanwhile
stands in the new text, too, if both are in different lines, and the area says so. Where they are in the same, nothing is
sent until one says which of them counts there; in all other lines both stay, whatever one says. Every line that nobody
has touched stays as it is in the file, to the byte.

What is typed and not sent stays when another program takes the place of this one: its file stands beside those of that
program until it is sent. It is none of its files, so "all files" and "send all" leave it out. When one closes the
window, that says first what would be lost, and closes with the next time.

**The versions** of the program stand under a tab behind the Controls, as pictures with their times, the newest first: what
the program was before. Each is kept that has performed for three seconds, once another one takes its place, in
whichever way it came, so not each stop of a slider, and the last one when the window lets the program go. A program
that nobody changes leaves nothing behind. The picture is what the program gave last. A click on one shows the lines
that would be other ones in the files, and the button "go back to it" writes them, all files at once, like any other
change: the program goes on as that version, with what it holds, as with one that is saved (`../src/versions.rs`). What
stands in the files until then is kept before, also where it has an error and does not perform, or was there only for a
moment. So nothing gets lost, and one goes on again in the same way. A picture never goes back by itself, however often
one clicks on it: the lines that open below move the pictures, and the next click could come to another one. The same
text is kept once, however often it comes back, and the one that performs is marked. What is typed in the text area and
not sent stays there.

They lie beside the program in the hidden folder `.fugator/versions`, which has a folder for each program by the name of
its file, and there in a folder for each version, such as `2026-12-30 18-05-59 0123456789abcdef`: its files as they
stood and `picture.png`, at most 192 texels wide and high. One can take a file from there with any other program. The
time is that at which the version began, by the clocks of the computer, and the last word is a sum of its files: where
someone has changed one of them, the window says so and does not go back to it. It takes none away. Only what lies in
the folder of the program belongs to a version: a module from elsewhere, as from `my-nodes` or behind a link, stays as
it is, and so do pictures, films, what is `Stored`, the places of the nodes and the mapping. All of it is read and
written beside the window, so neither that nor the show waits for a disk; only when the window lets the program go, it
waits for the last version, for two seconds at most. Where nothing can be written, the area says why. In the view for
the show there is nothing of it, and neither at a window that follows another one.

**When a graphics card is lost**, as when its driver starts anew, the engine stops with that reason, and whatever begins
after it opens the card again. The window looks by itself, twice a second, whether the card it had is there again. After
five seconds it takes the first that draws into it, be it one made of software, and stays with that.

Below stand the findings, how it is with each device of the program and the last message it did not take, the effects of
the last tick, how many pictures were shown within the last second, and how many ticks have been late. A click on a
finding, or on the reason why the program before plays on, leads to its line in the text, also where that lies behind
the graph, and to the node there, unless the graph is still that of the text before; a file that only the new version
has is not there yet. The name of a file with an error is red while another one is open.

**The log** keeps what was told since the program was opened, also what holds no more: the findings of each version that
the one before did not have, when a version began to perform or why it does not, how it was with each device and what it
delivered, the lines that were taken or refused, and what the program sent. Each row says the time and where it comes
from, such as a file, a device, a Control or the target of a `send`; more stands there under the mouse, such as the tick.
The newest stands below and stays in sight until one goes up. One chooses with the buttons of the kinds, of which one or
several can be on, with the list of where it comes from or a click on that in a row, and with words, all of which are to
stand in the row, and none of those behind a `-`. "show all" brings everything back, and "empty" forgets all rows. A
click on a row that has a place in the program, such as a finding, leads to that line of the text.

What comes with nearly every tick, such as the value for a lamp or a slider that moves, has a row for each of its first
ten values and then one for all that follow, with the last value and their number; after a pause of a quarter of a
second it begins anew. What is told only once, such as an address of a device that the program does not take, always has
a row of its own. Ticks that are late share a row from the first one on. Of each kind the last thousand rows stay, so a
long show does not fill the memory, and many lines push out no error. The log is that of one program: when another one
is opened, it is empty.

**A finding says in words** what is wrong and, once for each code, what one can do about it; its code stands beside that.
So do its line in the text, its node in the graph and its row in the log, without the second part. In the list of new
nodes, and in that of words below the cursor, the marked node of the library has a sentence and an example, and in the
first one a word of the sentence finds it, too. None of these sentences stands here: they are the files of
`../../docs/texts/` (ADR-0191), in German, and a build takes them in. Files of the same names in a folder `texte` beside
the program go before them, entry by entry; they are read when the window opens. Two reasons to stop have words as well,
a name that nobody knows and something that would get lost; all others stand there as the engine says them.

## How it is built

The program performs on a thread of its own, so its time does not depend on the window. The window takes the last tick
that is ready, hands it to the desk, and draws. With 60 ticks a second it draws 60 times, and between two of them only
where someone does something there.

What is drawn on a projector is drawn by a thread of its own with a device of its own on the graphics card, so that no
window waits for the screen of another. A picture that several windows of one output show is there once. While something
fades, each makes a picture for its own place and moment, and the others of that output wait so long. The program waits
for none. As soon as one of its pictures is on the screen, such a thread asks for the place of the next, which is where it
waits for the screen; only then does it look what there is to see, so the picture is as new as it can be. The thread of
the desk keeps the window itself, as the systems want it, and looks once a second which screens there are.

A picture goes from the GPU that computes it over the CPU to the GPU that draws it, also where both are the same: the
engine gives values, and keeps the device to itself. What that way costs, and whether a program and its window hinder
each other on one card, needs a computer with a graphics card.

The graph is laid out on a thread of its own, once for each version, so a large program holds up no picture: here it
took 4 to 11 ms for programs of 40 to 80 lines and about 50 ms for 800 bindings that hang on each other. To draw it took
less than a millisecond of each picture. What it looks like stands in one place for the window, the page and the picture
as SVG, `../src/graph/look.rs`, and which marks a graph is made of in `../src/graph/drawing.rs`.

The desk knows neither a window nor a GPU. It takes what `fugator::command::perform` tells and gives lines, so the
tests move a mouse over it without a screen. In the cloud, or wherever there is no screen, `Xvfb` gives one for the
whole command, and `mesa-vulkan-drivers` a GPU made of software.

Two features of the crates stay off for their licences (ADR-0083, ADR-0154): `default_fonts` of egui, so the fonts are
those of the computer (Segoe UI and Consolas with Windows), and `clipboard` of egui-winit, so what one copies in the
window can only be pasted there.

The text is cut into its colours by the engine (`../src/lexed.rs`), which does so also where nobody can read it, as while
one types a string. With 2100 lines in it a frame took less than a millisecond here, and about 5 while one types, on one
slow core and without what draws it on the graphics card. The engine finds the words, too
(`../src/graph/offers/words.rs`), by those colours alone. What the library takes and gives it asks of the checker the
first time, on a thread of its own. Which place gives a name it says as well (`../src/module/links.rs`).

## Not there yet

In the text: changing several places at once, and pasting what comes from another program (see above). A field behind a
point (`ball.pos`) leads to what the name before it means, as only types say of which record it is; for that reason a field
that the program reads in this way gets no other name. One step back goes only up to the last change that came from outside.

In the graph: typing what a declaration holds, and the names of parameters. In the list of nodes: effects such as `send` and
`output`, forms with branches or names of their own such as `match`, `cond` and `let`, a node into a wire through the
edge of a region, and the first node of a file that has none. Of a program that the engine does not know as a whole the
list holds everything, also for a wire. Beside the graph
painting with a pen that is pressed and tilted, a mark on the picture where it is, a log that is kept in a file, and a
window of its own for an area other than the picture.

On projectors: the same screens again after a restart, less light for black where only one of two projectors shines, so
that a dark picture has no seam, two screens that change their picture in the same moment, and a computer that does not
send its screens to sleep during a show, which one has to tell the system so far.
