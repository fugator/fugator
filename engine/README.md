# engine

The engine of Fugator, in Rust. It reads a Fuga program, checks it and computes it tick by tick on
the CPU, without a window and without a GPU ([ADR-0053](../docs/decisions/ADR-0053.md)). The model
of the specification judges it ([ADR-0054](../docs/decisions/ADR-0054.md)): where the model gives
values or reports an error, the engine says the same, to the bit, or stops for a reason that its
list names with the number of an issue; where the model is not determined, the engine gives no
value, no effect and no finding the model does not give. Beside it, [gpu/](gpu/README.md) computes
on the GPU what this part already computes on the CPU
([ADR-0119](../docs/decisions/ADR-0119.md)): so far the texels of a raster and the elements of a pool.
[window/](window/README.md) shows a program that performs in a window, with its Controls and triggers
([ADR-0153](../docs/decisions/ADR-0153.md)). [media/](media/README.md) reads the pictures, films, sounds, fonts and models of a
program that plays, and plays its sound ([ADR-0160](../docs/decisions/ADR-0160.md)).
[package/](package/README.md) makes a folder of it that starts on Windows with a double click.

Nothing in this folder says anything about Fuga or Fugator; that stands in the vault `docs/`
([ADR-0055](../docs/decisions/ADR-0055.md)). The rules for the code here are `AGENTS.md` rules 26
to 30, and its work comes as issues of the kind `engine`.

## What it computes

The engine has the parts of Fuga that the model has, but for these, at which it stops:

- hints for a swap that bring different values of one expression to one name, as it had them in two elements of a
  `for-each` or in two calls (`69-swap`, SWAP-72; #1281).

It checks a program, gives the findings, and computes `main` for each tick (`20-expressions`, "Der
Tick"); where `main` has no expression, a tick has no value (TICK-04). It computes a binding only where
the value of `main`, a cell or an effect needs it (INCR-01, INCR-27), once in the tick. It computes in
columns with masks (ADR-0053 sentence 5): the top level is a column of length 1, the body of a
`for-each` has a lane for each element, and what computes a raster has one for each texel. The warnings
at run time (NUM-04, NUM-16, EACH-27, TIME-08, TIME-14, LIB-10, LIB-27, DATA-32, CAM-09, POSE-26, DRAW-11, DRAW-20,
ANIM-14, ANIM-15) it does not give yet, and the model does not show them either.

**Vectors and colours.** A vector and a colour are records of their components (LIB-30, LIB-32, LIB-42),
so what computes over them per component runs over a column for each (LIB-33, LIB-34, LIB-43, COLL-71), and
a colour holds its channels multiplied with its opacity (RASTER-53). `lerp` and `mix`, which is the same
(LIB-29), go step by step as FADE-18 writes it, over `Vec2`, `Vec3` and `Color` per component (LIB-40). A `Stereo` is
such a record too, of its two sides (STEREO-56 to STEREO-59), but no texel.

**Mathematics.** `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `exp`, `log` and `pow` give their
exact result, rounded once (NUM-20), so the same bits on every computer (`src/exact.rs`): binary64 finds it,
and where that leaves two `Float` open, whole numbers say which one is nearer. What `78-math` says by other
names, such as `rotate`, `smoothstep` or `shift-hue`, stands once in `src/compute/composed.rs`, for the
columns and for the steps of a kernel. The noise is one step for both (`src/noise.rs`). A `prev` of `pi` or
`tau` stops for `time-values`, as in the model: nothing binds them, so no rule says which form holds the cell.

**State.** An `if` computes its condition and each branch that a lane takes; in the other a cell keeps
what it holds (IF-02, PREV-03), and so it is in a `match`. A cell is found by its place in the program:
the name it belongs to, or the `prev` itself where it looks back at no name (PREV-02, PREV-04). Cells
change at the end of the tick (TICK-02). A `reset-when` whose condition holds takes what lies in its
body, at any depth, before the body is computed (RESET-02, RESET-03). An `every-when` computes its body
in the first tick in which it is computed, where its condition holds, and in the tick in which a
`reset-when` around it fires (EVERY-06), and holds the value in between (EVERY-02, EVERY-03);
`(every n k)` is that with `(pulse-every n)` as its condition (EVERY-14, REWRITE-02), and `:phase` moves the
beat of a `pulse-every` (EVERY-23).

**Numbers that are not finite.** NaN and the infinities are values like others within a tick (`98-finite`), and `is-nan`,
`finite?` and `finite` ask for them (FINITE-01 to FINITE-03). Only what is kept for the next tick does not take them: a
cell keeps there what it held, each part of a list, a record, a map or a raster for itself and a vector or a colour as a
whole (FINITE-05 to FINITE-11), and its name gives in the same tick what it keeps (FINITE-16). A value port sends what a
cell would hold (PORT-53), and a message of an event port or a `Save` with such a number does not happen (PORT-55,
STORE-32). `src/compute/taken.rs` says all of that in one place, for the cells, the operators with state, the ports and
the swaps. A part that was never finite lies in the cell as a NaN with bits of its own, and who reads the cell puts
there what the start value has at that place, or the neutral value (FINITE-13, FINITE-14); a cell knows whether it can
hold such a part, so that it is looked for only there. In an island with `:nan-guard false` a cell takes everything
(ISLAND-43), and once a swap brings the guard, what is not finite there counts as never taken (SWAP-68). A kernel computes
with these numbers like the walk. One for the CPU knows nothing of what a cell takes: where one would get such a number or
holds a part that was never finite, the walk computes the raster, the elements or the loop. One for a device knows it, as
nothing takes its place there: `src/compute/filled.rs` puts into its steps what the start value has for such a part and
what a name shows. Of texels that lie on a device a cell takes there what it takes (`There::settled` in `src/kernel.rs`),
once the device has said that some are not finite. Where a name shows what its cell holds, and that is finite everywhere, nobody
has to wait for that: the kernel of its raster takes from the cell itself what is not finite in what it gives
(`src/compute/settling.rs`). That is so where the name stands for the `generate`, the operator, the `select` or the `mix` itself.
Where an `if`, a `let`, a call or another form of state stands between them, the device puts it there in a pass more, which nobody
asks for its outcome either (`goes_unasked` in `src/compute/taken.rs`), and so it goes for each raster of a record in a cell,
such as the state of a fluid. A cell that holds rasters in a list, an `Option` or another enum still asks.

**Native operators.** `delay` is the one that Fugator brings. It holds what it was given in each tick with the age
of it (`src/compute/stateful.rs`), and gives the one that lies nearest to its time (NATIVE-06). An operator that a
`defnative` declares is a `defop` whose body is the code behind `:crate` or `:wasm` (NATIVE-23), and so the reader
writes it out (`src/read/native.rs`): its calls, its name as a value and its signature are those of a `defop`. The
checker says what is wrong with it and where none of its kind may be reached: in a body on the GPU, in an exact
island, beside a `:resume` (E-FORM-03, E-NATIV-02, E-REIN-06, E-GPU-07, E-EXAKT-01, E-EXAKT-02, W-NATIV-01;
`src/check/native.rs`, `src/check/gpu.rs`). The code itself it neither has nor runs. By NATIVE-37 and NATIVE-38
each such operator would then be an `E-NATIV-01`; the model leaves that open, so the engine stops for `native
operator` instead, after all other findings. What the program defines under the name `defnative` is an operator like any other (NATIVE-23).

**Values that are missing.** In a tick an expression has a value or none (FAIL-01), and what needs one that lacks has
none either (FAIL-02). Beside the column of a node its instance keeps in which lanes it is computed and has no value,
each with its text (FAIL-14, FAIL-18), and only a program in which something can fail has such lists
(`src/compute/lacking.rs`). A lane that lacks something goes no further at a node: no branch is taken, no body begins,
and no cell is written (FAIL-03 to FAIL-07), while the others go on. A `catch` reads the reason as an `Error`, and the
reader writes a `try` out as what it stands for (FAIL-22, FAIL-23). Which hints a program gets for it (FAIL-37 to
FAIL-41), `src/check/failing.rs` finds with the types. In a kernel nothing lacks alone: one in which a hole stands, or
which reaches one through what it calls or through a function that it gets as a value, has no value as a whole (GPU-20,
`src/check/unfinished.rs`). Which function lies in another value, such as a `Some`, neither the model nor the engine follows: where
a body on the GPU can come to it, both stop (box `fn-flow`; `src/check/gpu.rs`).

**Several cases.** The reader writes a `cond` out as the `if` in each other that it stands for (COND-04, COND-07), and
notes at each but the first that the `cond` goes on there (`Tree::goes_on`). Only what sees the cases side by side asks
for that: such an `if` is no context, so an `(entered?)` in its condition reads the one around the `cond`, and each case
begins anew whichever held before (COND-03); the cases get their type together (COND-06); and at a swap from the `if` in
each other to a `cond` the bits of the inner ones become those of its cases.

**States.** A `states` keeps in one cell the state that holds, for how long it does, the events that wait and the last
state of each kind with its time (`src/compute/states.rs`). In each tick it computes what stands behind the lines without
`:on` of the state that holds (STATES-17, STATES-30), then asks one event after the other (STATES-12), then these
lines, and at last what stands behind those of a state that begins (STATES-18). The lanes go through that together:
each step computes for all of them that need it, so the elements of a `for-each` may be in different states. A condition
beside `:on` is computed once for each event that is asked, in an instance of its own, as it has no state (STATES-25).
It needs only its start: until that has a value it does not begin (STATES-33). A line without its time, condition or aim
does not count in that tick (STATES-31), and without what stands behind `:events` none comes (STATES-32).
What stands in a group keeps its cells under the place of that group, as a branch of a `match` does under its case,
and a swap finds them by the pattern of the group (STATES-28). A raster in a state keeps its size over a swap: what
SWAP-64 says of another size in the start value, it says of what a `prev` reads.

**Operators with state.** `rising`, `smooth`, `history` and the others of `83-state-operators` have one cell
each, at the place of the call (STATE-02), and take one step from it at each activation: it begins, rests and
ends with the context around it like that of a `prev`. What `added` and `removed` keep is found by its key and
its rank (STATE-14), as in a `retain`. Whether a value is the one before, they ask of its bits (STATE-06,
STATE-27, STATE-28). `smooth` takes `exp` as `src/exact.rs` computes it, the `Float` nearest to the exact value
(STATE-24, MATH-12).

**Functions.** A call of a `defop` computes the body with cells of its own (DEFOP-02, DEFOP-03): a cell
is found by the way of calls that leads to it and then by its place in the program; a `for-each` with
state on that way adds the element. The engine keeps its own stack over the calls, so no program makes it
recurse with them. A function lies in the calls around the place where it stands, not where it is called.
A `|>` it writes out before it checks (DEFOP-31), and once the names have their meaning the bare name of an operator of
the library as the `fn` that calls it (FN-05), with as many parameters as its place wants (LIB-63; `src/bare.rs`,
`src/read/bare.rs`). With how many arguments an operator may be called, no list says: the engine asks its own checker. A
call with an own sign (`84-own-signs`) becomes a call of its `defop` once the types say which one it means
(`src/sign.rs`); then the program is checked again.
Which body a method takes, the types say as well (IFACE-11).

**Comparing, ordering, hashing and mixing.** What `=`, `<`, a `hash` and `lerp` do with a value of several parts
(DATA-37, IFACE-23 to IFACE-28), goes over the columns of these parts: `=` and `<` part by part to the first that
differs, a `hash` from one part to the next, and `lerp` for each field of a record by itself. A list goes under
`=` alone (DATA-38). Where an `instance` of the program says how two values mix, `lerp`, `mix`, `xfade` and
`smooth` call its method for each of them (`src/compute/mixing.rs`), and an `xfade` with more than two branches
that run waits for one before it goes on with the next (FADE-17). Over a raster the texels are its lanes, a part
of them after another, where the blocks do not compute it.

**Option.** `(Option T)` is an enum like those a program defines (LIB-44), for `match`, `=`, a key, a cell and
a port, with `or-else` (LIB-45). What it holds has no type of the program, so the rules ask for that where
they ask for the parts of an enum (`Declared::Option`). The functions over lists of LIB-46 to LIB-55, from
`first` to `find-last`, call the function that they get for all elements at once. None of them has a kernel.
`is` is computed as the `match` that it stands for (LIB-56).

**Order, places and equals in lists.** What `85-data` adds over lists (DATA-20 to DATA-36) goes over the lists of all
lanes at once (`src/compute/elements.rs`). `sort` and `sort-by` give each key a number by its place in the order
(`Data::ranks`), NaN behind every other `Float` (DATA-22), and sort by these numbers, so that elements of the same
key keep their order. `contains?` and `distinct` compare by a number for each value, as maps do. `at`, `at!` and
`drop` copy no list. In a body on the GPU `is-none`, `at` and `contains?` have a kernel (TEXT-05): `at` reads the one
element, `contains?` is a loop over the list.

**Poses.** `Quat`, `Pose` and `Hit` are records of the library beside those of the program (POSE-02, POSE-05,
POSE-14), numbered behind them, so that a field path, a `with` and a pattern need nothing of their own. What `turn`,
`place` and the others compute stands once in `src/compute/spatial.rs`, as steps that a column of the CPU or a kernel
takes, each rounded as the rules write it, so both give the same bits. What `project` computed on the way to a hit
counts only where there is one (POSE-17). It has no kernel with a `:camera`, of whose angle it needs the tangent, and
is the one of these names that is not lifted over rasters (LIB-59). The `:pose` of a `draw-strokes` places the points
of the cut curve after `:grow` and `:offset` (POSE-24).

**Pairs and maps.** A pair has a column for each of its two parts, like a record (DATA-03, DATA-07). A map is the
list of its entries, in the order in which their keys first came (DATA-14), and what reads or changes one goes
over the maps of all lanes at once and compares their keys by a number for each (`src/compute/maps.rs`). None of these
functions has a kernel but `pair`. A vector that takes a pair apart is written out behind the reader (DATA-04,
`src/read/apart.rs`): the pair has a name, which no program can write, and the names in the vector stand for its
fields. So what checks and computes knows only names. By that name an error stands where the vector does, and a call
site and a cell that a swap looks for name both names as the vector writes them (DATA-45). Only what changes the text of
a program (`src/meaning.rs`, `src/edit/`) sees the vector itself.

**Collections.** A function that an operation calls for each element is computed for all elements at
once; `fold` and the forms of `iterate` go step by step (COLL-33, COLL-34). Only a `fold` that puts a list or a text
together makes all its steps at once too: where the step reads what there is so far only to put something behind it
with `append` or `str`, also behind a `let`, an `if`, a `match` or a call, each step gets an empty list, and the pieces
are put behind each other once (`src/scope/gathering.rs`). Where a few steps take far longer than the others, one
after the other takes less than that. So the walk goes one way as long as it takes no more than so many steps of the
tick, goes back then and tries the other way with twice as many, and begins the next tick with the way that led to the
end (`src/compute/ways.rs`); what a way left without its end took does not count. A `fold` that reads what there is
so far in another way, such as one that looks whether an element is there already, copies the list in each step, so
from about 5 800 steps on that make it longer the engine stops with `more elements than the engine counts`.
Several lanes share the elements of a list they all hold. A `for-each` computes its body for all elements at once. With state in
its body an element is found by its key and its rank among those with the same key (EACH-28), over a pool
by its place and generation, and without a key by its index; one that is gone takes its state with it
(EACH-16). Without `:domain :cpu` a pool lies on the GPU (GPU-03): here it computes as on the CPU, the
body of a `for-each` over it is a GPU body (GPU-05), and what an aggregate over it gives is a value on the
GPU (GPU-61).

**Transitions.** An `xfade` computes each branch whose case has a weight above 0 (FADE-10, FADE-13) and
gives the weighted mean of what they give (FADE-17); with a `:time` the weights are state of the `xfade`
(FADE-29). A `retain` keeps an element that is missing from its list for its time (FADE-43, FADE-47).

**Islands.** Each island has a clock (ISLAND-10, ISLAND-20 to ISLAND-23) and state of its own (ISLAND-19). A run takes
the ticks of all islands in the order of their begin (ISLAND-01) and ends with the last tick of `main`. A message lies
at its output until every island is past the tick that could read it; a tick finds by the clock what is delivered to
it (ISLAND-03, ISLAND-08, ISLAND-32, ISLAND-33) and reads it as PORT-03 to PORT-09 say. An event keeps where its
message stands among those of all islands, also through a `for-each` (EACH-03), and by that `merge` leads events
together (EACH-33). A port carries numbers, `Bool`, texts, times, records, enums and lists of them (PORT-17). The
effects of a tick are the messages `main` sends to its outputs (EFFECT-01, PORT-32), in the order EFFECT-14 and
EFFECT-15 name. `show` is an island at 120 Hz (PORT-27) that sends what the faders and triggers do (SRC-09 to SRC-19).
What happens there comes in with the recording (ADR-0053 sentence 5), also what a block says in its lines `;; @`
(ADR-0091): `Recording::of_block` takes them up, and without it they are comments. A time is a whole number of units
(TIME-01, TIME-02), and what `seconds` and `cycle` give is rounded once from the exact fraction (TIME-10, TIME-12). So
is each step of a `time-scaled` (STATE-49). What the language counts itself, from `wait` to `playhead`, counts the
whole time since the tick that the island has computed last, and only `tick-dt` and what is computed with it goes by
the time that `:max-dt` cuts off (LAG-14); a swap to another `:tick` leaves such a gap, too, and what is left of it
behind a step counts in the next tick (LAG-13, LAG-16). A time that the engine counts and a program sees stays at the
bound of its type (TIME-49); what an operator counts only for itself has 128 bits. A call site (RAND-02) is found
before the run, the way of calls to it in the tick.

**Days and times of day.** A `WallTime`, a `Date` and a `TimeOfDay` are whole numbers of microseconds or days
(TIME-21), and `src/civil.rs` counts them as the Gregorian calendar does. A line `;; @ k wall-clock t` sets
the clock at tick `k` of `show`; from there it goes on with the show, and the zone of the line is that of the
computer (`74-time`). Behind commas it may name the points at which clocks are changed, each with the zone from then on
(TIME-34, `src/zone.rs`). `fugator play` takes both from the computer, below. What reads the clock or its zone where no
line has set them stops for `wall-clock`, but only where it is computed. Which nodes read the zone, only their types
say, as at `t.date` and at the text of a `WallTime` (TIME-23, TIME-43); so the names of a program with such a node are
looked through twice.

**The computer.** Three lines of a block say something of the computer and not of the program, and hold for all versions
of the run (`src/pace.rs`). With `;; @ 4 :stands 0.5` nothing computes for half a second from tick 4 of `show` on, and
with `;; @ 4 welt :stands 0.5` only this island does not (LAG-27). Which ticks are begun later then and which are left
out, `src/island.rs` counts from the clock of the island: of the ticks that are due, one on the display computes the
last one only, as does one whose head says `:on-overrun :skip` or that computes in blocks of samples; any other also
computes those that are at most `:max-catchup` old, a tenth of a second without it, and blocks where it stands (LAG-02
to LAG-04, LAG-08). What was delivered to a tick that is left out waits for the next one that computes (LAG-05).
Where a swap comes in such a gap, the last tick due before it computes only if the next version brings none that is due by
the time the island goes on (LAG-12). So the swaps to come are tried first, on a copy of what an island hands on
(`src/session/gap.rs`); where one finds a place for everything only with or only without what waited, the engine stops, as
the model does (NR-253, `lag-swaps`). In `play` the next version alone says that.
With `;; @ 4 welt :takes 0.02` the next tick of this island that begins from tick 4 of `show` on, or `main` in its place,
computes for 20 milliseconds (LAG-34). What it sends leaves when it ends (ISLAND-07), and until then the island begins no
other one, while the other islands go on (LAG-10). Where an island goes on after a standstill while another one computes for
so long and has more to catch up, the engine stops, as the model does (`lag-order`).
Behind the gap all that the language counts itself stands where it would stand without one, and `random` gives what it
would give (LAG-14, RAND-03). What a program counts with `prev`, once a tick, does not, and neither does what it
computes with `tick-dt`, which `:max-dt` cuts off (LAG-09). With `;; @ 0 wand :shows 144` the screen of the output
`wand` shows 144 pictures a second, and 0 says that it shows none (LAG-28). `main` and each island with `:tick
:display` compute a tick for each of them, or as many as stand behind `:rate` at the `Output` to which `main` writes
first, or 60 (LAG-21 to LAG-25). Each rate is a fraction and each tick a whole number of units, also where the rate
changes (LAG-26). The engine itself never falls behind in `run` (LAG-30).

**Devices.** The engine has every kind of device, with `ok?`, `ready?` and `age` (`86-devices`). What a device delivers,
and that it goes or comes back, happens at `show` like the move of a fader, so a recording holds it (ZS-10). What
`output` or `:to` gives to a lamp or to an output for a picture is an effect of the tick. Only `fugator play` opens a
device, below. The `ControlChange`, the `TouchPoint` and the `Body` that devices deliver are records as a program writes
them, unlike a `Pose`: two of them compare only with a `derive` (TRACK-02). The `NoteEvent` is an enum. The picture of a
`Camera` is the only raster that comes from outside. Until the first one it is transparent, and it is always as large as
`:size` says (DEVICE-35, DEVICE-37). How one of another size gets that size, no rule says: a line may bring it, and a
swap may change the `:size` of a camera whose picture stands, but the engine stops where something reads it
(`camera-fill`); `play` takes neither. A reader may name another picture behind `:init`, of any size: with one that the
text does not show to be as large as `:size` says, the sizes count as unknown. A picture takes the room of its numbers,
one of 1920 × 1080 a sixth of all that a run keeps, and it waits for every island. So one of this size may come for each
tick of `main` where no island is slower; in `play` a second one for the same tick of `show` and a larger one do not
come in (`more messages than the engine keeps`), and neither does one of a camera that the engine has opened, whose
texels weigh the same.

**Cues.** `Presets`, `Cues` and `Bindings` (`99-cues`) belong to `show`, like the Controls that they move
(`src/desk.rs`): a cue moves faders as a hand does, and the last one to move a fader wins (CUE-23, CUE-32). What
happens at the desk comes in as a line, `(Go l)`, `(Go l :cue k)`, `(Panic)`, `Desk (key :t)` for a key of the
declaration `(Bindings Desk …)` and `Desk (midi-cc 7) 0.5` for one of its controls, so a recording holds it (ZS-10).
Before each tick of `show` the faders on their way go on, then the lines take effect in their order, and last what
waits behind a `:then` (CUE-35, CUE-58). A fader for which the `lerp` that the program writes gives no value in a tick,
or none that is finite, stays there where it stands, and its fade goes on (CUE-66). A Control of an enum has,
beside its value, the weight of each case while a cue takes it from one to another; an
`xfade` without `:time` straight over the Control reads them (CUE-27 to CUE-30). The values
in cues and presets are computed outside a tick (CUE-12), each one once. Where one of them, or the
bound that a control would turn to, has no value or one that is not finite, nothing happens at that fader (CUE-62); a
time behind `:fade` or `:update-fade` counts as not written then (CUE-63), and a `Send` sends nothing (CUE-64). Each time
one is asked for, the host is told which it is, with its line (`Host::drops`, CUE-65). `Panic` changes nothing of what is
computed: the tick only says that it is on (`Tick::is_dark`), and whoever shows its picture shows black, and every voice
at an output for sound goes on without being heard (CUE-49, CUE-50). Who shows the pictures hears of it with the tick of
`show` (`Host::puts_out`), before any other tick of `main` is given, so that the walls are black although `main` still
computes the next one for long. Only where the others wait for a picture, such as with one processor ("Pictures that take
long", below), Panic waits for it, too. At an `Output` with a `:role`, which would stay bright, the engine stops
(`library`). Where a `Bindings` names a control of MIDI, `play` opens every instrument for it (`src/midi.rs`), and what the
control says becomes such a line; one that no `Bind` names says nothing (CUE-39).

**Files.** `Image`, `Images`, `Video`, `Sound` and `File` are devices whose hidden output is what stands in the
file (`src/medium.rs`, `src/scope/file.rs`): it comes in at `show` like a message, so a recording holds it
(FILE-65, ZS-10), and stays when what comes later cannot be read (FILE-43). Of a picture, a film and a sound a
script knows no more than the size, the rate, the length and the names, and the texels of the k-th picture are
the number k; whoever plays gives the pictures themselves (`Inside` in `src/medium.rs`). `texture` lays a picture
on a raster of the size that its declaration says (FILE-26 to FILE-29), and the time since an event (FILE-17) is
state of the place where the call stands. A sound is no samples but voices, each with its source, its time, its factor
and the places where `pan` has put it (FILE-07, FILE-20, STEREO-52); each keeps the way that leads to its `audio`,
over calls and over the elements of a `for-each` by their keys, by which it goes on in the next tick (FILE-12), and from
the element that computes a function to an `audio` in that (FILE-96). A `Model` is a device like a `File`: what whoever
plays has read (`Figure` in `src/figure.rs`) stands as lists and records without a value for each corner
(`src/compute/figure.rs`), and a script writes it as a value (MODEL-12). In an
island on the sample clock a sound is a `Stereo`, the sample at the time of the tick (FILE-07, FILE-19), and silent as
long as nobody has read the file; `pan` puts it at its place (STEREO-60). With which factors, `src/pan.rs` says for
both, each rounded once (STEREO-50).
What a program gives to `AudioOut`, `CsvLog` and `Folder` is an effect of the tick.

**Timeline.** What a `Timeline` says is read from its text once (`src/timeline.rs`), its times exact and not as a
`Float` (LINE-35). A `track` finds the Keys around its place in each lane, and only their values are computed, once for
all lanes (LINE-11 to LINE-14); between two of them it is the `lerp` of these values, with a share that is rounded once
(LINE-33). A Key that has no value lacks only in the lanes whose places need it (LINE-09, FAIL-02). `texture` lays the
pictures of the clips over each other and `audio` gives a voice for each (LINE-17, LINE-18, LINE-36). A blend is new in
each tick, so the GPU computes it, by a kernel that the shares of the clips come into from outside. Where there is none,
where it cannot, or where more than 32 lie over each other, the CPU does on several threads, a channel after the other for a part of the texels at a time. Where no
clip of a track shows, its transparent picture is the one of the tick before, and lies on the GPU already. A
`playhead` keeps the place where it stands and whether its `:leave` was true since it is in its `Loop` (LINE-24), a
`passed?` the place of the tick before (LINE-26). In a body on the GPU what a `track` or a `texture` of a
`Timeline` gives comes into the kernel from outside, where its place is the same in all texels or one of some that
conditions choose; a place that each texel computes for itself, as in `(track t.a (seconds p.uv.x))`, has no kernel.

A clip whose source is a `fn` computes where its track is read (LINE-40, LINE-41). So `src/read.rs` writes the `fn`
beside each form that reads the track, once for each such form: there its names, its state and its random numbers are
its own (LINE-54, LINE-55), and all that is looked for in the form is looked for in it, too (`Tree::inside`). What
stands in the `Timeline` itself is checked and never computed. Findings in a copy are those of the text and are said
once; who looks at the values or the costs of a tick sees the copies of one `fn` as one (`Tree::same_as_the_first`). In
each lane only those clips compute that hold there and that no other one covers (LINE-42, LINE-44,
`src/compute/clips.rs`), and a fade is a `lerp` over what lies below (LINE-48). In a kernel the whole form is a value
from outside where nothing in it reads what is of a texel or an element, and where nothing in it has state, an id or a
random number, of which each element has its own (LINE-47, LINE-54): then the kernel is the same in every tick,
whichever clips hold. Else the bodies of the clips that hold are a part of the kernel, as where an operator of the
program reads the track or what stands behind `:else` is one of each texel; then one more kernel is made where a clip
begins, blends or ends. What is checked grows with the clips and the forms that read them, for each form has each `fn`
beside it: many places that read a track of many clips are better off with one operator that they call.

**A score as a value.** `record`, `edit`, `score` and `clip` give a value like any other: it goes through a `prev`, a
port, a script and a `Stored` (SCORE-01). Its clips lie in leaves of at most 128, each with the time at which its last one
ends (`src/score.rs`). What a program changes copies one or two of them and shares the others with the score before, and a
`play` looks only into those that reach its place. So with ten thousand clips a tick that records one and plays two places
takes a quarter longer than with ten (SCORE-39). A `play` calls its function once for all the clips whose values it needs,
a lane for each, and lays them over each other as a `track` does (`src/compute/score.rs`).

**Modules and versions.** A block of several modules (`;; ---`) the engine writes as one program: the root and every
module that `use` reaches (MOD-33), each name that a module defines with the name of its module, so it is the same one
in two versions. A block of several versions (`;; ===`) is read and checked version by version (ADR-0076), and computed
where none has an error. A `Save` is on its way like a message (STORE-03, STORE-04). After a restart an island begins as
at the first start and each `Stored` keeps what it holds (STORE-21, STORE-28); an island with `:resume true` goes on
(STORE-23). A swap takes over the state of each island: it pairs the bodies of the calls and of the `for-each` of the
two versions from outside in (SWAP-03 to SWAP-07), where a literal that changes how much state there is counts for the
text and any other does not (SWAP-24 to SWAP-27), and finds for each cell the place its name has in the new version
(SWAP-08 to SWAP-10); a pool gets the places and the `:overflow` that the new version writes (SWAP-28 to SWAP-33). What
finds no place is a loss, but for what a form without state and without `(entered?)` remembers (SWAP-34), and without
the word `confirm` in the line the old version then runs on (SWAP-12, SWAP-14). What lies on the GPU is no loss, unless
a `readback` brings it to the state of the logic, to a condition or to an output (SWAP-58, SWAP-59, SWAP-62); where its
name goes away, it goes to the cell with the same expression, if each version has just one (SWAP-60, SWAP-61), but not
into a step that a sequence comes to only later, as that begins anew (STEP-37). A cell there whose type changes begins
anew (SWAP-63), and so does a pool that goes to the CPU (SWAP-65). A `readback` takes along what it still waits for.
Where the new version writes another size for a raster in a start value, a `prev` reads the one in the cell in that
size, converted when it reads it (SWAP-64; `src/compute/resized.rs`). In a GPU body it does the same: the CPU converts
the raster in the tick in which a body first asks for it, and the kernel takes the new one, which stays while the old
one lies in the cell, up to four of other sizes or ways, and goes to the device in each tick like every raster that
the CPU has made. Only the raster that lay there at the swap: one that is computed later is another, also where it has
the same texels, but one that is passed on is the same (SWAP-69). Where a pool in a cell changes from the CPU to the
GPU or back without a swap, the engine stops as the model does (NR-247; `src/compute/sides.rs`).

A `(Moved [old] [new])` in the new version tells a swap what a place of the old one is
now (SWAP-35 to SWAP-52). That goes before all of this: what it names goes there with all that stands in it, also into
an operator and out of it, in each element or in the one with a key (SWAP-42), and in each instance, and what an input of
such an operator held goes to the wire that it reads (SWAP-56); of several values the one that was computed last, of those of one tick that for which a hint names just this place, and
without one that of the expression that stands furthest back in the old version (SWAP-67, SWAP-72). Two texts are the same where
they differ only in names that a hint gives (SWAP-46), so an `every-when` does not run again for a new name; the body of
an operator in which a hint names something for one of its calls only has another text in each of them. A hint that
has no effect says so (`W-SWAP-01`), and one that the version before had already can go (`W-HINWEIS-28`). A `hold-when`
and a `try` with `:hold` find their value again whatever others stand around them (SWAP-53).

**Rasters.** The engine computes the texels each from its place `p` (RASTER-09 to RASTER-11), some at a
time, so that a large raster takes no more memory than its texels. An operator, a name of the library over
numbers or a `defop` that gets a raster is lifted: it gives a raster of the same size and computes on the
texels at the same place, with a value of the CPU for every texel (RASTER-29 to RASTER-31). Two rasters
that meet have one size (RASTER-25); where the text shows two to be different, that is an error
(RASTER-22, RASTER-26). `select` computes both sides and takes for each texel one of them (RASTER-35,
RASTER-36). `texel` and `sample` read a raster at a place (RASTER-42 to RASTER-49), and an aggregate goes
over the texels row by row as over a list (RASTER-54 to RASTER-56). Lists, records and cells hold rasters
like any other value, so `(prev img img)` is the raster of the tick before. `readback` gives what a value on
the GPU was a tick ago, or `k` ticks ago with `:delay k` (GPU-55, GPU-57), and its start value until there is
one (GPU-53, GPU-59). The engine has each of them when its tick comes, so no deadline is missed (GPU-50).
A raster holds each channel of a `Color` in binary16 (RASTER-50), so the engine rounds colours where they
come into a raster and where a value on the GPU arises, also those in the fields of a record
(`src/half.rs`); the body of a delegate computes with what it reads in `Float` (RASTER-51). A colour with a
channel beyond binary16 has infinity there, which no cell takes (FINITE-08). A kernel rounds with a step of its own
(`Step::Half`): each
channel of the colour that a texel becomes, of the one that a `sample` in the body mixes, and of the one
that an aggregate over a pool on the GPU gives, for both are values on the GPU too (GPU-61). An aggregate
over a pool on the CPU keeps its `Float`. So a raster of colours stays on a device like any other, and
nobody goes over its texels afterwards.

**Drawing.** `draw` and `draw-strokes` compute on the CPU what a picture shows (`77-draw`): the triangles
of a mesh, once for each instance, and the tubes around curves, seen by a camera (`76-camera`), each texel
with its sixteen probes and one in its middle (DRAW-40, DRAW-44). Every step over `Float` is the one that the
rules write, rounded for itself (`src/draw/vector.rs`). What is left out is only what cannot change a bit: the
texels that a shape does not reach, the probes of a texel that lies wholly inside or outside a triangle or the tube of
a stroke, and the pieces of a stroke that are farther away than another. The bounds for this are wide enough for every
rounding (`src/draw/bound.rs`, `src/draw/tree.rs`); where they say nothing, each probe and each piece is asked. A texel
has probes of its own only once a shape covers a part of it. A target is painted in bands of rows, so that only the
probes of some bands lie in memory; where it is much work, the shapes cover several bands at once, on as many threads
as the computer has processors for, with the same bits. Where there are many triangles, it is found once for all bands which
of them reach its rows (`src/draw/rows.rs`). What several bands wait for is computed at once, too, and each band mixes the
values into its probes and gives its texels for itself (`src/compute/painting.rs`). A slot is a function like others: `:order`, `:width`, `:color`, `:pose`
and `:grow` compute for each instance, `:vertex` and `:offset` for each vertex or point, and `:fragment` for
each texel that a shape covers (DRAW-29, DRAW-59). For 1024 values or more the blocks compute what it gives
(`src/compute/slots.rs`, "Rasters in blocks"), and the walk in parts of 1024 where it has no kernel, such as one that gives a
text, or where something outside it lacks a value that not each element may need, such as the start value of a port (IF-02).
`curve`, `mesh` and `fit-curve` give values of the CPU,
which lists, records and cells hold like any other; there `points` gives the vertices of a curve (DATA-39) and
`length-of` its length (DATA-40). What a drawing costs counts as steps of the engine, and what it holds on
the way, such as the vertices of all instances and the points of all strokes, as elements, before it arises;
so one that is too much stops at one of these two limits, with about a million points of strokes in one
drawing. What a pen draws are such curves (SRC-04).

A drawing stands like any other expression while nothing changes that it reads (INCR-06). Strokes with a function that
reads the time, such as a `:grow`, are asked in each tick, cut up and placed; where all that their picture hangs on comes
out as in the last tick, bit for bit, they give that picture again, and no texel is drawn (`src/compute/again.rs`). Where
at most half of them come out as others, only the tiles of 8 × 8 texels around these are drawn, around where they were and
where they are now, in each row of tiles from the first to the last one (`src/draw/changes.rs`). All other tiles keep the
last picture, on the CPU and on a device, and of the strokes that stand only those are built that can cover something in a
tile that is drawn. Which one is another is asked in their order: one more before all others makes each of them another.
Into a target with depths or of a record all is drawn, and what a device cannot draw as a part, as it has no room for the
last picture beside the new one, it draws as a whole. Of one picture no tile comes from a device and another one from the
CPU. A drawing of which most changes again and again is looked at only now and then. Nothing is kept of strokes with a
`:fragment`, of those that are drawn into some fields of a target that has more, of what the CPU draws while the device is
not ready yet, and beyond 64 million numbers in `main` or in an island.

Where a device computes the rasters, in the window and in `fugator-gpu`, it also draws triangles, strokes and
texts (ADR-0184). The CPU still computes where they are, with all slots but `:fragment`, and cuts curves into pieces; then
it says for each tile of 8 × 8 texels which triangles and which pieces can cover something there, by the bounds above,
and which cover all of it (`src/draw/sheet.rs`). Where there are many, all threads share this. The device asks only for
probes near an edge, and mixes, into each field of the target. Of a text it gets the probes that this covers in a tile, as a sign can have hundreds of edges,
and the CPU goes along them. Where the instances of a mesh are the texels of a raster that lies on the device, or where its
triangles have 4096 corners or more, the device does this work,
too: `:vertex` is a kernel over the vertices of all instances (`src/compute/corners.rs`), and the device cuts the triangles
and makes the lists of the tiles, with the steps of the CPU, so that each corner has the same bits. Then neither the
instances nor the corners come to the CPU, and they count as no elements. A large mesh that is the same one as in the last
tick, such as a figure of which only the joints move, lies there from then on and goes over no more (`src/compute/meshes.rs`);
without a `:vertex` the device draws only such a one from there. The CPU computes the corners as before with an `:order`;
where `:vertex` gives something else than numbers and Bools, or could lack a value; and where a
step of it may be off by a last digit on a card, such as a quotient, a root or a sine. It also takes over where the shaders are not
ready yet, where the device has no room, where the triangles have more than four million tiles in the rectangles around
them, and where a corner of one that is seen lies more than 512 times the side of the target beside it, or has numbers with
too few digits. What it has to bring for that counts, except while the shaders are not ready: so with very many triangles a
program can stop for `more elements than the engine counts` only at a later tick, when a corner comes to lie that far away.
`:fragment` is a kernel there like the body of a `generate`, and each texel that a shape covers is a lane of it
(`src/compute/fragment.rs`): what it learns of the vertex or of the point of the stroke, the device
computes. There a probe may lie on the other side of an edge than on the CPU (GPU-90), but two triangles at one edge
never leave a gap (GPU-94). How far away a shape is under `:depth true`, which probes a stroke covers and to which
point of its curve a texel belongs, the device computes with the steps that the CPU takes; one that rounds each to the
nearest number gets the same digits, so that of two shapes the same one is in front. A colour may have another last
digit on a graphics card (AN-03). What the picture is drawn into and the picture stay on the device. To cover a texel
there counts no steps, so with a device a picture can come out where the CPU alone stops at its steps. What the CPU
does to see what the texts of a tick cover counts apart, up to as many steps as a tick may make; the texts beyond that
the CPU draws, and stops where it does without a device. What a device gets has an end of its own, eight million words
of lists for the tiles, where one for a piece of a stroke counts as sixteen with `:depth true` and as three where its
colour changes, and a tile that a text covers only in part takes 64; what needs more, the CPU draws.
All other drawings the CPU draws, too: those whose `:fragment` is nothing for a device, such as one with a `readback`, or
could read something outside it that has no value,
what is too large for the device or for a number of binary32, or too small for all its digits, and any that comes for
the first time, until the device has its shader ready, if all such drawings of a tick take the CPU less than about a
second, which it guesses before (`src/draw/light.rs`). Then what is drawn into comes from the device before that, and
so does a raster that a slot reads, and the picture goes to the device where a kernel reads it. That way costs time
for each picture; [gpu/README.md](gpu/README.md) says how much.

Whether the CPU has to draw after all a device may say only when the tick ends (`Device::was_wrong`), so that nobody waits for
each drawing. Then `tick` in `src/compute/mod.rs` computes the tick once more, from the state with which it began
(`Cells::as_a_tick_begins`), and nothing is left of the first go: what a tick sends goes out only when it has ended, and nobody
sees what an expression gave there. Where the device went in the first go the program stops as ever. That costs
little: the columns of the state and the elements of its loops are shared, and only what an operator holds beside them for each
element is copied, such as which branch of an `if` ran.

**Text in a picture.** `layout` sets a text (`96-lettering`): it cuts it into signs as Unicode does, ends its lines
at `:width`, orders the signs of each line from left to right (LETTER-25), and gives each its box, with every place
rounded once from what is exact (LETTER-63). `draw-text`, `text` and `hud` draw such boxes like `draw`, each text in a
plane of the world of its own, seen by the camera, and a probe that several signs of one text cover mixes once
(LETTER-38). A `Layout` is a value like others: lists, records, cells and ports hold it, and it is the same as another
where its bits are (STATE-06). How wide a sign is, how it joins those beside it and what one sees of it only the font says
(LETTER-19, LETTER-24). The engine asks it through `Typeface` (`src/typeface.rs`), and what reads one out of a file
stands in [media/](media/README.md) with [ADR-0179](../docs/decisions/ADR-0179.md): the font of a `Font`, and Inter, which
holds where a text names none, where its file is no font or not there yet, and for each sign that it does not have
(LETTER-02 to LETTER-05); a font that was read stays when what comes later cannot be read, as every content does
(FILE-43). The command `fugator` of this folder has neither and sets every text with the font of the model, whose signs
are filled boxes. A line that ends where it would be wider than `:width` is set again as far as it goes, as its last
signs may join otherwise than with those behind them.

The curves of a picture are drawn as lines (`src/draw/flat.rs`), as many as it takes for how large one sees that sign:
what is drawn lies beside the contours of the font by an eighth of a texel at most, half of the way between two probes,
as long as no curve of it is some hundred thousand texels long. For a text that leads away from the camera it can be
half as much again at the edge of a view of 60 degrees, and more than three times as much at one of 120. A sign that
lies wholly beside what one sees has no corners, so that a long text may pass right by the camera. Where the corners of
a drawing would take more than half of the elements that the tick may still have, as in a font with thousands of them in
each sign, they lie twice as far beside the contours, and so on up to two texels; only then the tick stops at one of the
limits below.

**Animations.** `anim`, `anim-at` and `fit-anim` (`81-animation`) are curves over the time: a key is mixed from
four like a vertex, and only how far a time lies between two keys comes from the whole numbers of the times,
rounded once (ANIM-09). `anim-at` goes over the animations of all lanes at once and looks through the pieces
of each from the front, because the first one that holds the time is the one (ANIM-08).

**Rasters in blocks.** From 256 texels on the CPU computes a raster from its kernel ("On the GPU"): 256
texels are a block, each step goes over a whole block at once, and the blocks go to as many threads as the
computer computes at a time (`src/compute/blocks/`, `Blocks` in `src/kernel.rs`). A small raster it computes
without one, node by node like everything else. So it does wherever a delegate has no kernel, or one that
takes longer to make than the raster is worth, and where a cell in the body would get a number that is not finite:
then that way says what the cell keeps ("Numbers that are not finite"). Both ways give the same bits, on one thread
and on many. The names from outside
that a delegate reads are computed before, whether a texel needs them or not (FAIL-02). What a port gives before its
first message is computed only where a texel needs it (IF-02): the kernel is made with any value for it, and says
whether one does, whatever stands for the other ones (`Missing` in `src/compute/kernel.rs`); only then the CPU computes
it and begins the raster again. So that this shows before much is computed, the first blocks of all parts of the raster
go ahead of the rest, on all threads (`src/compute/blocks/queue.rs`).

**Islands beside each other.** Ticks of islands that begin at the same time do not read each other (ISLAND-25). So where two or
more of them took a fifth of a millisecond or longer in the tick before, each is computed on a thread of its own
(`src/session/together.rs`, `beside` of `Blocks`), on as many threads as the computer has processors for. The first tick of an
island has none before it, so nobody knows yet how long it takes, and it counts as short. The threads stay from tick to tick
(`src/session/hands.rs`). What the ticks send goes out once all are done, in the order of the names of the islands, as if one
had been computed after the other: a program gives the same bits, and it stops for the same reason. `main` stays on the thread
that has the device: no other island makes a raster yet (box `island-rasters`). An island with a `:block` stays there, too, and
computes when its turn has come: each of its ticks reads what the one before it has sent (ISLAND-22).

**Islands that take long.** In `play` the others do not wait for an island whose ticks take long (LAG-29). Once one of its
ticks has taken two milliseconds, the next sixty go on beside all others, unless the computer has only one processor
(`src/session/apart.rs`, `apart` of `Blocks`), each with a copy of the messages it reads. Once such a tick has ended, which
is noticed with the next tick of `show` or of an island, it has computed until behind the last one that has begun since:
that one did not see what it sends. So the recording holds a line `:takes` for it, and with that `run` gives the same
(LAG-34). Where only `show` has computed since, there is no such line, for `show` reads nothing of an island; there is one
all the same where something of the tick goes to a device, or where the next tick of the island was due before the last one
of `show`. The first tick of an island that takes long still holds up all others, for nobody knew that before. And these
stay with the others however long they take:

- an island with a `:block` or in the clock of samples, one that sounds, one that goes on where the program stopped
  (`:resume`), and one with more than 120 ticks a second;
- the next tick of one that has just had a tick in the same tick of `show` for which there is no line: with its line `run`
  would take that one;
- a tick with which others would go on after a standstill while this island has more to catch up with (box `lag-order`).

A swap and the end of the program wait until all of them have ended. At the end an island that was busy until then still has
its ticks that are due before it, as a rehearsal has them, but nobody waits for one that has much to catch up with: after a
tenth of a second none begins any more (`waits_at_the_end` of `Host`), and only a rehearsal has the rest.

**Pictures that take long.** `main` goes on beside the others, too, and the device with it: however long a picture takes, the
sound goes on (LAG-10). That begins once a tick of `main` has taken eight milliseconds, about a tick of `show`: nobody is late
for one that takes less. Until the next tick of `show` begins the run waits for the picture (`has_time` of `Host`), so it is to
be seen as soon as it is there. Nobody reads what `main` only shows. So a tick of it that sends nothing else and saves nothing
has computed until behind the last tick of `show`, and not until behind what the others have computed ahead of that, and the
next picture begins at once.

**A change while pictures take long.** A swap comes with a tick of `main` behind which nobody has begun one (LAG-12), and where
`main` is always behind the others there is none. So a picture that is done while another version waits ends with the tick of
`main` that is due next, and with that the version comes. Before that its first ticks are computed once for nothing, on the
thread of the pictures and with the device, while the version before plays on (`src/session/trial.rs`): only they say whether the
engine can go on with it, and on a GPU they compile its shaders. One at which it stops does not come. Where a version has passed
its trial, nobody waits for its first picture either. There is none where no tick of `main` goes on beside the others, as with
one processor, and none for a version with a microphone, for only its own ticks say what they hear. Then all wait for that
picture, and so they do for the last one before it where that sends something to a device that takes messages.

**Long loops.** A long loop outside a raster the CPU computes from a kernel, too, also where a device computes
the texels: a `fold`, an `iterate` or an `iterate-until` that can make 16 rounds or more for each lane it is
computed in is there a kernel for each lane, in 32 lanes at most (`src/compute/long.rs`). It becomes a list of small
steps that goes over one value, with jumps for its rounds and over what a value does not need (`src/compute/alone.rs`). A
shorter one goes round by round and node by node, and so does one in more lanes, which the walk computes side
by side, and one that has no kernel, such as one that keeps a list, a function or a raster from round to round
or whose delegate makes a list or a time. It is the same where the kernel would take longer than the rounds:
where the delegate is too large for so few of them, and an `iterate-until`, which can end early, counts for 128
at most; and where a late round is the first to need what a port gives before its first message. What the
paragraph before says of the bits, of what no round needs and of the engine's stops holds here, too.

**Many elements in blocks.** The CPU computes the body of a `for-each` as a kernel in the blocks of a raster, too,
with its state ("On the GPU" says how the kernel holds that), a block for 256 elements (`src/compute/pooled.rs`).
It does so where a `for-each` has 1024 elements or more for each lane around it, its body has a kernel, and the
kernel is worth it for so many elements (`src/compute/habit.rs`); with state, where it is computed in four lanes at
most, since each has a kernel of its own. A body that acts, that gives a text or a list, or that holds a `for-each`
with state has none, and over events the walk computes it. So it does in a tick in which a value from outside lacks that
the kernel reads: only some elements may need it (FAIL-02). While another version of the program may come, as in
`play`, what holds for state holds without it, too: the next version may bring some. The state goes back to where
the walk keeps it, so each tick can take the other way than the one before.

In two cases the walk is quicker. In a kernel nothing stands ("What stands", below). So the walk looks for two
ticks how many steps that saves, and if they are at most half of the kernel's, the blocks compute the body for 64
ticks without another look, and then twice as long each time. And where few elements of a block are in a long loop,
its rounds go over all 256. So the blocks count what they make in vain there, and give up when that is as much as
half of all the rest. Where they cannot compute a body, or where it is not worth it, they try again after 2 ticks,
then after 4 and so on up to 64. The steps they make for elements have a limit of their own for each tick, so that
the walk still has all of its own if it goes on after them. What the paragraphs before say of the bits, of what no
element needs and of the engine's stops holds here, too.

**Samples at once.** An island in the clock of samples computes 48 000 ticks a second, say. So its body becomes a
kernel, as that of a `for-each` does for one element with state, and a list of small steps made from it goes from
sample to sample to the end of the block, with all its numbers in one row (`src/compute/samples.rs`). What the cells
hold comes in at the first sample and goes back to them behind the last, so each block can take the other way than
the one before. A number that a port gives comes in anew where a message arrives, and what a microphone or a file gives
for each sample; where a port gives something else, or another file comes in, a kernel is made for it. The walk computes
the first tick of such an island, a sample that reads an event, one in which a number that is not finite would go to a
cell that takes none or out of the island, and all samples of a body that has no kernel: one with the `wall-clock` in it,
one whose loops make more than four million steps, one that reads an output of its own, one with a `smooth` or an
`(audio q :on e)` or the like in an `every-when`, one with a list of more than 64 elements or of something else than
numbers, times, records and lists of these, or one beside voices. Where no kernel can be made, the engine tries again
after 2 blocks, then after 4 and so on up to 64. What the paragraphs before say of the bits holds here, too.

In such a kernel a list is written out, each element by itself, and so is each body of a `for-each`: each voice has its
state in the same row (`src/compute/unrolled.rs`). How many elements there are, which of them a `filter` keeps and which
keys they have is what the numbers say when the kernel is made. The first sample in which it is something else, such as
one in which a voice comes, goes or changes its place, computes the walk, and then a kernel is made for the elements
there are now. To make a kernel takes about as long as the walk needs for 16 samples and more, by how large it is. Where
a kernel ends before that many samples, the walk computes as many before the next one, then twice as many and so on, up
to eight times as many; so a cloud of grains in which one comes every few samples takes little longer than by the walk.

To the kernel of a texel a time is the same in all of them; here it is another one in each sample. A number of a kernel
has 32 bits, so such a `ShowTime` is four of them and a `Duration` two, and `+`, `-`, `<`, `seconds`, `cycle` and the rest
are steps over these words (`src/compute/in_words.rs`). An `(audio q t)`, such as a grain reads it, stands between
two steps: once the words of `t` are there, the source is read at that time.

**A tick at once.** What a tick of `main` or of any other island computes of numbers, `Bool`, records of them and
lists of at most 64 of these becomes such a list of small steps, too, with the calls, the short loops and the cells in
it (`src/compute/ahead.rs`). It is made in the second tick, and before the walk begins, each later tick goes over it
once; the walk then finds the values and goes on with all that is no part of it, such as pictures, long lists, texts
and effects. What the cells hold stays in the row from tick to tick and goes back to them only when something asks for
it: a tick by the walk, a swap, what is kept for a restart. What stands ("What stands", below) is part of it only
where computing it anew takes at most two thousand steps, for all of them together sixteen thousand; the others the
walk looks at. The row holds for as long as the lists have the same lengths and the ports give values of the same
kind. Where something is different, the walk computes the tick, and after a few such ticks a new list is made, a long
one later than a short one. How long a tick is it reads again wherever that is another length than before: on a screen
with 59.94 pictures a second no two need to have the same length, and one behind a gap has a longer one. So `tick-dt` is
two words there, as in a sample, the numbers that come of the time alone are computed before the steps, and so is how
far a `smooth` goes. What an `every-when` adds up for its next run the list counts in ticks, also for one in the body of
another; the sums are noted beside the row wherever the length changes. Where more than eight lie in one another, the walk
computes that expression, and of an island in the clock of samples all of it. A longer list takes longer to make, all of it in one tick: about ten times as long as a tick of the
walk. A program that is larger than one list has one all the same: it holds as many expressions as it has room for, or
parts of a large one, and the walk computes the others. To find out which takes a few tries that together look at a
bounded number of parts: some tenths of a second, and about one second where every bound is reached.

As a longer list takes longer to make, bodies of elements, which the walk goes through once for all of them, are part of
it only as far as all that is written out for them, with the operators that they call, stays in bounds of the size of
the program, and as little is written out in vain; the elements of a list in the elements of another are mostly the
walk's. Where a body has none, or a number that is not finite would go to a cell, the engine tries again later, after
more and more ticks. These steps do not count for the limits of a tick; the list has limits of its own, also for the
rounds of its loops, and what goes beyond them the walk computes. Both ways give the same bits, and `Blocks::ahead` in
`src/kernel.rs` turns it off, so that the two can be compared. The ticks that a start computes once more ("What goes on
after a restart") go by the walk alone: to make such a list asks for more than they asked for then.

**Little beside the arithmetic.** Under few lanes most of the time of the walk goes into what lies around a value, not into
the value. A literal it reads from the text once. A name, a cell and an argument give their column on without a copy, and
nodes under the same lanes share these. What an instance computed in serves the next tick as memory (`Frames` in
`src/compute/instances.rs`).

**Memory that serves the next tick.** The numbers and bits of a column lie in a `Row` (`src/row.rs`), a column for
each field of a record. A single one, as most of a program has outside its lists, lies in the column itself. The system gives memory page by page, each of them cleared, and with long lists and
pictures that took up to 40 % of a tick. So the memory of a row of 1024 values or more stays when the row goes, for
the next one of about this length. After eight ticks of `main` in which none takes it, it goes back, and what the
system has to give anew sends as much back at once: all long rows, with what is left of them, hold no more than long
rows once held together. A sum combines first what lies close together, in the order of its tree (COLL-52), and
makes no row for each level of it.

**What stands.** What has not changed the engine does not compute again (`71-incremental`, `src/compute/stands.rs`). While
it computes an expression that is not small, it writes down what that reads outside of itself: names, cells,
ports, also in the functions that it calls. In the next tick it looks at these in the same order, and if each is
bit for bit what it was, the old value stands and no part of the expression is visited; a raster stays where it
lies, on a device, too. A swap that changes its size asks whether it is the one that lay in the cell then (SWAP-64), and
what stands is none, as another one would have been computed; so a cell notes at each raster in which tick one first held
it. Which expressions can stand says the text (`src/scope/stay.rs`): none that has state, acts, or asks
for the time or a random number. Each call of an operator, each branch and each element of a `for-each` has its
own (INCR-19), in the rounds of a loop and in the calls that an operator makes of itself there is none (INCR-21).
What was found changed four times in a row is computed without a look for 4 to 32 ticks, as that costs time,
too. An expression that has no value, or in which something lacks one, does not stand, so it is computed in each tick
as long as that is so. A `for-each` with state whose keys are those of the tick before does not look for the lanes of its elements
(`src/compute/each.rs`). A swap begins with nothing that stands: that it stays over one (INCR-40) is not built. While
another version of the program may come, nothing stands over a `reset-when` either. All of this changes no value, only
how often the engine computes it, and no limit comes earlier: the elements of a `for-each` without state have as many
lanes as there are, and what it takes to compare counts for none.

## On the GPU

With `fugator::run_on` a device computes the texels in the place of the CPU, and the body of a
`for-each` over a pool on the GPU, and all else stays on the CPU, the size of a raster included. For
that a delegate, a lifted operator, a `select`, the body of a lifted `defop` and that of such a
`for-each` become a kernel each (`src/kernel.rs`): a flat list of steps, the same for every
texel, with the calls written out and both branches of each `if` written down. A step gives a number
or a `Bool`: a record, a value of an enum, a vector or a colour is the steps of its parts, a `match` an `if`
for each branch, and so an `xfade`, which has no `:time` there (FADE-17), a keyword a number, and what
a `sample` mixes one step for each texel and each operation, so that the comparison with the CPU sees
every number on the way. A loop is a loop of the kernel, and no list in the body lies in memory: each
round computes the element that it comes to (`src/compute/loops.rs`). Values from outside, aggregates
among them, are computed before and given to the kernel, and so are the lists, the pools and the
rasters that it reads or is lifted over (GPU-11, GPU-13), the length of a list, the case of a value of
an enum with what stands for the payloads of the others, and what comes of a time. All texels are of one
tick, so what they read of a port, a Control or a trigger and how many events there are come from outside
as well (`src/compute/port.rs`), and so does what a `random` mixes before its salts: the seed, the call
site and the tick (RAND-04). A reader that no texel needs has read nothing: a start value in it stops
nothing there and is written down nowhere. So the kernel says as well of each reader in a branch whether
any texel needs it, once for all of them, and where one reads a start value, it needs what was computed
on the way to that too. The kernel stays the same from tick to tick while the program does, also when
the first message comes to a port. Three things make another one, which a device has to compile: a `prev`
in the delegate, which gives its start value in the first tick (PREV-06), and as long as a part of what the cell holds was
never finite (FINITE-13); a keyword that comes in and
does not stand in the text, where the kernel mixes keywords into a `hash`, as it holds their texts; and
at a time that a loop chooses, that two of those it chooses between become equal or cease to be.

To make a kernel takes the CPU longer than to compute what comes from outside, so on a device that of a delegate
stays, and so does that of an operator over whole rasters, one of the library or a `defop`, which gets its arguments
from outside (`src/compute/kept.rs`). In the next tick the engine asks again only for what comes from outside. Where
all of it has the form of before, it takes the kernel with the new values, and it makes another one where it has to:
where a `prev` has its start value no more, where a function comes from another place in the program, or where a loop
goes through a list of another length, as that says how many steps a texel makes at most. Up to eight stay for one of
them; what a loop needs beside them is made anew each time. A kernel for which the engine has asked for more than that
is made anew in each tick, such as for a state of a cue, for the picture of a film at a time that the program
computes, for a `cycle` whose length is no constant in the body, for a `control` with a start value that moves, or for
a `hash` of keywords once one has come in that does not stand in the text. So are those of the elements of a pool, of
a drawing, of a mean of several rasters, of the noise and of what `random` and `hash` make of a whole raster, and of a
`mix` or `smooth` that the program itself says for its type. No value hangs on it, nor what stands. A build with debug
assertions, as the tests are, makes each of them anew all the same and stops where the two differ or note something
else for what may stand.

A device may keep the texels of a raster where it computed them (`Device::keep`). Then a column holds what the
device gave for them (`There` in `src/kernel.rs`) in the place of numbers, and so does a cell or a record, and
the next kernel gets just that, in this tick or in a later one. So one raster is never taken for another by
where it lies. The CPU asks for the texels once it needs them, all of that raster together and only once: for
the value of `main`, for what is sent or an event carries, and in the body of a `for-each` for each element
that it computes itself. Of a raster over which it needs an aggregate, and for a `texel` or a `sample` outside
a GPU body, the device computes that (`src/compute/gathered.rs`), so also for a `readback` of one. `sum` and
`mean` add neighbours in pairs, step by step (COLL-52): in one pass each lane takes sixteen texels that lie
side by side, which is four of these steps, the next pass goes on with what they gave, and the last 256 at
most come to the CPU, which takes the steps that are left. The other aggregates go the same way. A place that
is read becomes a lane of a small kernel. From the ninth read of one raster on, in this tick or a later one,
with more than 256 places at once or with places in several rasters, all its texels come instead, and so they
do from a raster of fewer than 65,536, where a pass costs more than it saves.

For such a value in one lane the CPU does not ask at once (`src/compute/late.rs`): it notes what is to be
computed of it, also by operators, an `if`, a field of a vector or a call. Once an expression needs the number,
the CPU asks for all that has not come yet in one go, and waits. What only a cell or a `readback` holds comes
when the tick ends, where the CPU waits for the device anyway. So a picture that depends on its own brightness
of the tick before makes nobody wait (GPU-53). The number is needed at once in several lanes, as for the
elements of a `for-each`, in the body of a `reset-when` or an `every-when`, in a record or a list, of texels
of an `enum`, and where a `prev` looks back at its name (FINITE-16).

A picture of a file or a camera that only a `texel` or a `sample` reads the CPU reads itself, as it
has it. What nobody reads stays there and is gone with its last reader. Whether one of them is not finite the
device says at once (`There::beyond`), so a cell asks for no texel to know that it takes all.
What the body of a `for-each` over a pool gives comes back at once, since the CPU keeps the elements.

The elements of a pool are the texels of a raster of one row, one for each filled place, and what the
binders and `:index` give lies in rasters from outside. The body may have state (GPU-63), and that lies
in the cells of the CPU (`src/compute/pooled.rs`). The kernel gets what the cells of each element hold
and whether they hold something, and gives several values for each element: that of the body, and what
the CPU writes down for it, such as what the cells hold from then on, where a `reset-when` took state
away, which branches ran and where an `every-when` was due. The CPU writes that down only where it
computes the form for the element, which it does not in a branch that the element does not take or for a
name that nothing reads, and in a `fn` it writes nothing down (FN-02). The kernel computes everything,
and says of each such form whether the element needs it (`Note` in `src/kernel.rs`). So an element that
comes or goes makes no other kernel, a swap finds the state as on the CPU, and the device keeps nothing
between two ticks. `:init`, `append`, `filter` and the aggregates over a pool are no GPU bodies
(GPU-05), so the CPU computes them.

Nothing falls back to the CPU in silence (GPU-09). With a device the engine stops where
without one it computes. Such a reason stands in `conformance/device.txt` once a compared program
needs it:

- for `GPU body without a kernel` (#564) at a time that a texel, a round or an element computes, as in
  `(seconds (seconds p.uv.x))`, reads from a list of times or gets from `tick-dt` in an `every-when` in the
  body, since a kernel computes with `Int` and `Float` only; at a film of which each texel, round or element asks
  for another time, or a folder with too many pictures of which each asks for another one ("Pictures, films and
  sound" below), and at a source on a raster of the size of reference where nobody gave one; at a raster that an
  element of a pool keeps from tick to tick, as in `(prev r img)`, and at a raster or a time that it keeps in an
  `every-when` or in the payload of a case under an `xfade` with a `:time`; at a list or a function as the value so
  far of a loop; at `first`,
  `last`, `remove-where`, `update-where`, `flatten`, `take`, `take-last`, `drop-last`, `find` and `find-last`;
  at a `project` with a `:camera`;
  at an `at` in a list that the body computes, as in `(at (for-each [x xs] (* x p.uv.x)) 0)`;
  at two lists with gaps, which a `filter` in the body leaves, beside each other, and at `:wrap` where a later
  list has gaps;
  at a list in a cell with a part that was never finite, where the start value beside it is computed in the body or one
  of the two comes of a pool; where a swap gives a raster in a cell another size, at a `prev` of which the model does not
  know in which size it reads, as the text did not show how large the start value was, or a record holds the raster, also
  where no texel comes to it, and at a start value that has a list or a case in which a raster can lie;
  in the body of a `for-each` over a pool at a `changed?` over a time or a list from outside, and at a swap
  that asks more of a second `for-each` than whether it had elements: where its body has an `if`, to which
  branches they came, and where the pool goes over to the CPU, which ones they were; and at a reading with an
  `:edge` or a `:filter` that no text names, also where no texel is read;
- for `larger kernels than the engine counts`, a limit of the engine, at more than 4096 steps or bodies
  of calls, at more than 32 loops in one another, where there can be more than 32 rasters or times
  that a loop chooses between, each round counted as if every texel came to it, at values from outside
  whose types have too many parts, and where a texel makes more than 4 194 304 steps, those of a loop
  once for each round, as no one can stop a GPU that computes (a loop that the CPU computes has no such limit: it
  counts the steps of the tick while it makes them);
- for `more steps than the engine counts` where all texels of a tick together can make more than
  68 719 476 736 of these steps. That is more than a tick has on the CPU, which therefore stops at
  programs that a device computes, also for `more elements than the engine counts`; what compares them
  is the same kernel over fewer texels;
- for `larger sizes than the engine counts` also at a raster that the device does not take, and where
  it takes each raster that one kernel gets, but not all those together that have to lie in one buffer
  (`gpu/README.md`);
- for `lost GPU` where the device goes while it computes or before the CPU has the texels that it needs, as
  after a crash of its driver, or where it has no memory left: nothing moves to the CPU in its place
  (GPU-09);
- for any reason to stop, such as `signatures`, in what a name from outside or the `:init` of
  a port in the head of an island stands for that only a branch reads which no element of a pool
  takes, or the body of a loop over nothing: nobody knows that before the kernel has run. A `fn` over texels
  needs its names from outside in any case, as they count like arguments (FAIL-02). So also where the
  call site of a `random` in a branch that no texel and no element takes has no name that is known, for
  `call-sites`.

## Where it stops

A program that is not computed has an error, or the engine names a reason to stop, with the findings
it is sure of. A reason is one of four things: a part that the engine lacks, a place where the model says
something else than a rule, a place where nobody knows the answer yet, or a limit of the engine.

The program goes through these steps, and the first reason that comes up counts:

1. A block with a line that begins as `;; ===` and is not written as ADR-0076 says stops before
   reading, for `no line between versions`. From here on each version is taken for itself.
2. A text that cannot be read gets `E-READ-01` where the first error becomes certain (`10-reading`).
3. A module behind the first `;; ---` without a `(module …)` stops for `module without a name`: there the model cannot run
   the block either.
4. A leaf that begins, maybe after a minus sign, with a character that Unicode 14.0 does not know or
   that cannot be seen stops it for `unicode`: the model does not know there whether it is a digit
   (box `unicode` of `10-reading`), as it asks the tables of its Python, and Python 3.11 has those
   of Unicode 14.0. Every other leaf the engine tells apart by a table of its own, made from the
   newest Unicode (READ-13, READ-15, READ-22). While it computes, a text can stop it for the same
   reason ("What nobody knows yet").
5. The walk over the program (`src/scope/`) stops at the first node in the order of the text whose part
   the engine lacks. A `cond`, a `hold-when` and a `prev` with `:reset` it writes out as the forms they stand for
   (COND-04, REWRITE-02, REWRITE-03, PREV-15), and walks again over what comes of it.
6. The checker gives the findings. Beside a form that is written wrong it goes on (FIND-02), and what
   comes out of one is a hole, as what nobody knows is one: a bracket without a name at its head, a
   field path with no name before its first point, a `_` where an expression stands, and a name that
   nothing binds (ADR-0010, FIND-03, FIND-12; `src/scope/unknown.rs`). A hole has a type that fits every
   place and fixes none (TYPE-06, TYPE-07); beside others in a list or a map it has theirs (TYPE-34). A `_` where a
   call wants something written in the text, such as the `n` of an `every`, is no error either (HOLE-05).
7. Without an error a program with something that nobody knows has no value (ADR-0010). It stops for
   `call without a name`, `field path without a name` or `unknown name`, by the first one in the order of the
   text, for `holes` at a `_` in a declaration, and for `native operator` at the name of one that a `defnative`
   declares, whether something calls it or not. Every other one is computed, and beside a `_` in an expression what
   does not need it (HOLE-01).
8. Without an error a recording with a line that ADR-0091 does not allow in a script, or in a block of several versions with
   one that says more than how the computer keeps up, stops for `no line of a script`: there the model cannot run the block
   either.
9. What is unfinished in a program, `fugator::unfinished` lists beside the findings, also where one of them is an error
   (HOLE-02): each hole with what its place expects, and each `match` and `xfade` with the cases that it has no branch
   for (MATCH-06, FADE-12). For this list the checker looks once more (`src/check/listed.rs`): a hole has then the type
   that its place expects, as a `raise` does. Of a part of a declaration that is no expression, such as the number behind
   `:port`, it says only that, as no rule gives it a type. Where it cannot say what a hole expects, it says why.

### Parts that it lacks, and faults of the model

Every reason at which the model gives values or reports an error among the programs compared stands in
[conformance/stops.txt](conformance/stops.txt) with the issue that brings its part or repairs the model;
a line no compared program needs would fail the comparison (ADR-0054 sentence 7). The reasons are:

- `what a compared value holds` (#694): in a body on the GPU, a `changed?` or a `debounce` over a value in which one of
  the GPU can lie, where the text does not show that all of it is made in the body, as at `(with r :g x)` with `r` from
  outside. The body reads a single value of the GPU as its number (GPU-79), and only one that lies in a value from
  outside is one of the GPU still, which it does not compare (STATE-41);
- `side of a pool beside a hole` (#1053): a number that is counted over a pool on the GPU, where a hole behind the `:domain`
  of another pool leaves open which of the two comes there (GPU-03, GPU-61);
- `hint for a swap` (#1281): one or two `Moved` that bring different values to one name which one expression had in the same
  tick, in two elements of a `for-each` or two calls of an operator. Neither stands further back than the other (SWAP-72);
- `fault of the model` (#796): the model says something else than a rule. The issue names the faults, each with the
  issue that says at which programs, and the comments in the code name each place; the largest groups are in
  `src/compute/swap/mod.rs` and `src/check/`. So it is
  - at a swap that brings back a port with another type which was gone, or takes over the cell of a `for-each` or an
    `every-when` whose value the model finds by its content where the rules do not; where a `fn` that a call hands on has only
    got a name in the new version, which the model takes for a change of it (EVERY-20, EVERY-25, #1332;
    `src/compute/swap/called.rs` follows it as the rules say); where the body of an `every-when` calls an operator more than
    once and a hint names something in it for one of these calls only: the model compares the first call alone, so the engine stops where
    only another one differs (SWAP-46, #1332); where a hint through one element would lose a value without a word (SWAP-51,
    #1286); where, without `confirm`, fewer calls stand in a `fn` of an operator with a branch and an `(entered?)`
    (FN-02, SWAP-34, #940); and where several copies of an operator wander, not each of them can be each of the new ones,
    and that as many as can go on does not say which do: the model lets the alphabet decide it (SWAP-04, SWAP-71, #1332);
  - where two branches of an `xfade` run together that have no mean and that only a hole beside them keeps from being an
    error (FADE-20, #940);
  - where a type parameter has the name of a type (TYPE-08), a method or a pattern the word of a definition (REC-16,
    MATCH-02), where a step of a `sequence` counts as a branch (ISLAND-37), and at a `cond` where what the model reads
    otherwise gives other findings: the engine checks the program once more as the model reads it. Behind a word in a `cond`
    that is written wrong it reads what stands in the call and not the call (FIND-09). In the condition of a later case it
    lets the conditions before that one decide on the rate of an `(entered?)` that a `defop` reads, once it has come to a
    call of that `defop` in another context (INCR-38). And at a swap from the `if` in each other to a `cond` it takes the
    body of an `every-when` for one that has nothing left to see where it has seen the last entry of only one of the two,
    such an `if` or what is around the `cond` (COND-07, ENTER-08; all #752);
  - where a hole leaves open on which side a value lies, and the model finds an error that is one on this side alone
    (FIND-17); where a name is used with two types on the top level and a body that nobody calls fixed the first (GPU-82);
    in the body of a `for-each` that computes on the GPU, or may, and that the model takes for one on the CPU: the name of
    the pool is wrong itself and stands behind a `do` or another form (TYPE-36), a `fn` gives the pool that it gets and that
    is not known in time (GPU-05, GPU-79), or nobody knows yet what comes there or on which side it lies, also where the
    model takes it for a list because of a hole, and where the program makes pools on both sides (FIND-17); where such a body
    sends something and a hole of the program keeps the model from finding that (GPU-36); and where something calls from
    outside a circle that goes through a form on the GPU, or one that an operator closes only through the default of a
    parameter and that is called by the name of a value, as the model takes both for small (INCR-15, INCR-18; all #1332);
  - where beside an error a call that is not known to fit hands on a function that holds itself, and the model takes more
    functions for some that a body on the GPU calls (GPU-41, #1332);
  - where a type holds itself through one of two cases that have one name (TYPE-11), a word names an island and a definition
    of a module that this one does not see (MOD-23), the program defines the word with which a declaration begins (DEFOP-08,
    MOD-30), an output of an island is called like an island that every program has (PORT-36), a Control is read beside an
    island called `show` (PORT-26), a finding stands at a name in a start value that a `:reset` repeats (PREV-15), or an own
    sign takes a type whose name ends with a `/` (MOD-24; all #1332);
  - where a function would heal a hole and its parameters need different types, for the model tries one type for all of them
    (TYPE-35).

In the list of what is unfinished the engine stops for these reasons only at what it does not know: a program with such a
part has no list, and one with a fault of the model at a hole says that at this hole.

Some reasons have no line, although beyond the compared programs the engine meets them where the model gives a
verdict: `no line of a script`, where the model never comes to the script; `unicode`, where a newer Python
than 3.11 runs the model, which needs no issue as long as `.github/workflows/engine.yml` judges with 3.11, and
at a letter of the scripts of India and its neighbours in the pattern of a `format-time`, where the engine
does not tell letters from marks (TIME-46, #745); and the limits of the engine, below. And `what goes out hangs
on something unfinished` is no part that is missing: outside of `develop` the engine has to say so ("In which mode").

### What nobody knows yet

At the other reasons the model is not determined either. They have the names of the boxes `[!missing]` in the
chapters of `docs/spec/`, or the number of an open question:

| Reason | Chapter |
| --- | --- |
| `library`, `signatures`, `holes` | `20-expressions` |
| `function-inside` | `50-fn` |
| `options`, `instances` | `52-defop` |
| `journal`, `hang`, `phase`, `cluster`, `offline`, `time-values` | `60-islands` |
| `builtin-targets`, `emit-hint`, `effect-purity` | `62-effects` |
| `fn-flow`, `show-engine` | `63-transitions` |
| `pool-domains` | `64-collections` |
| `island-rasters`, `raster-signatures`, `output-size` | `67-rasters` |
| `gpu-state`, `structure`, `shapes`, `offsets` | `69-swap` |
| `small-instances`, `gpu-work`, `rates` | `71-incremental` |
| `wall-clock` | `74-time` |
| `unicode` | `10-reading`, `74-time`, `82-text` |
| `event-ids`, `salt-reads` | `75-identity` |
| `device-entries`, `fallback`, `output-status`, `sound-types`, `camera-fill` | `86-devices` |

What `upper`, `lower`, `trim` and the names over grapheme clusters do hangs on the version of Unicode
(TEXT-31), and with `trim` what `parse-int` and `parse-float` pass over beside a number. The model asks its
Python and stops for `unicode` where two versions could differ, or where it does not have the rules: at a
character that Unicode 14.0 does not know, for `upper` at eight letters that got a capital later, and for a
cluster at Hangul in parts, at scripts such as those of India and at a joiner between two characters beyond
ASCII that are not both pictures it knows. The engine has the newest Unicode, from the standard library of its
Rust and from its own tables, and stops at the same places (ADR-0054 sentence 4).

Five reasons have a name of their own here: `hint for a swap`, at a `Keep`, a `Moved` for a whole island or one for a step
of a sequence, where the model stops for `hints`; `a program of several versions is only rehearsed`, where such a one is to
play; `type at a port`, where a value comes to a reader that expects another type, or where nobody knows which
one the reader expects, and the model stops for `signatures` or `shapes`; and `a restart while the computer stands
still` or `while a tick computes`, which a script cannot say (LAG-27, LAG-34) and the model refuses as well.

### Limits of the engine

A short program can ask for more than any computer does, so there are limits (ADR-0053 sentence 5):

| Reason | Where |
| --- | --- |
| `more instances than the engine counts` | more than 4096 instances of calls in a tick, or 4 194 304 places in their columns |
| `more elements than the engine counts` | the lists and pools of a tick, and what a drawing holds on the way, such as the corners of the letters that one sees, get more than 16 777 216 elements together, or the value of `main` holds as many once it is written out, texts counted by their bytes; what `str`, `format`, `split` and the others that make a text read counts as well, an `Int` as 12 bytes and a `Float` as 49, and so do the texts that an `Id` or an event holds |
| `larger values than the engine counts` | a value made of more than 65 536 plain ones, or with values in one another more than 512 deep; a tick that makes or compares values of more than 4 194 304 parts together |
| `more steps than the engine counts` | more than 4 294 967 296 steps in a tick |
| `larger sizes than the engine counts` | a size of reference with a side beyond 2^24, times a `Float`, a raster of more than 33 554 432 texels, or rasters of more than 134 217 728 in a tick, where one with more than the four numbers of a colour counts for as many as they fill |
| `more messages than the engine keeps` | more than 1 048 576 messages on their way, or messages that hold more than 4 194 304 plain values together; twelve numbers of a picture count as one |
| `more events than an Int counts`, `later events than the engine counts`, `longer times than the engine counts`, `faster clocks than the engine counts` | numbers of events, offsets, times and clocks beyond what the engine holds, and a line that says that the computer stands still, or that a tick computes, until more than 420 days of the show |
| `a slower display than the engine counts` | a `:rate`, or a line that says what a screen shows, of less than one picture in some four hours |
| `larger types than the engine counts` | types that hold one another more than 64 deep, one that the text writes in a signature, a field or a case more than 8 deep, or the type of a cell that a swap compares more than 16 deep or of more than 256 parts; one of more than 16 deep where a value is shown, sent or compared that holds one of the GPU, or of more than 4096 characters where a hole expects it; more steps through the types of a program than 16 777 216 |
| `names with two definitions in a large program` | something else is wrong beside such names, and the programs in which each of these definitions is the only one of its name have more than 1 048 576 nodes together (TYPE-36); what it finds on the names it says all the same |
| `more findings than the engine counts` | more than 10 000 findings on state (PURE-09) or bodies that the GPU bodies reach (GPU-25), more than 65 536 calls to follow to the types with which methods are called (IFACE-11), or more than 200 methods each in the body of the one before (INCR-18) |
| `rewrites that write too much` | what `prev … :reset` and `hold-when` stand for, and the `fn` of each clip beside each form that reads its track, have 1 048 576 nodes more than the text: a start value stands twice behind `:reset`, and doubles with each one in the start value of another |
| `more calls than the hints follow` | the hints of `reset-when` and `every-when` go through more than 67 108 864 nodes, or an island leads to a native operator on more than 65 536 ways (NATIVE-33); what computes for each element has more than 4 194 304 expressions to look at; the seconds of the show, or what is multiplied by them, or what a `prev` gives on its way back to what it looks back at, reach more than 4 194 304 places, where each counts once more for each call that leads into its body (STATE-52, STATE-57), or 16 777 216 names and calls stand behind what they are multiplied by; the sizes of rasters that are lifted together have more than 65 536 parts and ways of calls, with what the calls give in place of each parameter, or lie behind more than 1000 names and calls, one behind the other; or, beside a hole, a function is reached on more ways of calls than there are functions and 4096 beyond, or the start values of `prev` have more than 4 194 304 parts to compare |
| `a function that is handed on further than the engine follows` | a swap with an `every-when` in a program whose functions go to forms and operators that call them: more than 200 operators that hand one on, more than 4096 expressions to look at for one, or 4 194 304 for all of them (EVERY-25) |
| `a Seq that a function passes on` | following the values of a program to where a `Seq` arrives (COLL-69) takes too long |
| `more ways to compare two versions than the engine tries`, `more ways to a pool than the engine follows` | a swap between two versions with too many ways to pair them |
| `more definitions of one text than the engine counts` | a swap between two versions with more than 16 384 pairs of definitions that have one text and may have wandered (SWAP-70) |
| `a larger film or picture than the engine counts` | a side, a rate, a duration or the number of a picture beyond what the engine holds, also one that a line of a script names |
| `more lines than the engine counts` | a text with more lines than 32 bits count |

To look at an element or at a byte of a text is a step, and at one of a text whose clusters are counted 16;
to compare a number with that of the tick before takes four and a list 16 more, once for what several lists
share that lie alike in both ticks; an expression takes one for each of its lanes and 256 more, and where
it reads a name from outside a function or a `for-each`, some for each of them around it; an instance takes
1024 and 16 for each expression in it. So a tick that goes on to this limit takes some seconds and not
hours, whatever it computes; on a computer with a single thread it can be half a minute. Each step of a
delegate counts for each texel. What the CPU computes in blocks counts apart: a tick has 17 179 869 184
steps of a kernel there, each for one texel and 16 more for a whole block, and what goes beyond them it
computes without blocks, so a large raster with a long delegate can reach the limit. Where a loop can make so
many rounds that its raster may go beyond them, the blocks try it for 268 435 456 steps: it may have no end, and
a change of the program waits for the stop. The rounds of a loop that is a kernel count there, each step of them
at least 64 times, with the making of the kernel, and not among the elements.

## The files

```
Cargo.toml            the workspace: the engine and its comparison; no crate from outside this
                      repository (ADR-0059 sentence 2), and the build fails at `unsafe` (sentence 3)
Cargo.lock
rust-toolchain.toml   the Rust the engine is built and checked with
spec-commit           the commit of main whose model judges the engine (ADR-0054 sentence 8)
src/lib.rs            fugator::run(program, recording): what the engine says to a program, run_on with
                      a device beside them, and run_each, which gives every tick as soon as it is
                      computed
src/read.rs           the reader: from the text a tree of leaves and brackets, each with its
                      line and place, and the counters of its size and depth (ADR-0053 sentence 5);
                      src/read/rewrite.rs writes out what a rewrite stands for
src/read/cond.rs      how a `cond` is written, part by part
src/read/write.rs     a tree written out anew, where some of its brackets stand for others: rewrites
                      and pairs that are taken apart
src/leaf.rs           what a leaf is, by its text
src/unicode/          which characters are digits, which ones the model knows, where a grapheme cluster
                      ends, and in `normal/` a text in the form NFC (DEVICE-61): the tables, what makes
                      them, and the licence of Unicode for them
src/read/apart.rs     a vector of two names that takes a pair apart, as the names that it stands for
src/block.rs          the lines of a block that say how it is taken: ;; ===, ;; --- and ;; @
src/bare.rs           what the bare name of an operator of the library stands for; src/read/bare.rs writes it out
src/module.rs         several modules as one program: which belong to it, and what each name means
src/part.rs           the reasons to stop: the part a program needs next
src/scope/            the expressions of a program: what each node is, what each name means, where
                      the state is, and the findings that need no types
src/hints.rs          the hints of reset-when and every-when (RESET-05, EVERY-15) and of what
                      a fn reads elsewhere (FN-17)
src/calls.rs          the two hints of reset-when and every-when where a body reaches into calls
src/sign.rs           own signs: which `defop` a call of `+`, `-`, `*` or `/` means
src/op.rs             the eight operators and how many arguments each takes
src/collection.rs     the operations over collections and what each takes
src/library.rs        the names of the library over numbers, Bool, vectors and colours, and those over
                      values of any type, such as an Option, and how many arguments each takes
src/text.rs           the functions over text, the pattern of a format, and the text of a number
src/check/            the checker of types, and all findings together; in listed.rs what is unfinished, in
                      hanging.rs whether something that goes out hangs on it, and in tempo.rs where the seconds of
                      the show go (STATE-52), and what a `prev` gives (STATE-57)
src/unfinished.rs     what a program still lacks, for whoever shows it
src/exact.rs          sin, exp, pow and their like, rounded exactly
src/noise.rs          the noise at a place
src/half.rs           a number in binary16, and the colours of a raster in it
src/finite.rs         whether a value from a script or of a Control has a number that is not finite, or only such ones
src/column.rs         columns of values with their masks
src/row.rs            the numbers and bits of a column, in memory that a later one takes over
src/compute/          one tick: a column for each expression, the instances of the calls and their
                      cells; and in kernel.rs, held.rs, loops.rs, outside.rs, pooled.rs and same.rs
                      what computes on the GPU as a kernel, in samples.rs what computes a block of samples, in
                      unrolled.rs the lists there and in in_words.rs the times
src/kernel.rs         a kernel, and what a device has to do that computes one and may keep what comes of it
src/draw/             drawing as computing with numbers: the camera, triangles, curves, tubes, the probes
                      they cover, how values mix there, and fit-curve; in sheet.rs the same for a device that draws
src/drawing.rs        what a device draws, and what it has to know for that
src/typeface.rs       what a font says of a text: its measures, its pictures, and how they join
src/lettering.rs      a text that is set; in lettering/ which font has a sign, the order of the signs of a line, and
                      places that are rounded once
src/shelf.rs          values that come one after another and all stay, such as the versions of a program
src/reading.rs        which texels a `texel` or a `sample` reads, and how they are mixed
src/arithmetic.rs     Int in 32 bits, wrapping, and the way from a Float to one
src/exact.rs          `exp`, rounded from as many digits as it takes, and in exact/ the whole numbers for that
src/stateful.rs       the operators with state of the library and what each takes
src/island.rs         the clocks of the islands
src/pace.rs           what the script says of the computer: when it stands still, and what its screens show
src/refresh.rs        how many pictures a second the screens show on which the outputs are seen
src/behind.rs         which island leaves out ticks in a performance, what takes the time, and when that is told
src/asleep.rs         how long the computer has slept while a program performs
src/civil.rs          days, times of day and the points of the wall clock: how they are counted, what a
                      text says of them, and the patterns of format-time
src/zone.rs           a time zone with the changes of its clocks, and the line of a script that names it; in zone/
                      the one of the computer, and how a program that plays follows its clock
src/session/          the run of all islands beside each other, its restarts and its swaps, also one that plays
src/stored.rs         what a program declares as Stored, and what each holds in a run
src/kept.rs           what each holds from one run to the next: the text of its files, and what a program makes of it
src/port.rs           the outputs, their messages and what a tick reads of them
src/carried.rs        which values a port carries
src/source.rs         Controls, triggers, devices and the script: what `show` sends
src/desk.rs           presets, cues and what the keys of a desk do, as a program declares them; and in
                      desk/run.rs what they do in a run
src/device.rs         the kinds of device, what a declaration of one says, and what `output` gives something to
src/osc.rs            messages of OSC, out of a packet and into one
src/message.rs        a message, or a line of words, as the lines of a script that deliver it
src/dmx.rs            light as sACN and as Art-Net, and when a packet of it is due
src/native.rs         what a `defnative` says of its code; src/read/native.rs writes it out as a `defop`
src/fallback.rs       the chain behind a `:fallback`, and which of its steps holds
src/light.rs          where the lamps of a program stand, at each time of `show`, and what they fall back to
src/lighting.rs       the light goes on while the program does not compute
src/last.rs           a process beside `play` that sends the last light where the engine is broken off
src/wall.rs           what the output for a picture shows, with what it falls back to and how it fades there
src/mode.rs           the mode in which a program performs
src/named.rs          which devices of a computer a program means behind `:device`
src/network.rs        the devices that a program opens on the network and at a serial port while it plays
src/serial/           a serial port: lines of text come in and go out; how each system opens one
src/beside.rs         the devices of one kind that are open beside a program, and when each is tried again
src/midi.rs           what is played on a `MidiIn`, what the controls of a desk say, and what a `MidiOut` plays
src/camera.rs         the pictures of a `Camera`
src/ndi.rs            the pictures that come in and go out over NDI
src/inlet.rs          what happens at a window waits here for the program that performs
src/keys.rs           what a `Keyboard` hears of the keys of a window
src/touch.rs          what a `Touch` hears of the fingers on its picture
src/pen.rs            what the mouse draws, as pieces of the strokes of a `Pen`
src/nodes.rs          who in the network answers that it takes light as Art-Net
src/effect.rs, src/time.rs, src/identity.rs
                      what the three folders share of effects, of times and of ids and `random`
src/shown.rs          a value and an effect as text, as the model shows them
src/lexed.rs          the text in pieces of a colour, also where nobody can read it, and which brackets belong together
src/bytes.rs          values as bytes, for what an island leaves to the next start; `column/bytes.rs` and
                      `compute/bytes.rs` have the columns and the cells, `session/left.rs` puts it together
src/project.rs        a program out of several files, and in which of them a line of it stands
src/picture.rs        a value as a picture, and that as a PNG
src/learn.rs          which control of a MIDI device someone turns, for a window in which one says what it moves
src/versions.rs       what a program was before, beside it on the disk, and the way back
src/movable.rs        the Controls, triggers, lists of cues and keys of a program, for whoever shows them
src/play.rs           a program that runs on while values and new versions come in, and its recording
src/command.rs        what one can ask the engine for: data in, data out
src/json.rs           data as JSON
src/files.rs          what the commands read from files, also when they change, and write into them
src/content/          what stands in the file of a program: text, JSON, tables, and the lines of a `CsvLog`
src/disk/             the files of a program that plays, on the disk: reads, watches and writes them
src/medium.rs         what stands in a picture, a film or a sound, and how a picture lies on a raster
src/came.rs           a picture of a file or a camera as it came, for a GPU
src/blocks.rs         a picture in blocks of four by four texels, which a GPU can unpack
src/late.rs           which pictures were not there yet when a tick read them, and what stood instead
src/sound.rs          the voices that a program gives to its outputs, from tick to tick
src/sampled.rs        the samples that islands in the clock of samples give to them, from tick to tick
src/pan.rs            how loud a sound or a sample is on the left and on the right where `pan` puts it
src/media.rs          what the engine asks for a file and for an output for sound: `media/` answers
src/audio.rs          the outputs for sound and the microphones of a program that plays
src/timecode.rs       where a show is that follows a timecode; src/timecode/ reads LTC and MIDI timecode
src/level.rs          how loud it is at a microphone in each tick of `show`
src/heard.rs          the samples of a microphone for the islands in the clock of samples
src/timeline.rs       a `Timeline` as its text writes it: tracks, loops, markers, and the times in it
src/score.rs          a score as a value: its clips in leaves, and what recording and editing change of them
src/mcp.rs, src/mcp/  the commands for a client of MCP
src/cost.rs           what the expressions of a program cost while it runs, below; `compute/costs.rs` measures it
src/sight.rs          what all see who look into a program that performs, also from another process
                      (src/sight/beside.rs), and what a client of MCP gets of it (src/sight/nodes.rs)
src/meaning.rs        what each node of a text is and what each name in it means, also of a program
                      with errors, for the tools that show or change a text
src/module/links.rs   which word of a program means which name in it, for the tools that lead from the one to the other
src/edit/             writes a gesture of the graph into the text, below; `everywhere.rs` gives a name another one in all
                      modules of a program
src/graph/            the graph of a text: its nodes and wires, where they lie by themselves or where one
                      has put them, and the page, the picture and the data of it, below
src/mapping.rs        where the surfaces of a mapping throw the picture, and their file beside the program,
                      for the window (window/README.md)
src/together/         one show on several computers: `log.rs` what the leader writes down and sends, `join.rs` how a
                      follower gets it and knows the time of the show, `wire.rs` the bytes; what the runs of both
                      ask for goes through src/command/together.rs
src/line.rs           the command line, for every program that is the engine
src/main.rs           the command fugator, below
tests/                relations every answer keeps, whatever the program (AGENTS.md rule 30); in
                      tests/shared/ programs that the tests of gpu/ use too, and `again.rs`, which does a test
                      in real time once more where the computer has stood still
benches/              how long a tick takes, as a report and no check; its programs in benches/programs/
speed/                what the engine needs for the programs of benches/programs/, counted each night (ADR-0194)
conformance/          the comparison with the model, on whole and on broken programs, and the lists of
                      reasons to stop
gpu/                  the part that computes on the GPU, a workspace of its own (ADR-0117)
window/               the part that opens a window, a workspace of its own too (ADR-0154)
media/                the part that reads pictures, films, sounds, fonts and models and plays sound, a workspace of its own as
                      well (ADR-0160); only these three have crates from outside
deny.toml             the licences those crates may carry (ADR-0083)
```

A program goes through `scope`, then `check`, then `compute` for each tick. Each of the three is a
folder: its `mod.rs` holds what the parts of the language share and the walk over the program,
which matches the head or the role of a node and calls into the file of its part:

| The part | `scope/` | `check/` | `compute/` |
| --- | --- | --- | --- |
| leaves that are values | `mod.rs` | `mod.rs` | `literal.rs` |
| the eight operators | `mod.rs` | `operators.rs` | `operators.rs` |
| the names of the library over numbers, `Bool`, vectors and colours, with those of `78-math` | `mod.rs`, `library.rs` | `operators.rs` | `library.rs`, `components.rs`, `composed.rs`, `grain.rs` |
| `lerp`, `mix`, `xfade` and `smooth` with a method of the program | `interface.rs` | `interface.rs` | `mixing.rs` |
| `Option`, `or-else` and the functions over lists | `generic.rs` | `generic.rs` | `generic.rs`, `lists.rs`, `elements.rs`, `loops.rs` |
| pairs and maps | `collections.rs`, `generic.rs` | `generic.rs`, `collections.rs` | `maps.rs`, `kernel.rs` |
| poses: `turn`, `pose`, `place`, `compose`, `invert`, `project` | `library.rs`, `record.rs` | `operators.rs` | `spatial.rs`, `composed.rs` |
| `points` and `length-of` of a curve | `generic.rs` | `generic.rs` | `generic.rs`, `vertex.rs` |
| the functions over text, `format` | `text.rs` | `text.rs` | `text.rs` |
| own signs | `sign.rs` | `signs.rs` | |
| names, field paths, `let`, `do` | `names.rs` | `names.rs` | `names.rs` |
| `if` | `branch.rs` | `state.rs` | `branch.rs` |
| `cond` | `cond.rs`, and then `read/rewrite.rs` | `state.rs` | `branch.rs` |
| `prev` | `state.rs` | `state.rs` | `state.rs` |
| `hold-when`, `prev` with `:reset` | `state.rs`, and then `read/rewrite.rs` | | |
| `reset-when`, `every-when`, `every`, `pulse-every`, `(entered?)` | `renew.rs` | `state.rs` | `renew.rs` |
| the operators with state of the library, such as `rising` and `history` | `stateful.rs` | `stateful.rs` | `stateful.rs` |
| `fn` and the calls of its value | `function.rs` | `function.rs` | `function.rs` |
| `defop`, its calls and those of a method | `defop.rs` | `function.rs` | `defop.rs` |
| lists, pools and the operations over them | `collections.rs` | `collections.rs`, `following.rs` | `collections.rs` |
| `for-each` | `each.rs` | `each.rs` | `each.rs` |
| records, enums, what builds a value of one, `with` | `record.rs` | `record.rs` | `record.rs` |
| `match` and its patterns | `matching.rs` | `matching.rs` | `matching.rs` |
| `states` and `state-time` | `states.rs` | `states.rs` | `states.rs` |
| `Timeline`, `track`, `playhead`, `passed?`, and `texture` and `audio` of a track | `timeline.rs` | `timeline.rs` | `timeline.rs`, `clips.rs` |
| `clip`, `score`, `clips`, `score-at`, `record`, `edit`, `play` | `score.rs` | `score.rs` | `score.rs` |
| `xfade`, `retain` | `matching.rs`, `collections.rs` | `matching.rs`, `collections.rs` | `fade.rs`, `retain.rs` |
| interfaces, instances, `derive` | `interface.rs` | `interface.rs` | |
| rasters, and what is lifted over them | `raster.rs`, `texel.rs` | `raster.rs`, `texels.rs`, `sizes.rs` | `raster.rs`, `lifted.rs`, `reading.rs` |
| `camera`, `curve`, `mesh`, `fit-curve`, `draw`, `draw-strokes` | `draw.rs` | `draw.rs` | `draw.rs` and the files below |
| `layout`, `draw-text`, `text`, `hud`, `:font` | `lettering.rs`, `draw.rs` | `lettering.rs`, `draw.rs` | `lettering.rs`, `draw.rs`, `texts.rs` |
| `anim`, `anim-at`, `fit-anim` | `draw.rs` | `draw.rs` | `vertex.rs`, `animation.rs` |
| `readback` | `state.rs` | `raster.rs` | `readback.rs` |
| what computes on the GPU | `gpu.rs` | `places.rs`, `gpu.rs` | `kernel.rs` and the files below |
| `send`, `emit`, `output`, `(nothing)`, `when` | `effect.rs` | `outside.rs` | `effect.rs` |
| `sequence` and its steps | `sequence.rs` | `sequence.rs` | `sequence.rs` |
| `defisland` and the words of its head | `island.rs` | `outside.rs` | |
| `port`, `:in`, `:out`, events, their `count` and `merge` | `port.rs`, `events.rs`, `messages.rs` | `outside.rs` | `port.rs` |
| `Stored`, `(stored x)`, `Save` | `stored.rs` | `outside.rs` | `stored.rs` |
| Controls, triggers, `control`, `fired?` | `source.rs` | `outside.rs`, `sources.rs` | `port.rs` |
| `Presets`, `Cues`, `Bindings` | `desk.rs` | `desk.rs` | `fade.rs`, `mixing.rs` |
| the kinds of device, `Venue`, `osc`, `ok?`, `ready?`, `age` | `device.rs` | `outside.rs` | `port.rs`, `effect.rs` |
| `now`, `tick-dt`, `tick-rate`, `seconds`, `cycle`, sums of times | `time.rs` | `time.rs` | `time.rs` |
| `wall-clock`, days, times of day, `format-time` | `time.rs` | `civil.rs` | `civil.rs` |
| `random`, `random2`, `random3`, `new-id`, `id-of`, `hash`, `hash-float` | `identity.rs` | `time.rs` | `identity.rs` |
| `module` and `use` | `modules.rs` | | |

Beside them:

- `scope/definitions.rs` says what the name of each definition means before the walk begins, and
  `scope/unknown.rs` reads a form that is not written as it must be, or that nobody knows, as a hole.
- `scope/purity.rs` finds where state arises over the calls, `scope/eager.rs` which bindings are computed
  though nobody reads them, `scope/small.rs` what is small and what stands from tick to tick (INCR-15 to
  INCR-21), and `scope/rates.rs` how often what an expression reads may change (INCR-13, INCR-28). Both ask
  `check/sides.rs` which functions run on the CPU and which in the body of a picture (INCR-43).
- `check/types.rs` holds the types, `check/waiting.rs` the checks that wait for a type, `check/swap.rs` the
  types that a swap compares, and `check/result.rs` what the engine takes from all this.
- `compute/mod.rs` goes over the nodes, one after the other, and `compute/ahead.rs` computes before that what it can of a
  tick at once.
- `check/starts.rs` finds a start value that the text gives as an infinite number (FINITE-19).
- `compute/instances.rs` holds the instances of the calls and of the steps of a `sequence`, `compute/cells.rs`
  the state between two ticks, `compute/taken.rs` what a cell takes of a value that is not finite, with
  `compute/settling.rs` for kernels that do so themselves, and
  `compute/swap/` what another version takes over of it, in `steps.rs` where a sequence goes on there, in
  `called.rs` what the body of an `every-when` calls, with `handed.rs` for how the model reads that, in
  `fleeting.rs` what of the state on the GPU may be lost, in `content.rs` where it goes by its content, and in
  `readbacks.rs` what a `readback` waits for. What a `Moved` says is read in `src/moved.rs`; `hints.rs` finds what it names,
  `guide.rs` which pairs of bodies that makes, `kept.rs` which cells get which values, and `reads.rs` what is the same
  text. `ahead.rs` gathers beforehand what the texts of two versions alone say, so that the tick of the swap need not.
- `compute/vertex.rs` makes numbers of vertices, `compute/triangles.rs`, `compute/strokes.rs` and `compute/texts.rs`
  what `src/draw/` covers of them, `compute/slots.rs` computes a slot for many values at once, `compute/corners.rs` lets a
  device do so for the vertices of many instances, with `compute/meshes.rs` for the meshes that it has already, and
  `compute/target.rs` holds the raster that is painted.
- `src/lettering.rs` sets a text without knowing of anything else but its fonts, with `src/lettering/order.rs` for the
  order of its signs from left to right; `src/draw/outline.rs` covers what the contours of a picture go around.
- `compute/kernel.rs` builds kernels, and `compute/kept.rs` keeps them for the next tick, with loops and lists in
  `compute/loops.rs`, what comes from outside in `compute/outside.rs`, the elements of a pool and their state in
  `compute/pooled.rs` and what all texels share in `compute/same.rs`, which of several rasters a texel reads in
  `compute/picked.rs`, and what orders records and enums in `compute/ordered.rs`; `compute/held.rs` says what a
  node gives there, `compute/blocks/` computes a kernel on the CPU for many values, `compute/alone.rs` for one,
  `compute/long.rs` long loops with that, and `compute/trace.rs` one step by step, to compare with.
- `compute/small.rs` is the machine for the small steps of samples, ticks and blocks: `compute/samples.rs` and
  `compute/ahead.rs` write them down from the kernel of a body, `compute/unrolled.rs` writes its lists out, and
  `compute/alone.rs` those of a kernel for one value.

Every tick comes through a recording of what came in (`Recording`), beside the clock what a script
says happens at the Controls, triggers and open inputs, so that a run can be computed again from it
(ADR-0053 sentence 5).

## A gesture in the text

`fugator::edit::change(text, gesture)` writes what someone does in the graph of a program into its
text: a value at an input, a wire that is drawn, taken off or put in somewhere else, a node added,
deleted, copied or dropped on a wire, a name given or taken, nodes put into a `defop` and one
dissolved, a comment. It gives the new text, the pieces of the old one that it replaces and those it
keeps, which expression became which, so that a swap can leave its state with it, and where the names
stand that it chose itself. `src/edit/mod.rs` lists the gestures and why one is refused.

- Every byte outside of these pieces stays, and every comment. What moves takes its lines and the
  comments at it along. A comment behind an expression that goes comes into a line of its own; where it
  would divide the text there, as `;; ===` does, the gesture is refused.
- It computes and checks nothing. An open input is a hole `_`, a node that nobody reads is a binding
  that nobody uses, and a wrong wire is written as it is drawn; the checker says what is wrong.
- Every name it does not touch goes on to mean what it meant (`src/meaning.rs`), and a wire that is a
  name means the same at its new end, else the gesture is refused.
- A node without a name that needs one is called after its operator, with a number: `weich1`
  (`Draft::free_name` in `src/edit/draft.rs`).
- The names in a vector that takes a pair apart go along like parameters, and the node behind the
  vector has no name that a wire could take: such a wire is refused.
- It takes one module at a time, `edit::change_at` that of a text of several in which a place stands. It
  deletes no definition and no declaration, and renames no declaration and no port.
- `edit::without` takes definitions, islands and declarations out of a program, all at once, where nothing that stays in
  any of its modules reads a name of them. What only types know, as which `defop` of `+` a call takes, it asks the
  checker: each call that stays has to take the one that it took (`Named::signs`), and no error may come that was not
  there. Where an error, a hole or something that the engine does not know could hide that, a word that stays and has such
  a name is enough to refuse. It refuses a `module`, a `use` and an `instance`, and `Graph::delete` a declaration that is
  written as a chain, of which nothing says who needs them. The comments in a form go with it, and so do those in the
  lines directly above, unless the file begins with them.
- `edit::turned_by` writes which control of MIDI moves a Control (CUE-39), or that none does. The two then belong only to
  each other: another `Bind` with one of them goes. The one that names the Control gets the number, or the one with the
  number the name, or else a new one stands behind the last in a `Bindings`: in one of the module of the Control first,
  then in one of another module that sees the Control, which can be behind a prefix, and where there is none, in a new
  `Bindings` behind its Controls. Only the modules that belong to the program count (MOD-33). It refuses what a line of a
  script plays (`;; @`), a comment that would divide the text, and what brings another error. A comment beside a `Bind`
  that goes stays.
- `Graph::delete` takes out several nodes at once (`src/graph/chosen.rs`): the last in the text first, one gesture after
  the other, and `src/edit/series.rs` makes one change of them.
- `edit::Clip` holds what one has copied, several nodes of any modules, also definitions and declarations, and writes it
  into a program, as often as one wants (`src/edit/clip.rs`). The copies read each other as the nodes did, under names
  that are free there, those of definitions and declarations among them, also of the cases of an enum and of methods. What they read
  besides goes by its name where one of that name is seen, which can be another node there, else a hole stands there. It
  does not go in where the checker finds an error by a code that was not there before, as of what can stand only once, nor
  where the engine would stop at the program then, as at a call of a definition that is not there. A step of a `sequence`
  is not copied by itself, nor `use`, `module`, `instance` and what a chain declares, and what does something in a step
  goes into no body outside of a `sequence`, where it would do that in each tick. `Graph::copy`
  and `Graph::paste` do it with the nodes and regions of a graph; `tests/clip.rs` tries it in the programs of `docs/spec`.
- `edit::everywhere` gives any name another one in all modules at once: a definition, a declaration, a port, a cue, a
  module. It takes the places from `src/module/links.rs`, and afterwards every word has to lead to where it led and the
  checker to find what it found; else it writes nothing. So it refuses what only types know, as a field that `b.x` reads,
  what a `Moved` names, and a name that says something to a device or to a file, as that of an input for OSC. The lines of
  a script below the program go along (`;; @`). What hangs on the name itself it tells beside the change: `random`
  gives other numbers by it, a text can hold it, and what islands and devices send at once stands in the order of their
  names. Where the engine does not know all of the program, it says that instead.
- It does not know types: who puts nodes into a `defop` says those of its parameters and its
  result, and who dissolves one has to look at where its signature made a `Float` of an `Int`,
  because the copy does not. `Graph::group` and `Graph::dissolve` do both (`src/graph/grouped.rs`): they ask the
  checker for the types, write a `(float _)` where an `Int` would come to stand for a `Float`, and refuse what would
  give the program another value, an error that it did not have, or a reason for the engine to stop: also where a
  number without a point, such as that of `(let [n 7] (f n))`, is a `Float` only as the signature needs one. Four
  things they do and say so (`Beside`): `random` gives other numbers, what a tick sends or saves comes in another
  order (EFFECT-14, EFFECT-15), and in a tick with a number that is not finite, or in which a value is missing, the
  program can give something else. They do not see what the engine finds only as it computes a tick: that an operator
  which calls itself comes to the limit of the depth sooner, as a definition is one call more (PURE-59), or stops
  there, and that the engine stops at a port whose `:init` is of another type. `tests/grouped.rs` groups nodes in the
  programs of `docs/spec` and dissolves the calls again, and those that they have, and each program has to give the
  same afterwards.
- A name goes where what it stands for is the same: for a step of a `sequence` (STEP-05, STEP-37), a later condition
  of a `cond` (COND-04) and what a `prev` with a `:reset` holds (PREV-15) into a `let` around that, if it keeps a
  value, reads `(entered?)` or has an effect, or if the `let` around it is one of the same `sequence`, which computes
  its names once (STEP-22); else into the `let` around all of it. A Control in an `xfade` gets none, as that reads its
  weights only there (CUE-29, `Refusal::Fades`).

`tests/edit.rs` holds the texts that gestures are to give, 31 of them first written by hand, and
random gestures one after another.

## The command

`fugator run show.fuga lib/ --size 640x360 --ticks 60 --pictures out/` computes a program without a
window and writes the picture of each tick, `out/000001.png` and so on; a file of that name is
overwritten, every other one stays. With `--json` its answer is data instead of lines of text, with
the names that the model uses over MCP (`model/mcp_server.py`):

```
{"findings": [{"code", "file", "line", "error"}], "unfinished": [{"file", "line", "text"}], "unlisted",
 "ticks": [{"value", "effects", "picture", "no_picture"}], "stops", "where": {"word", "file", "line"}}
```

- `unfinished` stands only where the program lacks something: each hole with what its place expects, in the order of the
  text, and then each `match` and `xfade` with the cases for which it has no branch (HOLE-02). As text these are lines
  such as `unfinished  line 2: _, expected: Int` and `unfinished  line 3: match lacks (Wild)`. Where the engine computes a
  program but cannot list that, `unlisted` says why.

- `picture` stands only where one was written, and `no_picture` only where `--pictures` asks for one and the
  value is none: it says why, such as that the texels are `Int`. As text that is one line, `picture  none from
  tick 1 on: …`, until a tick has another reason or a picture, `picture  again from tick 9 on`.
- `stops` stands only where the engine stopped, with its reason; the ticks before that are those of a shorter
  run. `where` names the word and the line that gives the reason, if it is one place that the engine knows: a
  name that nobody knows, a type, the head of a form, a line of the script or one between two versions. As
  text that is one line, such as `stops    unknown name: hel, line 2`. A stop that only a tick brings, such
  as `more elements than the engine counts`, has no place, unless it is a line of the script that stops it or an edge
  rule or a filter that no text names, and as text `run` says behind which tick it came: `stops    more elements than
  the engine counts, after tick 2`.
  The lines of those ticks it leaves out then, but for the ones with a picture.
- A value is written as the model shows it, but for an exponent, `1e20` where the model writes `1e+20`, and a
  raster of more than 64 texels, of which only the size stands there, as in `640x360[…]`. As text a `Float` is
  the shortest number that is the same `Float`, so `0.6` where the data say `0.6000000238418579`.

The same answer comes from `fugator::command` (ADR-0120 sentence 4). `run` and `play` end with

| Status | Where |
| --- | --- |
| 0 | the program was computed, also where the checker gives hints and warnings |
| 1 | the program has an error, or the engine stopped at it |
| 2 | the command could not do what it was called for: a call that is none, a file that cannot be read or written, no GPU |

A version that cannot take the place of the one that plays changes nothing of that.

- The first file is the program, and the lines `;; @` in it are its script (ADR-0091). It can be a
  block of several modules or versions, as `python model/spec.py run` reads it; to a block of versions
  no other file is added.
- Each other file is one module, also each file `*.fuga` of a folder, those in its own folders and
  the hidden ones not. A `use` finds a module by the name in its `(module …)`, not by that of the file:
  which file holds which module, the project says and not the language (ADR-0073, P9), and here the
  command line says it. Only what the program reaches is looked at (MOD-33), and each line `;; ---`,
  `;; ===` or `;; @` there is a comment.
- A file with several `(module …)`, or with something else before its first one, is none of them, as a
  recording of the program that lies beside it. A file that cannot be read tells no name.
- Where a `use` names a module that no file is, the errors of such a file are reported in the place of
  the missing module: of one that cannot be read and writes `module` before that name, or else of one
  whose first module is that one.
- A module that neither the files named nor the library have can lie in one of two folders, which every program finds:
  `my-nodes` for one's own, and behind it `nodes` for those that come with Fugator. They lie beside the program
  `fugator` or `fugator-window` itself, or beside its folder where only there is one of them. The nearest file counts,
  so a module of the same name in the folder of the show hides the one in `my-nodes`, and that hides the one in `nodes`,
  also while it is broken: then its errors are reported, and no other module comes instead. A file there that no `use`
  reaches stops no program, whatever is in it. When one of them is saved, a program that plays goes on as the new version,
  as with its other files. Where a file of the program is gone or empty, as while it is saved, the version that plays goes
  on for a second, before another module of its name may come instead.
- `--size` is the size of reference of `main` (RASTER-16). Where `main` writes to an `NdiOut` first, the rule takes
  the `:size` of that one, and the engine does not: whoever wants it names it here, too. Without `--size` a program is
  computed as one of which nobody names a size.
- The picture of a tick is what the output shows to which the program gives one with `output`, `main` or one
  of a `Venue`. It stays until another one is given (DEVICE-63), also over a swap; of several outputs it is
  that of the one which was given something first. A program that gives none shows the value of `main`, also after a
  version that gave one to an output which is not there any more. While `Panic` is on, the picture is black (CUE-49).
- A picture is a raster of `Float` or `Color` with two axes; any other value is none. A picture output shows
  a `Float` `v` like `(rgb v v v)` (DEVICE-68), and a file holds the colours that a picture output would
  show, so that 0.5 stands in a PNG as 188 of 255 (package #419, N92). A `Float` gives a grey; a `Color` stands
  there without its opacity, which lies beside it, so what is seen through stays so. The files are not compressed, as
  the engine has no crate for that (ADR-0059 sentence 2).

### With the GPU

`fugator` computes everything on the CPU. `fugator-gpu`, built in [gpu/](gpu/README.md), takes the same
commands with the same arguments and answers in the same form, but computes the rasters and the pools on the
GPU: `fugator-gpu play show.fuga --size 640x360`. It tells on standard error which GPU that is, and
without one it says so and ends, as nothing moves to the CPU by itself (GPU-09). Over MCP it goes by its
own name and says that it computes on the GPU, but not on which.

The values are those of `fugator` as far as the GPU rounds a `Float` as the CPU does; one made of software
does, a graphics card need not ([gpu/README.md](gpu/README.md)). And each of the two stops where the other
goes on: `fugator-gpu` at a body that has no kernel yet and at a raster that is too large for the GPU,
`fugator` at more elements than it counts.

### A program that plays

`fugator play show.fuga lib/ --size 64x36 --record evening.fuga` lets the program run on in time, until
the line `;; end` comes in, or for as many ticks as `--ticks` says. The files, `--size`, `--pictures` and `--json`
are those of `run`. What happens outside comes in on standard input, one line each: what a line `;; @` of
a script says behind its tick (ADR-0091), so `speed 1.5` for a Control, `flash` for a trigger, and `world
cmd 7` for an input without `:from`.

- A tick of `main` begins every sixtieth of a second, or as often as `:rate` says at the first output that it writes to
  (LAG-22), and one of `show` every 120th (ISLAND-23, PORT-27), and none begins before its time. In the window (`window/`)
  `main` computes one for each picture that its screen shows (LAG-21); the recording says how many that are, `;; @ 0 wand
  :shows 144`. Only the ticks between
  two of `show`, as those of a faster island, are computed together, with the one of `show` before them. A line goes to the next tick of `show`, behind what the devices say in it, so a line
  `tasten :back` that waits as the program begins counts; the end of the input ends nothing.
- A value is an expression over the definitions of the program, as in a script. A line of a script lies in the text of
  the last module, which reads its names; what that one does not see, the module reads in which the device, the island or
  the Control stands that the line names (ADR-0186). So `play` puts one more module behind the others of a
  program of several, `(module outside)`, with a `use` of each module that the program reaches and a prefix for it:
  a line calls `viertel` of the module `technik` by `technik/viertel`, whichever module is the last one, and by
  `viertel` alone where the module of the Control does so. The prefix is the name of the module, with a `-` for each
  point in it, as a prefix is one word: `geraete-osc/x` for `x` of `geraete.osc`. Where that is another name or a
  program names an `outside` of its own, a number stands behind it, as the recording shows. What a module keeps
  `:private` (MOD-26), and what stands in a root that has no `(module …)`, a value can name only where the line names
  something of that module. The Control or trigger at the head of a line stands there without a prefix, whichever module
  has it. No module of the program reaches `outside`, so it changes nothing about the run (MOD-33). A file of several
  versions gets none, and `run` adds none. A line that the engine cannot take, such as `1` for a Control of `Float` or
  one that is no text in UTF-8, is refused with the reason, and the run goes on as if it had not come. The reasons are
  those of the engine where it stops.
- A number, `true`, a string, a keyword, a day, a time of day, and `list`, `vec2`, `vec3`, `ivec2`, `ivec3`,
  `rgb`, `rgba`, `wall-time`, `seconds`, `+` and `-` over such are judged at once, but for a name that the program
  gives a meaning of its own. Any other expression, such as a record, has the engine read the whole program
  again, which in one of several hundred definitions takes longer than a tick.
- `--record` writes the program into a new file, and behind it each line that was taken with its tick of
  `show`, as a script and at once. `fugator run evening.fuga` with the same `--size` and as many ticks
  gives the same run again, to the bit (ZS-10); what `fugator-gpu` has recorded, `fugator-gpu` gives again
  on the same GPU. In this way a film of an evening can be computed the day
  after with `--pictures`.
- What can no longer be written ends no show. Where the disk of a recording is full, the recording ends with its last
  whole line, and the command says so once (`lost`) and tries no more: with a hole in it `run` would give another evening.
  Up to the tick that this line names it gives the same, as far as `run` takes the recording: one with several versions
  and a line of a script it does not take yet (#810). A tick of an island that is still computing when the recording ends,
  or when the computer goes down, has no line in it, so what comes behind the begin of that tick can differ. Where
  standard output takes nothing any more, as its disk is full, too, or its reader has gone, the ticks go nowhere from then
  on, and with `--json` what else there is to tell goes to standard error as text. A reader that is there and does not
  read holds the show up. A picture that cannot be written is missing, and the next tick tries again. At its end such a
  show says once more what is not whole, and the command ends with 2. Only a recording that cannot even begin, as its
  folder is not there or a new file cannot be made, ends the command at once.
- A tick is a line on standard output. Where a file takes them, they are more than 60 MB a day even for a single
  number, so `--quiet` leaves them out. A recording grows with what comes in: two sensors that say something 60 times a
  second make some 340 MB a day, and an island that takes too long for each of its 60 ticks a second some 150 MB.
- A program in which `wall-clock`, `wall-time`, `parse-wall-time` or `WallTime` stands gets the clock of the computer
  and the time zone that it is set to (TIME-22, TIME-23): a line `wall-clock 2026-12-24T18:29:50+01:00, …` with the
  first tick, and again once the two clocks lie more than 20 milliseconds apart, because someone has set that of the
  computer, or the computer is in another zone. The recording holds these lines, so `run` gives the same (ZS-10).
  Behind the comma stands every change of the clocks from 1970 to 2099, as far as the computer knows it, so the first
  line is long. Whoever types such a line sets the clock, and from then on it goes on from there, for a rehearsal of
  New Year's Eve in October. The zone is that of the variable `TZ` or of the file `/etc/localtime`, and on Windows that
  of the settings. Where the computer names none, the command says so once, and the program has no wall clock: it stops
  where it reads the clock, unless a line has set it before.
- The lines `;; @` of the file itself are the comments that they are for Fuga: they belong to a
  rehearsal. A file of several versions, with lines `;; ===`, is only rehearsed.
- A tick that was done only after the next was to begin says how `late` it was, and those after it follow without a pause
  until they are on time again. Where that takes too long, each island leaves out ticks for itself, as its `:on-overrun`
  and `:max-catchup` say (LAG-02, LAG-10), so the show stands where it would stand without the delay. It is the same as
  behind a line `:stands` (above), and as such a line it stands in the recording (LAG-29), so `run` gives the same again;
  `run` itself leaves out nothing (LAG-30). While the tick of an island goes on beside the others ("Islands that take
  long"), it has not stood still, and there is such a line for each of the others. `fugator::command::perform` computes
  every tick, however late, where `keeps_up` is `false`: what a test gives must not depend on the computer.
- An island that left out ticks for three seconds in a row says so, then at most once a minute, and once when it has left
  out none for a minute (LAG-31, LAG-32): `behind   regen computes 41 of 60 ticks a second, one takes 23.8 ms and has
  16.7, since swap 2`, and below it the expression of the program that takes longest. Only while an island is behind the
  engine measures its expressions. Where another island holds one up that leaves out ticks although its own are short, it
  says which one takes the time.
- While the computer sleeps, the show stands still (LAG-20), and nothing is left out for that. The clock that the engine
  follows stands by itself then on Linux and macOS; on Windows a thread looks at it ten times a second and takes a gap of
  two seconds for a sleep (`src/asleep.rs`).
- A recording with a swap to a program whose first output is another one holds a line `:shows` for that output, and
  `run` takes only one of an output that the first version has (LAG-28): it does not compute such a recording yet, also
  not the ticks before the swap (#810). The same holds for a line `:takes` or `:stands` of an island that only a later
  version has: after a swap that brings one whose ticks take long, the recording holds all that is needed, and `run`
  stops with `no line of a script` (#1272).
- What a tick gives is told at once. Where the engine stops at a tick of an island before the next one of `main`, that
  of `main` has been told already; `run` leaves it out. And where it stops in a tick of an island that goes on beside
  the others, those have gone on until that tick was over, while `run` stops at its begin.

#### Messages in and out, and light

The engine opens each `OscIn`, each `OscOut`, each `DmxOut` and each `Serial` that a program declares (chapter
`86-devices`):

```
(OscIn sensor :port 9000 :timeout 2.0 :out [(abstand Float :init 3.0) (schritt (Events Unit))])
(OscOut qlab :address "10.0.0.5" :port 53000)
(DmxOut boden :universe 1 :in [(kreis Float :at 1 :count 12)])
(Serial arduino :device "/dev/ttyACM0" :baud 115200 :out [(wert Float :init 0.0) (taste Bool :init false)])
```

- `OscIn` listens on its port on every network of the computer, for messages and bundles of OSC 1.0 over UDP.
  The messages of a bundle count in their order and all at the time at which it comes in (DEVICE-05); the
  engine does not wait for the time that it names. What has come in goes to the next tick of `show`, up to
  1000 packets or 128 KB of a device; what comes faster than that is lost.
- A message becomes the line of a script that delivers the same, such as `sensor abstand 1.5`, and is judged
  like one that is typed. So `--record` writes it down, and `run` gives the same evening again without the
  sensor (ZS-10).
- A message that no entry takes, by its address or by what it holds, does nothing (DEVICE-12). The command
  says so once for each address, up to 100 of them in each version. It says so, too, where no line can write
  the value: it needs `vec2` or another name of the library that the program gives a meaning of its own where
  the line is read, or a type that no line can name, or lies more than 64 values deep. In a program of several
  modules `outside` reads the line, and the module of the device what `outside` does not see (ADR-0186). So it can name
  each type of an entry but one that a third module keeps `:private`, and one with the name of something in the library,
  such as `Mesh`, that its module keeps `:private` or that stands in a program without a `(module …)`: `outside` sees that
  of the library.
- An entry takes a `Date` and a `TimeOfDay` from a text, and a `WallTime` also from a number, but not from one of
  32 bits (TIME-40, TIME-41, DEVICE-96). A program names such a point only by what the clock of the computer shows
  at it (TIME-33), and so does the line that delivers it, `sensor seit (wall-time 2026-12-24 18:29:50)`, with
  `(+ … (seconds 3600.0))` around it for the second of two (TIME-34).
- `OscOut` sends each message in a packet of its own over UDP, in the order in which the program sends them and
  after the tick of `show` with which it does (DEVICE-90). An `Int` goes out as `i`, a `Float` as `f`, a `String`
  as `s` and a `Bool` as `T` or `F`. The address is one of IPv4, as the engine asks no server for a name. What is
  no message of OSC does not go out: one with an address without a `/` in front, with a zero in a text, or longer
  than the network takes, which is 65 507 bytes at most. The command says so once for each address. A message with a
  number that is not finite does not go out either (DEVICE-99). Nobody answers a packet of UDP, so that one went out does
  not say that someone took it.
- No sender brings a show to its end: of what a slow island has still to read, half of the room is for what
  comes from outside, and a message that does not fit in there is lost like one that no entry takes.
- `DmxOut` sends its universe as sACN (ANSI E1.31), at most 44 times a second while something moves and once a
  second at least; when the program ends or no longer has the device, it says that no more comes.
  Which universes it sends it does not announce (universe discovery). Without
  `:address` it goes to the multicast group of the universe, on the network that the system takes for that,
  with `:address "10.0.0.7"` to there alone.
- With `:protocol :art-net` it goes out as Art-Net (LIGHT-03), whose universes count from 0; without `:address`
  to the devices that answer that they take the universe (LIGHT-06). Art-Net counts those among them that only
  give light of it to the network. The engine asks every 2.5 seconds, and who has not answered for 10 gets no
  more. `play` says to whom the light goes, also when that changes, and of a device that cannot be sent to why.
  The answers come in on port 6454, which one program of a computer has at a time; with `:address` it is not
  needed. No packet of Art-Net says that no more comes, so a light stays as it was when the program ends. The
  question goes into each network of the computer on Linux, elsewhere into the one that the system takes for that
  (#639). The engine does not answer the questions of others.
- What a tick gives a lamp counts from the time of that tick on, also in an island whose ticks are computed
  together with those before it.
- A lamp with a `:fallback` goes from step to step by the clock of the computer, from when the program gave it something
  last (FALLBACK-04), so also while a tick takes long or the GPU does not answer, and also where another version brings
  the chain only later. Light goes out then as before, and the devices of Art-Net are asked as before. A chain that does
  not begin with `:hold` begins a quarter of a second after that, as a wall does (FALLBACK-14). In the window the light
  goes on after the end of a program, also on the page where one chooses the next, until the show of another one begins,
  whose lamps are dark before it gives them something (DEVICE-88), or until the window is closed (`src/lighting.rs`).
- When `play` ends or the window is closed, one more packet goes out to each universe: with the last step of the chain at
  each lamp that has one, and what the program gave it last at each other one (FALLBACK-19). So a fog machine with
  `:fallback [:hold 2.0 (value 0.0)]` goes out also over Art-Net, where nobody hears that no more comes. The same packet
  goes out when a version or another show has no device any more for a universe (FALLBACK-20). It goes out also where the
  engine is broken off, by Ctrl-C, by whoever ends the process or because it breaks down: for that a second process of the
  same program stands beside it from the first light on, hears with each packet which one would be the last, and sends that
  when it hears no more (`src/last.rs`). On Linux and macOS that one does not end when it is asked to, so the light goes
  out also where all processes of an installation are asked to end, as by `systemctl stop` or `pkill`. Nobody sends anything
  where both are ended at once by force, as by `kill -9` or, on Windows, `taskkill /F` with the name of the program, or
  where the computer itself goes out.
- The value behind `(value x)` is computed when a version comes, once, unless nobody ever sees it: one behind a step
  without an end counts only as the last step of its chain. Where it hangs on a hole, also on a `_`, the lamp is dark in
  that step (FALLBACK-16).
- A device that cannot be opened, as another program has its port or the network is not there, is gone for the
  program: `ok?` is false (DEVICE-52). Once a second the engine tries again. A device that lacks its `:port` or
  its `:universe` is not opened (W-HINWEIS-23). A swap opens one again only where something else than its
  entries or its `:timeout` has changed (DEVICE-54).
- `Serial` reads and writes lines of UTF-8 at a serial port, as an Arduino has one (DEVICE-06, DEVICE-94), with 8 bits,
  no parity and one stop bit. A line ends with LF or CR LF when it comes in, and with LF when it goes out. On Linux and
  macOS the engine opens the port as a file, such as `"/dev/ttyACM0"` or `"/dev/cu.usbmodem101"`, and has the command
  `stty` set it; on Windows a process of PowerShell holds it, such as `"COM3"`. That takes a while: a program that begins
  waits for it at most five seconds, a swap does not wait. On Windows only one program at a time has a port, elsewhere only
  one of those that lock it, as the engine does.

  Of its name a part is enough: `"usbmodem"`, `"ACM"` or `"COM"` is the first such port that can be opened, and `0` the
  first of all (PLUG-01 to PLUG-04). `play` says which one it has become. The engine takes the ports in the order of their
  names and of the numbers behind them. On Linux and macOS the whole path of any other file counts too, such as
  `"/dev/serial/by-id/usb-Arduino_Uno-if00"`, which says what hangs there.

  A line whose words do not fit the entries does nothing (DEVICE-07), and the command says so once for each number of
  words. The first line does not count either if it comes within 50 milliseconds after the port is open: it may have begun
  before, and `0.25` without its beginning is `25` (PLUG-10). So a board that says once how it is, and then only what
  changes, waits that long before it does. What the port does not take at once waits, up to 4 KB; a line for which there is no room, or a text with a line break, which is more
  than one line, does not go out, and the command says so once.
- A `Pen` is there in a window, too (`src/pen.rs`), and draws with the mouse (SRC-30), also one that
  names a `:device` (SRC-32): the engine opens no tablet yet, so `ok?` is false (SRC-35). What the left button draws on the picture
  comes in pieces of 100 milliseconds, each a `Committed` of its own with the `StrokeId` of its stroke (SRC-05), the
  last one when the button goes up. Each is fitted with the tolerance of `:fit` (SRC-27), and without one with a thousandth of
  the height of the world, half a texel of a picture that is 1080 high. Every point has the pressure 0.5 and the tilt
  (0, 0) (SRC-31), and every stroke the width 0.008. Both numbers stand in SRC-36 and SRC-37 (ADR-0190). Where a
  point is counts in the world, as with a finger (SRC-26).
- A `Keyboard` is there where the program performs in a window, such as that of [`window/`](window/README.md): whoever has
  one says what happens to its keys (`src/keys.rs`). A command has none. It is number 0 of its kind, and so is the touch
  screen (PLUG-04).
- A `Touch` is there in a window, too (`src/touch.rs`). Each finger on the picture of the program has an `id` that no
  other one gets as long as the version performs, and where it is counts in the world of the camera without options
  (DEVICE-33): the middle of the picture is (0, 0), and its height goes from -1 to 1. With `:output` only the picture of
  that output counts, without it whichever the window shows (PLUG-07).
- An `AudioIn`, a `MidiIn`, a `MidiOut`, a `Camera` and a `Timecode` are there where the command knows the devices of the computer, as
  `fugator-media` does (see "Pictures, films and sound"). One that is not there, or goes, is gone for the program, and
  every second the engine looks for it, or every half minute where it did not answer at all.
- What stands behind the `:device` of each of them is read in `src/named.rs`: a text means the devices of just this name,
  and where there is none, those in whose name it stands, with small and large letters as they are (PLUG-01); a number
  counts the devices of the kind from 0 (PLUG-04). A `MidiIn` hears all that are meant, and everything else opens the
  first of them that it can (PLUG-02).
- **MIDI** (`src/midi.rs`). A `MidiIn` without `:device` hears every instrument (DEVICE-26), one with it those that it
  means, and with `:channel`, from 1 to 16, only what comes on it. Of what they send notes and controls count. When an
  instrument is pulled out, the notes that were held on it end, and all of them do so when the `MidiIn` closes
  (DEVICE-42). A note that is held on two instruments begins twice and ends twice (PLUG-06).

  A `Bindings` with a control of MIDI hears every instrument on every channel, beside each `MidiIn` (CUE-39). The command
  says at `Desk (midi-cc)`, with the name of the declaration, which ones are there, or that none is; the program hears
  nothing of that, as a `Bindings` is no device. The instruments stay open when another version binds other controls.

  A `MidiOut` sends after the tick of `show` with which the program does. A `NoteOn` of strength 0 goes out with the
  smallest strength of MIDI, as one of 0 would be an end (DEVICE-93), and what has a number that MIDI does not have
  goes nowhere (MIDI-01).
  Every note that began there ends once an island that sends to the device has not come to a tick for a second, or has
  lacked a value for it so long (FALLBACK-13), also where the `NoteOff` stands in a sequence behind a step that only
  something without a value could end (FALLBACK-21), and when the program ends or no longer has the device; a program that
  the system breaks off leaves its notes. An instrument that is pulled out can sound on by itself: once it is there again,
  first each note ends there whose `NoteOff` was lost meanwhile, and one that is still held sounds on (PLUG-19). The system
  says a little late that it is gone, so what ended in the last half second before counts as lost, too; a note that did
  end in time then gets a second `NoteOff`, which does nothing.
  Only the tests have pulled out one so far, and theirs is made up.
- **A timecode** (`src/timecode.rs`). With `:source :ltc` a `Timecode` hears one channel of an input for sound, which
  `:channel` counts from 1 (TC-12), with `:source :mtc` the instruments that `:device` means, or whichever sends first
  (TC-25). The part for it, [media/](media/README.md), brings samples and messages, each with the moment at which it was
  there; what they name is read here (`src/timecode/ltc.rs`, `mtc.rs`).
  - For each picture that counts the program gets a `ClockReading` with the next tick of `show`: where the tape is at the
    begin of that tick, and how fast it goes on (`src/timecode/follow.rs`, TC-02 to TC-04, TC-18 to TC-23). A tape runs on
    while its picture is being read, and that time is counted in, so the show does not lag behind by it. How long a sound
    takes until the system hands it on, some milliseconds, is not.
  - LTC does not say how many pictures a second has. The engine sees it at the end of the first second and takes it from
    the speed until then. So a tape that runs much too slowly may be some hundredths of a second off for the first two or
    three seconds (TC-17).
  - MIDI names a time only for every second picture, and so all that is said of three pictures holds for six there. A
    message for a whole time counts at once (TC-24).
  - LTC that repeats a picture is noticed only once that has been read again. The show is then more than two pictures ahead
    and goes back to it (TC-19), by some hundredths of a second. Most devices are silent in a pause.
  - Where a `Timecode` is opened again, it goes on from what the program was told last (TC-18).
  - The recording holds each `ClockReading`, 24 to 30 lines in a second with LTC and half as many with MIDI, and so `run` gives the same places (ZS-10).
- **A camera** (`src/camera.rs`). Of what it has delivered since the last tick of `show` the newest picture counts, laid on
  a raster of `:size` that it fills (DEVICE-36). A recording does not hold these pictures: where one came in stands the
  line `kamera image (generate (pixels 640 480) (fn [p] (rgba 0.0 0.0 0.0 0.0)))`, a transparent one of the same size. So
  `run` gives each tick with the same `ready?`, but not what a program computes from the picture (PLUG-17). Where a
  program gives `generate`, `pixels` or `rgba` a meaning of its own, no line can stand there, and no picture comes in.
- **NDI** (`src/ndi.rs`). An `NdiIn` and an `NdiOut` are there where the command reaches NDI, as `fugator-media` does
  ([media/](media/README.md), "NDI"). What a source sends comes in as from a camera, but with its opacity (NDI-07), and a
  recording has a transparent picture in its place (NDI-08). What the program gives an `NdiOut` goes out as it is,
  transparent where it is transparent, also where nobody looks at the pictures of `play`. It is no screen of the show: a
  window shows it only as long as nothing else is there to be seen, neither the value nor another output, and no
  projector is offered it (NDI-09). One whose `:size` is beyond every raster is gone, and `play` says so. Under
  `Panic` (NDI-17) and before the first picture (NDI-16) it is transparent, and in every mode the last picture stays. The
  engine stops at `:fallback` there (`fallback`). NDI® is a registered trademark of Vizrt NDI AB, <https://ndi.video>.
- A `Gpio` the engine does not open itself (#802), nor the sensor of a `Tracker` (TRACK-03 to TRACK-06). So each is gone
  in the beginning, as is a `Keyboard` or a `Touch` without a window or an instrument at a command that knows none, and
  the command says so. The line `knopf :back` says that it is there, and then lines say what it delivers, such as
  `knopf pressed` or `tasten notes (NoteOn 60 0.5)`.
- `run` opens nothing. What `main` gives a lamp stands among the effects of its ticks, as in the model; what
  another island gives one `run` does not say.

#### Files it reads and writes

The paths of a program count from the folder in which its file lies (FILE-74):

```
(defrecord Werk (name String) (hell Float))
(File werke :file "werke.csv" :type (List Werk) :else (list Werk) :watch true)
(CsvLog besuch :file "besuch.csv" :type Werk)
(Folder raus :folder "raus/")
```

- A `File` is read before the first tick: a table, JSON or a text, as chapter `87-files` says, in UTF-8 or else in
  Windows-1252. `play` is where one develops, so it reads a file again when it changes, but for one with
  `:watch false` (FILE-66): once the file has rested for half a second, or each time while it changes for longer
  than two (FILE-63, FILE-64).
- A row can hold days, times of day and points of the wall clock, too, those in the time zone of the clock beside
  the run (TIME-41), and what may be missing as an `Option` (FILE-55, FILE-57). With `(List (Result Werk))` a row that
  cannot be read is an `Err`, whose text says which line and why, and the others hold (FILE-46).
- What stands in a file becomes the line of a script that says the same, such as `werke [(Werk :name "A" :hell 0.5)]`.
  So `--record` writes it down, and `run` gives the same evening again without the files (ZS-10).
- What cannot be read changes nothing for the program but `ok?` (FILE-43, FILE-44), and the command says which file
  it is, in which line and why. In the beginning the last content holds that could be read (FILE-47): for that the
  engine keeps a copy of each file in the hidden folder `.fugator/last-read` beside the program, of a file that never
  rests every other second. Who deletes it loses only that.
- A file with more in it than the engine takes counts as one that cannot be read: values more than 512 deep in one
  another, a map as three of them and each `Some`, `Ok` and `Err` as one, or more than about a million numbers, letters and rows together. A table with a name of ten letters and
  three numbers in each row can have some 70 000 of them. A file that cannot be opened is tried again each second.
- The source of a program that a swap brings along is read before the swap, and the first tick sees what stands there,
  as at the begin of a program (MEDIA-02).
- A `CsvLog` writes its lines behind those that its file has already, within a quarter of a second (FILE-83). A file with
  other columns, or one that is no table, is renamed to `besuch-1.csv` first (FILE-82, FILE-97). While it cannot
  write, or the disk has not answered for two seconds, `ok?` is false, and it holds the last 10 000 lines and tries
  again once a second (FILE-86); the command says how many went before them. A message with a number that is not finite
  comes into no line (DEVICE-99), and the command says so once for each log. Lines that wait are written also where a
  swap gives the log another file or takes it away. The column `time` is what `wall-clock` shows in the tick that sends
  (FILE-78), also where a line has set that clock for a rehearsal. A program that reads no clock is told none; there it is the clock
  of the computer in its own time zone, or in the one that the variable `TZ` names, unless such a line has come.
- A `Folder` writes a text or a PNG, which takes the place of the old file only once it is all there (FILE-90). The
  command says which file it could not write and why. The program hears of it at `results` (FILE-89). A picture has greys alone (#327). What waits to be written can be as
  large as 512 MB, some fifteen pictures of 1920 to 1080 texels; what comes on top is missed, and the command says so.
- When the run ends, the engine waits up to three seconds until all is written, and says what is not. Ctrl-C ends it at
  once: then the lines of the last quarter of a second and the files that still wait are lost, and a half-written one
  can stay behind as `.name.number.part`. The line `;; end` on standard input ends it as a whole.
- On Windows and macOS, too, a path is only right with its capital and small letters (FILE-75): what is called the same
  but for them is not there, and nothing is written over it.
- The run reads files between two ticks. A table of 10 000 rows takes about 20 ms, which makes a tick late; one of 1000
  does not. Each version of the program that comes looks once at every file it names, and reads those again that have
  changed or whose types have.
- `run` writes none of these files, and what a source delivers there its lines `;; @` say, not the file. Both commands
  give the hint `W-HINWEIS-24` where a file is missing or cannot be read as what it is for the program (FILE-72): so
  `run` says before the show that a table has a fault.

#### What it keeps from one run to the next

What a program saves in a `Stored` is there again when `play` begins the next time, also after a crash (STORE-20):

```
(Stored besucher :type Int :else 0)
(let [n (stored besucher)] (when (fired? tuer) (Save besucher (+ n 1))) n)
```

- It lies beside the program in the hidden folder `.fugator/stored`, which has a folder for each program by the name
  of its file, and there in `besucher.fuga` or in the file behind `:file`. No rule says where the data folder of a
  project lies (STORE-10); a program whose file gets another name begins anew, unless its folder there gets that name,
  too. Two runs of one program at the same time write over each other.
- The files are text, one line for each `Stored` with its type and its value, much as a program writes them. Each
  takes the place of the old one only once it is all there, so that a crash leaves the old one or the new one. What
  was saved is written at once, and where a program saves again and again, once a second.
- The command says for each `Stored` that it has `found` something and in which file, and what is `left` there that no
  `Stored` of the program reads: perhaps it has another name now, and `:was` is missing (STORE-17, STORE-18). What
  lies under a name counts, in whichever file, and of two what was saved last (STORE-10): with another `:file` it goes
  on there. The engine takes nothing away, so the old file stays, as does one that no program needs any more, or a
  copy that someone has made.
- `:else` holds only where nothing lies (STORE-16). So a program does not begin where its `Stored` names a file that
  cannot be read, in a folder that cannot be read or behind a link to a folder, or where a value of another type lies
  under its name, such as a record that has got one more field since; it stops at the `Stored`, changes nothing, and
  the command names the file and what is wrong with it. Who takes that file away begins with `:else`. Of a file that
  cannot be read and that no `Stored` names the command says so, and the program begins.
- What lies there is read once, before the first tick. A version that comes while the program plays and cannot take
  what lies there, or what this run has saved, is not taken, and the old one plays on. So a type changes only together
  with the name.
- Where a file cannot be written, as the disk is full, the command says so once and tries again each second. The same
  holds for a path that leads out of the folder or through more than eight others. When the run ends, it waits up to
  three seconds, and says what could not be written (`missed`). A program without a folder and `run` keep nothing; one
  that a language model plays begins with what lies there and writes nothing.
- The engine keeps no sound, no text that is set and no `WriteImage`, as no sentence says what these are worth at the
  next start (#1108): a file with one in it cannot be written, and what else lies there with the same `:file` neither.
  A raster lies on the GPU, and no `Stored` holds it (STORE-07); a pool has no type that can stand behind `:type`.
- What lay there when it began, a recording says before everything else, a line for each `Stored` such as
  `;; @ 0 x :stored 0.5` (STORE-34), and with it `run` gives the evening again. Two values have no such line, as no
  expression of a program gives them at the begin: one with an `Id` in it, and a point of the wall clock. The command says so
  at what it has found, and there `run` begins with the `:else`.

#### What goes on after a restart

An island with `:resume true` or `:replicate :exact` goes on where it was when the program stopped (STORE-22 to
STORE-24), also when the engine or the computer broke off: with every cell and what its operators remember. `main` and the
other islands begin anew. Whoever reads a port of it gets the `:init` until it sends again, and a lamp is dark until
something sets it.

```
(defisland zaehler :tick 60 :resume true :out [(n Int :init 0)]
  (let [k (+ (prev k 0) 1)] (send k -> n)))
(port zaehler n)
```

- The command says of each such island that it has `resumed`. The show time goes on where it stood, not where it would
  be by now: `now` has not run while the program did not. Where nothing goes on, it begins at 0.
- An island that begins anew does so with the first tick of its clock from then on (STORE-33). The show goes on with the
  first one of `main`: what the others have to compute until then they compute at once, and what they send goes out once
  the devices are open.
- It lies beside the program in the hidden folder `.fugator/snapshots`, for each program under the name of its file, in
  four files by turns, so that one is always whole. It is written behind each tick of `show` as long as it is small. One
  that is larger than 32 kB is written down more rarely, once in a second or, from 4 MB on, a tick for each 32 kB, so that
  a disk has no more than 4 MB to do in a second. Between two of these a journal goes behind the last one (STORE-22,
  STORE-27): what the island has read in each tick from ports, devices, the wall clock and each `Stored`, where that has
  changed. The next start computes these ticks once more with it, to the same bit, and sends nothing of them.
- So where the engine breaks off, an island goes on with the tick behind its last one, and what it had sent it does not
  send again. Before a message goes out the tick waits until its journal is written, for two milliseconds at most: a disk
  that takes longer holds nothing up, and then what is still on its way to it can be lost. What goes there at once is what
  a tick of `show` has computed, 120 in a second, and then its messages go out: where the engine breaks off between two of
  them, the rest is lost, with an island of 240 ticks in a second those of two ticks.
- With a start the first of these stands there before the first message goes out, and the show begins that much later:
  some milliseconds, and two seconds at most where a disk does not answer. Behind a change of the program the show does not
  wait for that: where the first of a large state takes longer than the two milliseconds, what goes out until it is there
  goes out once more if the engine breaks off in that time.
- Where an island goes on before `main` can, as its last tick lies between two of `main`, it reads the wall clock as the run
  before had it and what stands in the files now, and from ports what they begin with.
- A journal takes no more than the state itself: where an island reads more than that in a second, or what stands in the
  file of a sound or a film, the state goes there as often as the disk has time, and after a crash the ticks since then are
  computed anew, with what comes in then.
- Every ten seconds the last file is brought onto the disk itself, beside the ticks. So when the computer breaks off, up to
  ten seconds are lost, and an island computes them anew.
- What was saved into a `Stored` within the last ten seconds stands there, too, as its own file is written once a second
  where it is saved again and again: after a crash it holds what the last tick has saved, and that comes into its file with
  the first tick (STORE-28). With the end of a run all of it is written.
- What lies there is the state as the engine has it, to the bit. Only the same engine reads it: another version begins
  these islands anew and says so for each (`missed`). What is to outlive that belongs into a `Stored`. The islands begin
  anew, too, with another `--size`, where nothing whole lies there, and one that holds a text set in a font or what
  stands in a file, as the engine does not keep these.
- A start that can do nothing with what lies there sets the last of it aside, in the file `aside`, and a later one that
  can goes on with that. So one start with another `--size` or another engine destroys nothing.
- A program that has changed goes on as well: the version before computes what it had still to compute, and the new one
  takes its place as in a swap, at the begin (STORE-29). Where it has no place for something, or the engine cannot go
  over to it, the version before performs (STORE-30): the command says that it is `swapped` from tick 1 on and why it
  has `kept` it, and `;; confirm` or `--confirm` lets go what is lost.
- Who takes the folder of the program there away begins anew. That is also the way out for a program that breaks off at
  the same tick again and again.
- A recording does not have that state, as no line of a script says it. Where the version before performs, it begins with that one.
- A program that a language model plays goes on from what lies there and writes nothing; `resumed` says so at `play`.

#### Pictures, films and sound

`fugator` itself reads no picture, no film and no sound: `play` says so of each source, and the program goes on as
without the file. `fugator-media`, built in [media/](media/README.md), takes the same commands and reads them,
plays what the program gives to an `AudioOut`, hears what an `AudioIn` does, opens the instruments for MIDI and the
cameras, and reaches NDI. What the engine does with them is the same for whoever reads them:

- `Image`, `Images`, `Video` and `Sound` are read before the first tick, those with `:preload :on-use` or `:on-cue`
  as soon as the program reads them (FILE-40), and again when they change, like a `File` above. A line of a script
  such as `film (Video :size (ivec2 1920 1080) …)` stands for each in the recording (ZS-10), so `run` knows without the
  files how large and how long they are and which picture belongs to each time. It does not know the texels.
- Where a picture was not unpacked yet when a tick read it, so that the one before it stood or none (FILE-06, FILE-24),
  the recording holds that as well, as an input of the tick: `film :late 26 :shows 25`, or `fotos :late "a.jpg"` of a
  folder (MEDIA-05). What stands is found out once in a tick of `show`, for all that read it there (MEDIA-06). No one can
  type such a line while the program plays with the file: which pictures are late the file says itself.
- A film that comes into a show that has begun long ago, with a swap or because the program reads it only then, is
  opened where the show is, and follows it until the first tick can read it (MEDIA-02). That holds for one that the
  program reads without a time; any other comes there as with a jump, and so does one that takes longer to unpack than
  it lasts. In the first tick the picture before the one asked for can still stand, and the recording says so.
- In a window one sees them in colour ([window/](window/README.md)), and there a GPU computes with them. `--pictures`
  writes only rasters of `Float`: a picture in colours it writes through a `generate` that takes a channel of it, as in
  `(let [c (sample a p.uv)] c.g)`.
- What a body of a raster reads of a source, such as `(sample (texture film t) p.uv)`, the CPU finds out before it
  computes the texels, as it is the same in all of them. It does so for each branch of the body, so a film with
  `:preload :on-use` is also read where no texel takes its branch yet. Where each texel, each round of a loop or each
  element of a pool asks for another picture of a folder, as in `(texture bilder p.px.x)`, all pictures of the folder are
  loaded, and each texel reads only the one that it asks for. That holds for a folder with up to 256 pictures, or 32 where
  a loop keeps such a picture from round to round, and as long as those of all such folders of a tick have up to
  67,108,864 texels together, which is 32 pictures on rasters of 1920 x 1080. With more of them, and where each texel asks
  for another name or another time of a film, the body has no kernel: the CPU computes it texel by texel and loads what it
  shows, and a GPU stops (`GPU body without a kernel`, #564, or at a loop `larger kernels than the engine counts`), so a
  program in the window ends there.
- A voice at an `AudioOut` is what one `audio` of the program gives, the n-th time for the n-th voice (FILE-12,
  FILE-96); in the body of a `for-each` each element counts for itself, also where the `audio` stands in a `fn` outside
  that the body calls. Over a swap it goes on where the new version gives the same sound to the same output: first each in
  the element with the same key, then all that are left in their order (MEDIA-01). Where the name now stands for another
  file, the voice ends and a new one begins.
- A picture of a file, a film or a camera is held in binary16, as it was unpacked, or in the blocks of a film in HAP until
  someone reads it here ([media/](media/README.md), "How long things stay"). It becomes rows of `Float` only where the CPU
  computes with it: 3 to 4 ms for one of 1920 x 1080 texels with four threads, measured beside other work. A GPU
  takes it as it came ([gpu/](gpu/README.md), "What goes up and what comes back").
- What an island in the clock of samples gives to an `AudioOut` is heard sample by sample (DEVICE-76): `play` hands on
  what it has computed for the time from one tick of `show` to the next as soon as the tick has it, and says when each
  sample lies. Where a tick of the island gives nothing to the output, it is silent there (DEVICE-64). Under `Panic`
  the samples go on in silence, from the middle of a block on if it begins there (CUE-49). An output with
  `:tick (block n :of f)` is not modelled (box `sound-types` in `86-devices`).
- `(audio q)`, `(audio q t)` and the `audio` of a track give such an island one sample in each tick, on the left and on
  the right (FILE-19, LINE-18): the one at the time `t`, which may go on at any pace, back, or stand still, and of two
  the earlier one (FILE-07). They are counted at the rate of the island, so a file with another one is first brought
  to that, as a device does it for a voice; no sentence says whose rate counts, nor whether it is silent where `t`
  stands still, as a voice is (#1107). In the model all of this is silent, and `run` and a recording have only the
  length of a sound. So `run` gives what the program makes of silence. What is not unpacked in time is silent too
  ([media/](media/README.md), "What it plays").
- A film of 1920 x 1080 texels that a program shows as it is keeps its time on four processors, with
  `fugator-media play` as long as nobody asks for the pictures, and in the window but for a tick here and there, not
  counting what it takes to draw there, which was not measured. What computes over all its texels does not keep its
  time on the CPU: `(sample (texture film t) p.uv)` in a `generate` of that size takes some 50 ms, three ticks. A
  `sample` at one place takes no time to speak of. A program that is too slow leaves out ticks (`68-lag`).
- An `AudioIn` says in each tick of `show` how loud it was since the one before, at its loudest channel (DEVICE-18,
  DEVICE-19). A device hands on many samples at once, some every ten milliseconds, and so the engine keeps as many
  back: `level` comes some 10 to 20 milliseconds later by that, but in every tick, also in one that is late. Only where a
  program stays behind for more than four seconds does one tick take all that is left over, so that `level` is of now
  again. The recording holds each `level`, 120 lines in a second (ZS-10).
- At the output `audio` of an `AudioIn` each tick of an island in the clock of samples reads a sample of its own
  (DEVICE-20, DEVICE-21), and so `(output boxen (* 0.5 (port mic audio)))` is a microphone at half its loudness. Before the
  ticks of the island that begin with a tick of `show` the engine asks for their samples. They were heard a little
  earlier, as those of that time are still to come ([media/](media/README.md), "What it hears"); no sentence says how
  much, and a program cannot ask for it. Where the microphone is gone for the program, it is silent there (DEVICE-43), and
  so it is in the first tick after a swap that opens another one in its place (DEVICE-54). In the model it always is, and
  a line of a script has no sound. So the recording does not hold what was heard, no more than the pictures of a
  camera, and `run` gives of it what the program makes of silence. With `:read :all` it brings no events, there as here,
  as nobody sends a sample (PORT-03).
- `play` says of each source whether it is open, how large and how long it is, or why it cannot be read, and of
  each output for sound, microphone, instrument, camera, timecode and device for NDI, which one it is and how it goes.

#### On several computers

One computer leads, and others show the same at the same time, each on its own projectors:

```
fugator play show.fuga lib/ --size 1280x720 --lead
fugator play --follow 192.168.0.10 pictures/
```

- **Who does what.** All devices hang on the leader: it hears MIDI, OSC, keys and sensors, and it alone sends light,
  sound and messages, reads a `File`, keeps what is `Stored`, and writes. A follower gets from it the program with its
  modules, `--size`, `--mode` and all that comes in, computes every tick itself, and shows the outputs. A line on the
  standard input of a follower goes to the leader and counts for all; one that has not come back from there after six
  seconds, as when the connection has just broken, it tells. In Fuga nothing of this is to be seen: which computer shows
  which output no program says yet (box `cluster`).
- **The same bits.** What comes in counts with the same tick everywhere, as in a recording (ZS-10). The wall clock is
  that of the leader. So the values are the same to the bit as far as the computers compute alike: on the CPU they do,
  and two graphics cards may round a `Float` otherwise ([gpu/README.md](gpu/README.md)), which grows where a picture
  goes into the next one. Take the same Fugator for all, from one build: where the engine itself is another one the
  leader says no, but it does not see whether what reads pictures or computes on the graphics card is.
- **The same time.** A follower asks the leader again and again what time its show has, and takes the quickest answer.
  Two commands on one computer told each tick within 0.3 milliseconds of each other. What a network between them and
  the clocks of two projectors add, only real computers can show; projectors do not change their pictures in the same
  moment.
- **All leave out the same ticks.** Where the leader does not keep up, all of them leave out what `68-lag` says of a
  computer that stands still, and its recording has the line for it (`:stands`). The followers have to hear of it before
  they compute those ticks, so the leader says it four ticks of `show` ahead: for as long as it will be late by then, if
  the ticks until then take as long as the last ones or, where those were quicker, the ones before them. Where it will
  have caught up before the next picture behind that, or all but a sixtieth of a second, it says nothing and no picture
  is lost. So a `main` whose pictures take too long is some of them late, where a computer alone is one late, and shows
  about as many as a computer alone. All wait for an island whose tick takes long, also where a computer alone would go
  on beside it. Another version is said at least 50 milliseconds ahead, and from then on nobody leaves out a tick until
  the next picture behind that, with which it comes; so a leader that is late gets later still until then. A follower
  that is slower than its leader leaves out nothing of itself: it falls behind, and catches up as soon as it can.
- **The screen of the leader** gives the time in which the pictures of the show come, with or without a `:rate` (LAG-21,
  LAG-23); where it has none, as with `play` without a window, that does `:rate`, or there are 60 a second. A follower
  shows the same ones on whatever screen it has. Where another version is seen on another screen first, all go by that
  one about five ticks of `show` later.
- **33 milliseconds.** With `--lead` what comes in counts four ticks of `show` later than without, for the leader,
  too, so that it is with the followers in time. Where the network is slower, a follower is late and catches up.
- **The end** comes with the same tick everywhere: the leader says it four ticks of `show` ahead, and goes on until then.
  Where it has `--ticks`, the others have as many. Where it stops at once, for a fault or since its window is closed, the
  others may show a picture or two more.
- **Another version** takes its place in the same tick everywhere, once each follower has read it. Whoever takes
  longer than two seconds is not waited for, and no more is one that has said nothing for four. One that cannot go over
  with the others says so, and begins the show anew.
- **Late, or cut off.** A follower that comes in the middle computes the show from its beginning, as fast as it can:
  eight seconds of a small program took it 0.06 seconds. A program whose pictures take most of a tick takes about as
  long as the show has gone on, so start the followers ahead of it. Where the connection breaks, the picture stays,
  and once it is there again the follower goes on from where it was. The leader keeps the last 512 MB of what it has
  sent for that, which without anything from outside is weeks; for a show that has gone on longer nobody can come
  late. A follower ends with the show; where that is gone because the leader has started another one, it begins with
  that, and before there is a leader it waits for one.
- **Pictures, films, sounds, fonts and models** do not go over the network: copy them, with their folders, to each follower,
  and name the folder that takes the place of the one in which the program lies. A file that is missing or another one
  is told; of one longer than a megabyte the length and sixteen pieces are looked at. Put another file at the followers
  first, above all a font: the size of a text is a value like others. While a follower catches up, its films lack pictures, and what a program keeps of them can then be
  otherwise.
- **Of a figure** out of a model file the leader sends all numbers but those of its triangles, as a recording has them, so
  that all compute the same whatever lies at a follower: 32 bytes for each posture of a joint, such as 2.4 MB for 69
  joints over 18 seconds. Its triangles and pictures come from the file of each computer. While that is missing, or
  gives another figure, also because a picture beside it is missing, the figure is not shown there.
- **Not there.** The picture of a camera and what a microphone hears do not reach the followers, which the leader says
  once: as if nothing came from them. When the leader fails, no other computer takes its place. What someone does with
  keys, fingers and the mouse on the picture in the window of a follower counts nowhere.
- **Whoever is in the network** can follow without being asked, gets the text of the program and can turn its
  Controls. Use it only in a network of your own. Without `--lead` no port is open. It is 7341, or the one that
  `--port` names, and the firewall of the leader has to let it through; Windows asks at the first time.

#### In which mode

`--mode` says whether someone works on the program, `develop`, or whether it is a `rehearsal`, a `show` or an
`installation`; without it `develop` holds. As yet three things hang on it:

- Only in `develop` something may go out that hangs on what is unfinished, on a hole or on a `match` or an `xfade` that
  lacks a case (MATCH-08). Elsewhere such a program does not begin, and such a version does not take the place of the one
  that plays: `what goes out hangs on something unfinished`, with the word and the line of the first. The text alone
  decides that, before the first tick and whichever branch a tick takes (`src/check/hanging.rs`): from what a value is
  computed that goes to an output, a device, a port or a `Stored`, and what decides whether it goes there. In a
  `sequence` that is all that it must get past before, also in the forms that it goes through step by step (STEP-05,
  STEP-30, STEP-31, STEP-57). What stands under a name that nobody reads or in an operator that nothing calls may be
  unfinished in every mode, and so may the value of `main`: it is only a look at the program (TICK-01, FAIL-37), also
  where a program without an output shows it on the wall or writes it with `--pictures`.
- In `show` and `installation` a file or a folder is read anew only with `:watch true`, elsewhere unless `:watch false`
  stands there (FILE-66, FILE-67).
- In `develop` a picture stays on the wall until another one comes. Elsewhere it goes to what stands behind its
  `:fallback`, and in an `installation` without one after 30 seconds to black (FALLBACK-09). Only the window has a wall
  ([window/](window/README.md)): what `--pictures` writes and what a tick gives is what the program gives.

A lamp follows its `:fallback` in every mode (FALLBACK-10). Of what else hangs on a mode, one thing is not there yet: a
lost GPU is opened again (GPU-87), where the engine stops now in every mode.

#### Changing it while it plays

Save one of its files, and the program goes on as the new version once that has been read, from a tick of `main` on: with
its state, as a swap keeps it (chapter `69-swap`), and with each Control where it was moved to (SRC-16) and
what `show` sent of it last (SRC-24). A file that comes into a folder that was named, or leaves it, counts as
well. This is the swap that a block with a line `;; === swap k` rehearses, and `run` gives such a block the
same values.

What cannot take its place does not end the run. The old version plays on, standard error says `kept` with
the reason, and the next time a file is saved is the next try:

- The new version has an error: its findings stand behind the reason. A file that cannot be read, or that has
  become empty, is no version either.
- It has no place for something that the old one holds, such as a counter whose name is gone (SWAP-12,
  SWAP-14) without a `Moved` that says which name it has now. It waits: the line `;; confirm` on standard input takes it and lets go what is lost, and
  `--confirm` says so beforehand for every version of this run, also for the one with which it begins. A line that came before the loss was told is
  refused. The agent that changes a program does not decide this for the one who plays it.
- The engine stops at it, in the swap or in its first tick. It does so where the model that judges it
  (`spec-commit`) does, and at what its list of reasons names, such as a port that comes back with another type (`fault of
  the model`, #796).
- It could read messages that the run has dropped, as no island of the old one could read them any more
  (`messages that the engine has dropped`). The run keeps what was sent in the last second at least, as long
  as that is no more than half a million messages; so this takes a longer `:offset`, a slower island, or very
  many messages.
- It brings a `Stored` that finds something that it cannot take, of this run or of one before ("What it keeps from one run to the
  next").
- The program ends while it is read. Or the engine itself fails at it, which is a fault of the engine; what it says of
  that goes to standard error.

A thread of its own reads and checks a version while the old one plays on, looks for its files, and gets ready what
the swap has to know of the two texts. One of 965 lines (52 KB) takes its place about 70 ms after that began; what is
saved meanwhile comes behind it. The tick of the swap itself takes what the old one holds and computes the first tick of
the new one before it takes it. That is half a tick more than otherwise here: with `play` on four cores one tick was up to
20 ms late, where it was up to 190 ms late when the ticks waited for all of it. A version whose first tick takes long
holds up the old one, also when it is refused then. Each version that was read stays in memory, about 30 to 50 KB for
one of 20 KB.

The command looks at the files 20 times a second and reads one once it stands still between two looks. A
program that writes a file in pieces, with a pause between them, had better write another file and give that
its name: the first piece can be a version by itself, and with `--confirm` it lets go what the whole still
needs.

`--record` writes each version behind a line `;; === swap k`, with `confirm` where a loss was let go. If
nothing came in meanwhile, `run` computes the recording again. With lines `;; @` as well, also those that set the
wall clock, it does not yet, as ADR-0091 refuses a script beside several versions (#810); the recording holds both
all the same. The recording can lie in a folder that was named: while it plays it is none of the modules there, and
the next time neither, as it has all modules of the program in itself. Only that of a program of one module is a
module like any other, so where another program uses that one, the recording belongs in another folder.

#### What is told

With `--json` each thing that is told is one line of data, in the order it happens:

```
{"findings": [{"code", "file", "line", "error"}]}
{"took", "at", "after"}
{"refused", "reason"}
{"device", "open" | "gone" | "closed"}
{"heard", "at", "after"}
{"lasted", "at", "after"}
{"found", "file", "not_recorded"}
{"resumed"}
{"left", "file"}
{"behind", "computes", "of", "a_second", "takes", "has", "where", "longest", "waits_for", "which_takes", "since_swap"}
{"keeps_up"}
{"missed", "device", "reason"}
{"lost", "after", "reason"}
{"dropped", "file", "line"}
{"moved", "to"}
{"put_out"}
{"tick", "value", "effects", "picture", "no_picture", "dark", "late"}
{"swapped", "findings"}
{"kept", "where", "findings"}
{"stops", "where"}
```

`findings` stands first and once, with what a hint for a swap or a `Stored` with another name says of the program that a
restart goes on from (STORE-29); where one is an error, nothing follows. `at` is the tick of `show`, 120 in a second,
and `after` the number of the last tick of `main` before it, 0 before the first. `device` is the name of one, with what
it is `open` as, why it is `gone`, or that the program no longer has it, `closed`. `heard` is a line that came from a
device or from the computer, as `took` is one that was typed: what its clock shows, that a picture was not there in
time, how long it stood still, and how many pictures its screen shows. `lasted` is the line that says for how long a
tick of an island has computed while others went on; it comes once that has ended, and `at` and `after` say when it
began. `found` is the name of a `Stored` with the `file` in which a run before has left something for it, `not_recorded`
where no line of a recording can say what; `left` is one that the program does not have, `resumed` an island that goes
on, and `missed` a message that nothing was taken of. `behind` is an island that leaves out ticks: it `computes` so many
`of` those that it has `a_second`, `"ticks"`, `"pictures"` or `"blocks"`; one `takes` so many milliseconds and `has` so
many; `where` is the place in the program that takes `longest` of them; `waits_for` is another island whose ticks hold
it up, `which_takes` so many milliseconds of each second; and `since_swap` the number of the last swap before it began.
`keeps_up` is one that leaves out none any more. `lost` is the file of the recording once nothing can be written into it
any more, and `after` the last tick in it; that standard output is lost can only stand on standard error. `dropped` is
an expression that had no value, or one that is not finite, when a cue, a control of the desk or a `Send` asked for it,
so nothing came of it, and where it stands (CUE-65). `moved` is a Control whose fader a cue has moved since the last
tick, and `to` where it stands now. `put_out` is `true` once `Panic` is on and `false` once it is off again: whoever
shows the pictures shows black from then on, whatever tick comes next. `dark` stands at a tick only while `Panic` is on,
whose picture is black then.
`tick` is the number of the tick of `main`, counted from 1, and `late` stands there in milliseconds, only where the tick
was late. `swapped` is the number of the first tick of a new version and `kept` the reason why the old one plays on; the
findings beside them are those of the new one, and `where` is a place in it. Without `--json` the ticks are the lines
that `run` prints, and what was refused, missed, lost, dropped, swapped, kept or late, how it is with a device, and why
there is no picture, stands on standard error; what was heard does not, nor what a cue has moved. The same comes from
`fugator::command::perform`, and without a clock from `fugator::play`.

### For a language model

`fugator mcp shows/` lets a client of MCP, the Model Context Protocol, run and play programs and look at
their pictures (ADR-0120 sentence 4). In Claude Code, for one, this adds it:
`claude mcp add fugator -- PATH/fugator mcp shows/`. What a rule says, the server of the specification
answers (`model/mcp_server.py`); both speak the same revisions of the protocol, on standard input and
output, and call the same things by the same names.

| Tool | Takes | Does |
| --- | --- | --- |
| `run` | `program` or `file`, `others`, `size`, `ticks`, `pictures` | what `fugator run` does, with the pictures of up to eight ticks, or else that of the last one |
| `play` | `program` or `file`, `others`, `size`, `record` | begins what `fugator play` does, beside the server; one program plays at a time |
| `send` | `lines` | gives the program that plays its lines, and says of each what became of it |
| `swap` | `program` or `file`, `others`, `confirm` | gives the program that plays a new version, and says whether it goes on as that or why not |
| `look` | | the last tick of the program that plays, with its picture, which is black while `Panic` is on (CUE-49); a `(Panic)` that `send` has just taken counts from the end of its tick of `show` on |
| `nodes` | `window`, `by`, `most`, `line` | what the expressions of the program that plays give and cost, those first that take longest; without one, or with `window`, those of the show in the window of this computer |
| `stop` | | the same, and ends it |

- The data of an answer are those of the command line with `--json`, as text and as `structuredContent`,
  but a value is cut off after 4000 characters, and in the answer of `run` ticks that show the same, one
  after the other, are one entry whose `times` says how many; what is left out of a value that is cut short
  can differ in them. A picture stands behind them as an image in PNG, and the data call it `image 1` and so
  on. `no_picture` stands at the ticks whose picture was asked for, and else at a raster that is none, such
  as one of `Int`.
- A program that plays opens its devices, as `fugator play` does. `devices` says at `play` and at `look` how it
  is with each, `missed` which messages came that nothing was taken of and which expressions gave a cue nothing,
  `resumed` at `play` which islands go on, and `lost` that the recording has ended, as its file takes no more; the
  program goes on.
- `plays` says whether the program goes on. Where it does not, `stops` says what the engine lacks for it,
  and `problem` what else ended it, such as a recording that cannot begin.
- `nodes` gives the same that the graph in the window shows ("What the expressions cost", below), in milliseconds and
  bytes in a tick of `main`. It waits about a second the first time, as nothing is measured before someone asks, and the
  program goes on to measure for ten seconds behind the last question. The show in the window can only be read, and only
  by programs of the same user on the same computer: the window listens at an address that no other computer reaches,
  and writes how to find it, with a secret word, into a file that only this user can read (`src/sight/beside.rs`). Of
  several windows the one answers that was opened last of those in which a program performs. A time that is an estimate
  has `estimate` or `whole_estimate` beside it.
- A `program` is the text itself. A `file` and the `others` are named in the folder that the command was
  given, and so is the new file of a `record`; what lies outside of it, also behind a link, is neither
  read nor written. That is asked each time before a file is opened, also for a film or a sound that plays.
  Without a folder there are no files. Only the modules that every program finds, in `my-nodes` and `nodes` beside
  Fugator, are read for a `use` wherever they lie: who put them there means them for every program.
- `run` computes up to 600 ticks, and after twenty seconds it begins no other one of `main`: the answer
  then has those that are done, and `stops` says that the time was over. A `size` has up to 4 194 304
  texels, as 2048x2048 has, and a picture with more of them is not given.
- Each `run` and the program that plays are computed in a process of their own (`fugator mcp --apart`). A
  call without an answer after thirty seconds is ended with its process, and so is what plays where the
  call was for it. A program that takes all time or all memory costs only its own call in this way.
- An answer comes when the tick that is being computed is done, and one after the other. When the input
  closes, the server answers what it was asked before, and ends with all its processes.

### The graph of a program

`fugator graph show.fuga show.html` draws the nodes and wires of a program from its text, without
checking or computing it, and writes a page that shows both beside one another: a click on a node
lights its place in the text and the wires at it, and a click in the text the node that stands there.
The ending of the file says what it gets: `.html` the page, `.svg` the picture alone, `.json` the nodes,
wires and places as data. Without it the page goes to standard output.

- It shows what is written and changes nothing: the text is the truth, and the same text gives the same
  graph. A program with errors, holes and unknown names has one too, as long as it can be read.
- Nodes that one has moved in the window (`window/README.md`) lie where one has put them. Their places
  stand in a file beside the program, `show.layout.json` for `show.fuga` (ADR-0158, `src/graph/places.rs`),
  each by the name of its node: `bild`, `defop weich > t` for one in a definition, `licht (weich)` for a call
  without a name that stands in the text of `licht`. As soon as one node of a region has been moved, all in
  that region have a place. Those one has moved stay, a new one comes beside what it belongs to, and the
  others make room only where they must. A line that goes and comes back finds its nodes where they lay,
  or near there where something else lies there by now, and so does anything else that gets the name. The
  file says nothing of the program, and where it is missing or broken the graph lays itself out.
- A call is a node, what it computes leaves it at the bottom, and values that stand in the text stand in
  the node. A name in a `let` is written under its node. A form with a body, such as `for-each`, `fn` or
  `match`, is a frame around the nodes in it, and what it takes from outside comes in at its upper edge.
  An `if` or a `cond` whose values are all names or stand in the text is a single node.
  A `prev` gets the value of the tick before by a dashed wire, which leads back up where it closes a
  circle.
- A `states` has its diagram in it, made from its text alone (`src/graph/machine.rs`, `src/graph/diagram.rs`): a
  box for each state, and for each line an arrow from the state of its group to its goal, whose words stand in
  the box it leads away from. One pattern that stands for others is the box around them, as `(Show _)` around
  `(Show (Intro))`, so its lines are one arrow each and not one for each state; where two patterns overlap,
  what both stand for lies in one of them. A line for every state leads away from the diagram itself, and one
  with `back-to` is dashed. Where a goal is computed, as in `(Stufe (+ n 1))`, the line says it in words, and
  one whose goal only shows while the program runs ends beside the boxes. Long words end with `…`.
- A `Timeline` has its score in it (`src/graph/timeline.rs`, `src/graph/score.rs`): a row for each track over
  one scale of time, which begins with 0 or with the first time of all before that, the loops as stretches above
  and a line for each marker. Each Key whose value is a number in the text has a point at its height, and the
  value goes from one to the next as it does in the program, in a line, with a curve or in steps; one whose value
  is computed or is no number has a line over the whole row and no height. A value stands beside its Key, and a
  Clip is a bar with its name; where there is not enough room for them they end with `…`. A Clip that ends before
  its fade is done shows as much of that as there is. What is written in another way than the rules say stands
  below as its text, as does a Clip among Keys or one from before the Clip that the text has before it.
- While a program runs, a host that looks into it (`Host::looks` in `src/play.rs`) gets with each tick what there is to
  see: which state each `states` holds, since when, and which line it took last, and where each `playhead` stands.
  Nobody gathers it where nobody looks. `src/graph/live.rs` makes marks of it that lie over the drawing: the box of
  the state in a bright line with its time, the arrow of the line that was taken bright for a moment, and a line
  over all tracks for each head. A `states` that is closed says its state in its node, and an open one does so where
  no box of its diagram stands for it, as with a goal that is computed.
- Such a host can also ask what the expressions give (`Host::watches`). Ten times in a second of the show, or less often
  in a large program, it then gets a short form of each value that the text has (`src/glance.rs`): a number, the fields
  of a record, the first elements of a list, how large a raster is, or why there is no value. What several calls or
  elements compute is one entry with how many there are and the smallest and the largest number. Between two looks it
  notes events, a `Bool` that was true, and what is computed so seldom that the looks do not meet it, as far as the
  walk goes through these ticks. Looking changes nothing of what the program gives, to the bit, and keeps no state
  (`src/compute/glances.rs`). While someone works on the program, the walk computes a tick that is looked at, node by
  node and nothing ahead of it, and up to 65 536 steps in a tick, those of some 250 expressions, also the ticks in
  between. In a larger program these go as they do without a look: what is there for only a moment then can be missed.
  What stands is computed once more if no look knows what lies in it: at most 262 144 steps in a tick, nothing that a
  kernel computes or that has texels, and it counts towards no limit. In a show and an installation nothing is computed
  for a look, so there one sees less. Where some places of an expression are not known, the entry says that there may
  be more.
  Of an island that ticks more than 1000 times in a second nothing is told, nor of what runs on the GPU.
  `src/graph/values.rs` makes a word beside the output of each node of it, and the lines that say more of one.
- **What the expressions cost** such a host can ask, too (`Host::measures`). Then some ticks of each island are measured,
  a few in a second, never one that is looked at for the values, and twice in a second it gets what they
  took (`src/cost.rs`): of each expression how long it takes on the processor and on the graphics card and how long it
  waits for that, by itself with what it calls, and with all that stands in it; how many bytes it hands on; and how many go
  to the graphics card for it and back. All of it is a mean for a tick of `main` over the last second or so. The clock
  is read where the walk goes from one expression to the next. A plan, a formula or a kernel is timed as a whole and
  divided by how many of its steps come from which expression, where a function that is rounded once counts as sixteen:
  that is an estimate, and each such time says so (`Takes::is_an_estimate`); that of the whole is none. A plan in which
  loops run is gone through once more for that, beside the time that is told. What belongs to no expression, such as
  beginning and ending a tick, stands by itself (`Costs::cpu_beside`), so that with it the parts are the whole. A measured
  tick is computed as any other one: while someone looks at the values of a small program in `develop`, it is walked in each
  tick, and then the times are those of the walk. A graphics card says itself how long each pass took, some ticks later, and the CPU does not wait
  for that; one that cannot say it has no time. Measuring changes nothing of what the program gives, to the bit
  (`tests/measuring.rs`). Where nobody asks, it costs no time that one could measure. With it, 1000 bindings in a chain took
  21 instead of 16 µs in a tick here, and 1600 calls 98 instead of 71 µs; of programs whose time goes into rasters or
  long lists nothing was to be seen. `src/graph/costs.rs` makes the words at the nodes of it.
- A word of the library is the same one behind the prefix of its module, `m/Timeline` behind `(use media :as m)`
  (`src/graph/prefixes.rs`): what it is, which wires it has and what a gesture does with it is the same, and only its node is
  called as the text writes it. Where a module of the program has the name of that of the library, or the text gives the name alone to
  something else, a call with the prefix is a call like any other.
- A call of an operator says whether state is kept in it (DEFOP-19) and what it reads from outside
  (PURE-51), and each effect has its number in the order of its definition or island (EFFECT-14). Of an
  operator that is called by a name from a `let` or a parameter it says none of this.
- It says what a hand can do there, for whoever shows it, such as the window: which end of a wire lies at a point
  and where one can let go of it (`src/graph/touch.rs`), what of the text that changes (`src/graph/hand.rs`), which value or
  name one can type anew at a point, and where the field for it stands (`src/graph/typed.rs`), and
  which node of the graph after a gesture is which of the one before (`src/graph/same.rs`), so that each stays where
  someone has put it. A wire goes in where its value is seen, in the region where it is computed or one within
  that. It goes in nowhere at the names that a `states`, or a node that stands as its text, reads in several places.
- It says which part of an open score lies at a point, such as a Key or the end of a Clip, where that comes to stand
  when a hand moves it, and what of the text that changes (`src/graph/slide.rs`): the numbers of its time, with those
  of its end where that goes along, and the value of a Key where that is a number. No Key and no Clip passes another
  one of its track (LINE-06), also none that is not finished yet, and no loop another loop (LINE-25). Where whoever shows
  it wants that, it gets the time of something else near the hand instead of one in steps (`src/graph/snap.rs`). Where the
  beginning of a Clip moves alone, `:from` goes along, so that the source stands where it stood at each time (LINE-16),
  but not for an `Image`, in which no time goes on; how a Clip comes and goes is a part of its own, and so is the way
  to a Key, which turns from one curve to the next (LINE-13). `src/graph/put.rs` puts something new there, a Key, a
  Clip, a loop, a marker or a track, and takes a part out, but not the last one of its track (LINE-05), not the last
  one of all, and no track and no marker that the program reads.
- It says which nodes one can add at a place (`src/graph/offers/`): those of the library, by topic, and the `defop`
  that are seen there. At a wire it holds only those that fit, which is what the checker says of the program with each
  of them in it, on up to half of the processor: a node fits where no error comes with it and it has none itself. The
  types of what a node takes and gives come from the checker, too; the list itself says only the names of the inputs.
  They spare it the questions about nodes that cannot fit. It holds the nodes of modules, too, that the program does not
  use yet and a `use` would find (`files::beside`, `src/graph/offers/beside.rs`): who takes one gets the `use` in the same
  change, with a prefix where one of its names means something there already, and the module comes into the program.
- It says with which words one can go on that somebody types (`src/graph/offers/words.rs`), also where nobody can read
  the text yet: the names in the same form, what the program defines, the library, and behind a `:` the keywords of the
  form around it, but no values. Those that neither the checker nor a device nor the list of nodes says by itself stand
  in a table there.
- It says where each error of the checker stands in it (`src/graph/wrong.rs`): at the wire that comes in there, at
  those of a circle (CYCLE-01), or at a node. The checker names a line, so it is asked about a text in which each
  expression begins a line of its own.
- Of a block with several modules or versions it draws each by itself, one under the other.
- An expression stands as its text in one node where 80 others lie around it, and so does a definition
  where an expression belongs.
- Its colours, lines and letters all stand in `src/graph/look.rs`, and `src/graph/drawing.rs` says which marks
  a graph is made of; the picture, the page and the window (`window/README.md`) draw those.

## Where a new part of the language goes

A part gets a file of its own in each of the three folders, or a place in one of the files above,
and one arm in each walk. The arm calls into the file of the part; only what is a single line may
stand in the arm itself. In this order:

1. `scope/`: `Walk::enter` (`scope/mod.rs`) calls a method that reads the form, gives its node a
   [`Role`](src/scope/mod.rs) and puts what stands in it on the stack of the walk. A form with a
   head gets an arm at its head, a literal in square or curly brackets one at its bracket, before
   the head is asked for. A role holds the numbers of the nodes it needs, so that the other two need
   not read the form again. A form that is not written as its chapter says goes to `Walk::broken`
   (`scope/unknown.rs`), with the parts of it that are still read. What brings state calls `Walk::site`
   (`scope/purity.rs`), and counts in `scope/eager.rs`; what the hints on `reset-when` and `every-when`
   reach counts in `src/hints.rs` and `src/calls.rs`, and whether it is small in `scope/small.rs`.
2. `check/`: the role in `Checker::leave` (`check/mod.rs`) calls what gives the node its type, once
   everything in it has one; what must be known before that has an arm in `Checker::enter`. A type that is
   made of others, such as a list or an option, is a new `Name` in `check/types.rs` with its arguments; the
   walks over types go over the arguments and need nothing new. Compare two types with `Types::fits`, never
   with `==`, which compares their numbers in the table. What depends on a type that is not known yet is a
   new `Later` (`check/waiting.rs`). A type that a signature names is one of `Declared` (`scope/defop.rs`):
   `Walk::declared` reads it, `lacking_type` gives up the reason to stop there, and it gets its type in
   `Checker::declared` (`check/mod.rs`).
3. `compute/`: a node begins once what decides about it is computed (`begin_…`), names what it
   needs (`needs_of_…`) and is computed (`compute_…`). `begin`, `needs` and `compute` in
   `compute/mod.rs` get an arm each, as far as the part has something to say there; the compiler
   does not ask for these. A new kind of value is a variant of `Data` (`src/column.rs`); the
   compiler asks for it wherever lanes are taken apart, and at `=`, all in that file, and in `src/column/bytes.rs`. What lives
   from one tick to the next is a map of `Cells` (`compute/cells.rs`), found by instance and place
   and taken away in `Cells::take_away`; `compute/swap/` says where it goes in another version.
4. `src/part.rs`: the heads that the engine now has leave their reason to stop. What the part still
   lacks keeps one, and what no rule says gets one with the number of a question (`AGENTS.md`
   rules 5 and 26); the comment at the top of the file says what it is about. Where one node gives the
   reason, `Walk::open_at`, `Walk::unstated_at` and `Checker::leave_open_at` keep it, so that a command can
   say the word and the line.
5. `conformance/stops.txt`: the line of a reason goes once no compared program needs it, as the
   comparison then demands (ADR-0054 sentence 7). So does a line of `conformance/device.txt` once the
   part has its kernel.
6. `tests/`: a file for the part, with relations every answer keeps and no expected value
   (`AGENTS.md` rule 30).

A definition on the top level, such as `defrecord`, needs more, as the program may use its names
before it stands there:

- `Walk::gather_definitions` (`scope/definitions.rs`) goes over all definitions before the walk and says what
  each name means ([`Meaning`](src/scope/definitions.rs)), also that of a definition with a finding;
  `Walk::define_types` (`scope/record.rs`) then reads the records and the enums. `Scoped::main`
  (`scope/mod.rs`) leaves the definitions out of `main` (TICK-03).
- `Walk::enter` asks for that meaning before it asks whether a call on the top level is a declaration,
  because its head has a capital letter (TICK-05).
- `Declared::of` knows the built-in types, which no definition hides (MOD-31), and
  `Declared::of_the_library` those of the library, which one of the program hides (MOD-30).
- A type with a name is `Name::Defined` with the number of its definition in `Scoped::types`. So a
  record that holds a list of itself has no end to reach.
- What needs the types of the fields, such as a field path or `with`, waits as a `Later` until the
  type of the record is known (`check/record.rs`).

The order in which a walk looks counts where a program has more than one finding or reason to stop,
as the first reason is the one it stops with. So a change that only moves code leaves the output of
the comparison as it was, to the byte.

## Checks

In this folder; Cargo builds into `target/`, which git and `risk` leave out:

```
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo run --locked -- run PROGRAM --ticks 4
```

The comparison with the model is described in [conformance/README.md](conformance/README.md). At
GitHub, `.github/workflows/engine.yml` runs all of it on Linux and Windows, each on x64 and ARM, and
on macOS on ARM, for every pull request that changes something here.

Whether anything would notice a mistake here is asked each night on `main`:
[mutation/README.md](mutation/README.md) (ADR-0137).

## How long a tick takes

```
cargo bench --locked --bench ticks
```

prints for each program in `benches/programs/` how many milliseconds the CPU takes for a tick of it, the best and
the middle one of nine runs, and which Rust built it. It is a report and no check: nothing passes or fails by a
time, no pull request waits for it, and at GitHub it does not run. It takes a minute or two.

What does not hang on the computer is counted each night at GitHub, on `main` and for the same programs: the
instructions and the memory that the engine needs for the first tick and for each one behind it. An issue names what
needs clearly more than before ([speed/README.md](speed/README.md), ADR-0194).

- Reading and checking a program do not count, nor the first ten ticks of a run.
- A program is a file `*.fuga`: one more in that folder is measured too, and
  `cargo bench --locked --bench ticks -- FILE...` measures these files instead, from this folder on. What a program
  gives stands nowhere there (`AGENTS.md` rule 30). Where the engine does not compute one, its line says why.
- What a program there computes should hang on state, so that it is still computed in each tick where the engine no
  longer computes what has not changed (INCR-06).
- Times are compared on one computer only, and there rather by the best run than by the middle one, which grows with
  what else the computer does. For a change that means: measure `main` and the change right after each other.
