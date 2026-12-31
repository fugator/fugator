# engine/gpu

The part of the engine that computes on the GPU, and beside the one for the window
([../window](../window/README.md)) the only one that depends on wgpu
([ADR-0117](../../docs/decisions/ADR-0117.md), [ADR-0154](../../docs/decisions/ADR-0154.md)). It grows beside the part for the CPU and computes
only what that part already computes ([ADR-0119](../../docs/decisions/ADR-0119.md)), and it draws only what that part
already draws (ADR-0184). It opens no window.

It is a workspace of its own with its own `Cargo.lock`, so the engine in the folder above builds
without a crate from outside; a test here reads the lock file of that folder and says so.

So far it computes the texels of a `generate` (RASTER-09), also where its delegate reads other
rasters (RASTER-42, RASTER-49), and of an operator, a `defop` and a `select` over rasters
(RASTER-30, RASTER-31, RASTER-35), with the loops, the lists and the rasters in such a body:
`fugator::run_on(program, recording, &mut gpu)` runs a program and leaves its rasters to the GPU, and
with them the body of a `for-each` over a pool on the GPU (GPU-05), the triangles and strokes of a
drawing with their `:fragment`, and texts, and what an aggregate needs of a raster that lies there. All else
stays on the CPU: a `readback` outside a delegate, and `:init`, `append` and `filter`. What goes up
and what comes back, the next section says.

```
Cargo.toml          wgpu with Vulkan, Direct3D 12 and Metal; no other crate from outside
src/kernel.rs       a kernel: the steps every lane goes through, each with its type
src/wgsl.rs         a kernel as WGSL
src/known.rs        the shader of each kernel that was there lately
src/lately.rs       what is needed again when the same comes the next time, and when it goes
src/draw.wgsl       the shader that draws
src/exact.wgsl      its steps to an edge, a depth, a place on a stroke and a colour, each rounded as on the CPU
src/steps.wgsl      the single ones of these, with places and directions, which the next two take as well
src/corners.rs      triangles whose corners lie on the GPU: the shaders that make of them what the one that draws reads
src/corners.wgsl    what a texel needs to know of each of these triangles, and in which tiles it can cover something
src/order.wgsl      these in the order of the tiles, as one list for each
src/doubts.rs       drawings of which nobody has asked yet whether the CPU has to do them
src/watch.rs        where the shader looks what a texel needs that is not there
src/pass.rs         one pass of a shader over its lanes, and what comes of it
src/light.rs        light passes, which the pass that reads them computes itself
src/own.rs          which rasters a shader reads where they lie
src/parts.rs        what a cell takes of texels that lie on the device
src/trial.rs        the program with NaN and infinity that a device has to compute first
src/gpu.rs          the devices wgpu finds, and one kernel or one drawing run on one of them
src/card.rs         what lies on a device: buffers that are used again, and rasters that stay there
src/standing.rs     which buffers of passes stay as they are, as what these read stands
src/bound.rs        which buffers a pass had in the ticks before, and what it is bound to
src/brought.rs      rasters that lie otherwise than a shader reads them, made so
src/came.rs         a picture of a file or a camera on its way to a device
src/beside.rs       a few threads that do something for the tick while that goes on, such as writing such pictures
src/unpacked.rs     the same for one that a film holds in its own way: with unpacked.wgsl it lies on its raster
src/blocks.rs       those in blocks, as in HAP: blocks.wgsl finds a texel
src/planes.rs       those as a brightness and two differences, as in H.264: planes.wgsl finds a texel
src/lanes.rs        values of one type, one for each lane
src/opened.rs       the GPU as the device of a command, which tells what becomes of it
src/main.rs         the command fugator-gpu
src/compared.rs     a device that lets the GPU and the CPU compute every raster and compares them
src/coarse.rs       a test in which the GPU divides as inexactly as a graphics card may
src/bin/compare.rs  the programs of the comparison with the model, their rasters compared
tests/operators.rs  the same computations on the GPU and on the CPU, compared bit by bit
tests/rasters.rs    the same for whole programs with rasters
tests/near.rs       the search for neighbours that the simulations in ../package/nodes rest on, against a look at every pair
tests/drawings.rs   random drawings on the GPU and on the CPU, and what stays on the GPU of them
tests/doubts.rs     that a drawing lets nobody wait, and what comes where the CPU has to do it after all
tests/pools.rs      the same for bodies over the elements of a pool, with their state and with swaps
tests/command.rs    the command fugator-gpu
tests/stays.rs      rasters that stay on the GPU over the ticks, and how much goes up and comes back
tests/standing.rs   what the GPU copies, and that it is little
tests/light.rs      how many passes light ones save
tests/known.rs      how many shaders are written down, and that no kernel gets that of another one
tests/pictures.rs   photos, films and cameras: what a GPU reads in them, and how much of them goes up
tests/lost.rs       a GPU that goes while a program runs
tests/shared/       the GPUs that the tests ask
../deny.toml        the licences a crate may carry (ADR-0083)
```

## The command

`fugator-gpu` is `fugator` with a GPU (`../README.md`, "The command"): `run`, `play` and `mcp`, with the
same arguments, which both read in `../src/line.rs`, and answers in the same form. In this folder

```
cargo run --release --locked --bin fugator-gpu -- play ../show.fuga --size 640x360
```

builds and starts it. It takes a graphics card before the graphics of the processor, and a GPU made of
software only where no other gives a device (`Gpu::best`). Each first computes a small program with NaN and the
infinities, and one that gives something else than the CPU is passed over too (below). On standard error it says `no use` for
each GPU that it passes over for that, with the reason, and then `device` with the name of the one it takes.
The first tick compiles the shaders of the kernels, so it can be late. Those of a program that was changed while it plays
compile before it comes, while the one before plays on: only a picture of that is late (`../README.md`), and a shader that was
there before is not compiled again. That of a drawing is larger, and the
compiler of Direct3D 12 takes up to a second for one with triangles, two for strokes of one colour, and ten where these
have depths and a colour that changes. So a thread compiles it beside the ticks, one after the other, and until then the
CPU draws, with what may be other last digits and other probes at an edge (GPU-90). What it makes for that counts toward no
limit of the engine. Only where all that it draws so in a tick would take it about a second or more, as the engine
guesses before (`Drawing::is_light`), the tick waits for the shader (`Gpu::has_ready`). A program that ends while the thread
still compiles waits for it, too: a driver can break down otherwise. Over MCP each program that is computed has a process of
its own, which opens the GPU anew.

Where the GPU goes while it computes, the program ends at that tick with the reason `lost GPU`; the ticks
before it are treated as at every other reason to stop. It goes after a crash or a restart of its driver,
and wgpu also gives it up where memory runs out in the middle of a pass or the driver gives an error that
wgpu does not know, as it can for a shader of the engine that it refuses. The same reason stands where
the GPU is still there but has no memory left for a buffer, also not after the engine has let go of all that
it does not use. Which it was stands only on
standard error, after `lost` and the name of the GPU, as far as wgpu says it, often with a message of wgpu
itself before that. With it go the rasters that lay only there, also those of a cell. Whether the engine may
open one again by itself, and what holds then of such a cell, no rule says yet (#534).

## What goes up and what comes back

A raster stays on the GPU after its pass, and a later one reads it there, also in a later tick by `prev`, in the
buffer in which the pass before has left it. Up go only the numbers from outside, a `sum` among them, the lists, the
elements of a pool with their state, the shapes of a drawing whose corners the card does not compute, a mesh with very
many corners, twice at most as long as it stands, the probes that a text covers, and a raster that the CPU has
computed, which only a `fill`, what the CPU draws and more than 32 clips of a `Timeline` over each other are, and the places of the noise that a `paper-grain` makes for the
columns and the rows of its picture: whole, for each pass that reads it. Back come the few words that the shader says for
all lanes together, what it gives for a pool, the last 256 numbers at most of an aggregate over a raster, the texels that
the CPU reads alone, and a raster of which it needs them all (`../README.md`). At 1920 × 1080 a chain of seven passes with a `prev`
moves 8.3 MB in each tick, the value of `main`, where it moved 58 MB up and as many back while each raster came to the
CPU. `Gpu::travelled` counts them.

An operator over whole rasters is a pass of its own, and often it costs more to write its texels down and to read them again
than to compute them. So a light pass, one with few steps, no loop and no function of many steps, waits until something needs
what it gives (`src/light.rs`). Where that is a pass over as many texels that reads of it only the texel at its own place,
this one computes that texel itself, rounded as in a raster: `(+ (* 0.9 a) (* 0.1 b))` is one pass and not three, and so is a
`(texel a p.px)` in a body. Where a texel is read elsewhere, by the CPU, by a cell, by a drawing or in the next tick, the pass
runs as it is, and so does one that many others read. So a program never has more passes in all than without this, but one of
them can come a tick later: a raster that is still kept when the next tick ends, as it stands or as a cell has it, is computed
then, also where others have taken it in, since a pass that waits keeps all rasters that it reads. What only such ones keep is
256 MiB at most; where it would be more, those run that keep some of it.
Where the CPU has to wait for the GPU, that computes all light passes that nobody has taken in yet, too, so that the CPU does
not wait for each of them.
The shader of several passes in one is compiled beside the ticks once two of them have asked for it, and until it is there each
of them is a pass of its own, so that no tick waits for it. So it stays where the compiler breaks down with that shader: nobody
tries it again as long as the program asks for it. For whoever asks what an expression costs, those whose passes are
one share the time of that, each by how many steps it has. `Gpu::passes` counts the passes.

All passes of a tick go to the GPU together, at the latest when the tick ends: the CPU loses time each time that it hands
work over, and more each time that it waits. It waits earlier only where it has to know something before it can go on: what
it needs of a raster itself, such as for a `sum` or a `texel`, what a pass for a pool gives, whether a mark
of the program needs the CPU, whether a drawing does ("A drawing lets nobody wait" says when), and whether a number is not finite in a cell whose name the tick reads (FINITE-16), as long as
that cell holds one that is not, and for a cell that holds rasters in a list or in an enum such as `Option`. Else the shader
itself gives what the cell holds where a number is not finite, or a pass more does it, where another form stands behind the
name, such as an `if` or a call; what the CPU has heard already to be finite needs neither. So a chain of rasters goes over
once in a tick, also with a `prev` whose name something reads, but once or a few times more in its first tick, or for each
of them that has never been finite somewhere. `Gpu::handed_over` counts it. Where more than 256 passes wait, or more than 64
MiB lie ready to go up for them, they go over without a wait, so that the next ones can have their buffers; only where more
than 4096 have said something that nobody has heard yet does the CPU wait for that. That the GPU went shows only when the
CPU waits, still in the same tick; so does it where there was no memory for a pass, but for what a cell takes in the tick
that reads the cell.

Where the instances of a mesh are a raster on the GPU, or where a mesh has very many corners, its triangles need not come from
the CPU or go to it; `../README.md` says when they
do. A kernel gives the vertices of all instances, and eight small shaders make of them what the shader that draws reads. One
cuts each triangle to what the camera can see and says in which tiles of 8 × 8 texels it can cover something, which are those
of the rectangle around it; the others sort these places by their tiles, four bits at a time, and those of one tile stay in the
order in which the triangles are drawn. How many there are shows only then. So the GPU gets the room that they took in the last
ticks and a quarter more, and where that was too little it makes the lists a second time. Of a thin triangle from corner to corner the
rectangle is the whole target: of some thousand such ones there are too many places, and then the CPU draws.

**A drawing lets nobody wait.** Whether the CPU has to draw after all, as a number is not finite or loses digits, the shader
says only once the GPU has drawn, and so does how much room those lists needed. The answer is nearly always that the picture is
right. So the tick goes on with it and hears of all its drawings together where the CPU waits anyway, at the latest at its end
(`src/doubts.rs`). For that the engine keeps the state with which the tick began (`Device::draws`, `../src/compute/mod.rs`). Where a
drawing was wrong, the tick begins again from that state, and what the first go gave is dropped: no effect has gone out by
then. Until its end the first go computes on with the wrong picture, and no read fails for that, as zeros would stand for what it
was to bring, also in that state. In the second go each drawing says at once whether the CPU has to do it, and all with the same shader
do so for the next 64 ticks, and for as many again after each one that the CPU has to draw. Where that comes again and again
with long pauses, they do so each time for twice as long, up to 16,384 ticks. How much room the lists of a drawing needed at
the most is forgotten only slowly, over some ten seconds, so that one that beats does not need a second go at each beat. The CPU
waits for each drawing as before in the first tick that draws, in a tick that a tool looks at, and with lists for which the
ticks before had none. `Gpu::begun_again` counts the ticks that were computed twice.

A colour takes 8 bytes for each texel, in a raster as in the field of a record: its channels are numbers of binary16
(RASTER-50), and two of them share a word, first the reds and the greens of all texels and behind these the blues and the
opacities. Which rasters of a kernel are the channels of one colour its engine says (`Kernel::colors`), so a shader finds both
numbers with one look into its buffer, and the CPU sends and gets two in a word, too. A channel that a kernel reads as a
raster of its own, such as `c.g`, is an ordinary raster of `Float` there: the card makes words of it once, for all kernels
that read it so, and keeps them as long as the colour, 4 more bytes for each texel (`src/brought.rs`). A body that reads
`(texel c p.px)` and takes `.g` of that needs none of this. Everything else has a word for each number. With a driver in
software and four cores, at 1920 × 1080, a tick takes as long as with 16 bytes for a colour or a little less: a chain of six
blurs 102 to 107 ms where it was 109 to 114, a film 52 to 53 where it was 54 to 59, a feedback 37 to 39 as before. Such a chain
needs 389 MB of memory where it was 608. No card was measured.

While someone asks what the expressions of a program cost (`../README.md`), each pass of a tick that is measured writes
down when it began and ended, where the GPU can do so (`TIMESTAMP_QUERY`). What it says comes with the next answer for
which the CPU waits anyway. In all other ticks nothing is written and nothing asked.

A picture of a file, a film or a camera goes up as it came, in the two bytes of binary16 for a number, and only those of
its channels that a pass reads, red with green and blue with opacity. It goes up once, however many passes read it, in
this tick or, with `prev` or because it stays, in a later one. So a picture of 1920 × 1080 texels takes 16.6 MB, where the
CPU made `Float` of it first and 33 MB went up for every pass that read it. Where a driver in software stands in for the
GPU, with four cores that other work shared, a pass over such a film took 31 to 34 ms in each tick before and takes 26 to
28 now; no card was measured. Where it has more than some 260 000 texels, the thread of the tick only asks for the memory
from which the card takes it. Up to four others write it there (`src/beside.rs`). Before the work of the tick goes over,
the tick itself does what none of them has begun and waits for the rest. So eight films in Full HD cost the thread of the
tick 4 ms for writing them where they took 15.

So nothing is copied for a chain of effects, a feedback, or a drawing onto a picture. A shader has a buffer of its own for
each raster that its kernel reads, with all numbers of its texels in it, such as the four of a colour, and which raster it
finds where stands in its text. So the same kernel keeps its shader, whoever has made the rasters in this tick (`src/own.rs`).
It has up to 16 of them, or as many as the card allows; a card that allows fewer than two beside the three that every shader
has is not used. What a body reads by its name, such as `a.x` and `a.y`, counts as a raster each time. The card still copies
what has to lie behind the numbers from outside, in one buffer for all of them: what is more than that, with the fewest
numbers first, the rasters between which each texel chooses, and one whose numbers do not lie side by side, as no single pass
has given them all. What the CPU sends goes there, too. Of a picture of a file or a camera only the pairs of channels go up that a
kernel reads; where a later one reads others with one of these, the card copies that one to the others, once for all kernels
that come behind it. With a driver in software and four cores, at 1920 × 1080 and with 16 bytes for a colour, a chain of six
blurs took 119 ms a tick, where the copies made it 145, and a feedback 41 where it was 51. No card was measured.

What stands of these, such as all pictures of a folder from which each texel chooses one, need not be copied in each tick. Where a
pass reads 1 MiB or more of what lies on the card, and at least half of it was what a pass before it read at the same places,
its buffer stays from then on, and the card copies only the rasters that are other ones than before (`src/standing.rs`). So a
picture that stands is copied in two ticks and not in the third. Such buffers have up to 1 GiB together, and what 256 such
passes have read is known. Where there is no room for all, those stay that are there, and the others are copied in each tick
as before. One that no pass has read for 60 ticks goes. Where the card has less than 128 MiB left beside them, all of them go
at once, and half as much stays at most until the program needs far less itself: wgpu needs memory of its own for what the
CPU sends, and gives the card up where it finds none. `Gpu::copied` counts what is copied. With a driver in software on those
four cores, a tick at 1280 x 720 of a wall of 8 pictures of that size took 52 ms before and takes 30 now, and one of 12
pictures of 640 x 360 took 35 and takes 26. No card was measured.

A picture of a film in HAP goes up in the blocks of four by four texels in which it stands in its file, all four channels at
once: 1 to 3 MB for one of 1920 × 1080 texels. A shader finds in them the bits that the CPU would find, and lays them on the
raster in the same steps. It takes no compressed texture for that, as each card has its own way to round between the colours
of a block. On the card it takes 8 bytes for each texel of the raster, also where the program reads only one of its channels.
The CPU still does it where it reads the texels itself, where the film is turned by its file, where a texel of the raster
shows more than 4096 of the picture (that before the tick needs it), where more than two textures make a picture, and where
the blocks or the four channels find no room in one buffer.

A picture of a film in H.264, or of a camera that delivers YUYV or NV12, goes up as the brightness of each texel and the two
differences of colour that two or four texels share, 3 or 4 MB for one of 1920 × 1080 texels, which takes 17 on a raster of
that size. All of them go up also where the raster is much smaller, which then takes less than they do. A shader mixes the
differences and makes the colours in the same steps as the CPU (`Planes` in `../src/planes.rs`), and finds the same bits. The
curve that makes linear numbers of them, 256 KB, lies on the card once for all films and cameras. The CPU does it where it
does so for HAP.

Nobody waits for the compiler: until a thread has compiled the shader for such pictures, the CPU makes their texels.

So long takes a tick with a drawing onto a `generate`, measured on 28 December 2026 on four processors, on the CPU alone and
with the driver of Mesa in software, whose GPU is the same processors; bringing the picture back is part of it:

| | 1280 × 720 | with the GPU | 1920 × 1080 | with the GPU |
| --- | --- | --- | --- | --- |
| 500 triangles | 83 ms | 63 ms | 162 ms | 106 ms |
| 20 strokes of 100 points | 143 ms | 142 ms | 274 ms | 241 ms |

200 such strokes at 1920 × 1080 take half a second on the CPU, and 0.9 seconds with the GPU, nearly all of it in the shader.
A tenth to a fifth of the time goes into rounding as the CPU does. No graphics card was measured yet (ADR-0118).

The engine holds a raster by what the device gave for it and never by a place in memory, and as long as one
holds it, its buffer is given to no other pass. After that the buffer is free, and the next pass that needs
one of that size takes it, with whatever stands in it: a shader writes every word of what it gives, and gets
no more of a buffer than that. First of all it is the pass that had it in the ticks before (`src/bound.rs`): so the
same buffers come together again and again, and wgpu and the driver have to hear of them only once, not in each
tick. A pass that reads a picture some ticks old meets others for longer. Where a new buffer has to be made, the
oldest free ones go until no more bytes are free than in use, and all of them where memory runs out. So a show that
changes its sizes does not fill the card, but what it needed at one time can stay reserved until it needs something
of another size. A raster in a cell takes its place on the card until the cell gets another one, and two of them at
3840 × 2160 take 64 MiB, so memory can run out there earlier than it did.

## From a delegate to a shader

The part for the CPU turns the delegate of a `generate`, and what is lifted over rasters, into a flat
list of steps, the calls in it written out (`../src/kernel.rs`), and here every step becomes a line of
WGSL. A texel is a lane. Values from outside and the texels of other rasters come through a buffer, and
with them how long a list from outside is and which case a value of an enum has. So the shader stays
the same while they change, and each shader is compiled once: one for a delegate, and with a `prev` in
it another one for the first tick, and one for as long as a part of what it reads there was never finite. Compiling takes longer than a tick, so none should come up in the
middle of a show; the `hash` of a keyword that comes in and does not stand in the program still makes one.
To write the text of a shader down takes the CPU a while, too, so it is found by its kernel and by the types of what comes
from outside (`src/known.rs`), and nobody writes it again. What no tick has asked for in the last 256 ticks goes once there
is much of it (`src/lately.rs`).

A lane is an element where the body belongs to a `for-each` over a pool, and there a shader gives
several values for each: the parts of what the body gives, and what its state becomes, with a `Bool`
for each form that says whether the lane needed it (`../src/compute/pooled.rs`). Elements that come and
go change only the number of lanes.

Beside the lanes a shader says a few words for all of them together: whether a number that they give is not
finite, and of each reader of a port in a branch whether one needs that.

A loop becomes a loop of WGSL, with a number of rounds that the program knows before (GPU-46), since
no one can stop a GPU that computes. No shader holds a list: each round computes the element it comes
to, so a list costs no memory for each texel, and one that two loops go over is computed twice.

WGSL chooses with `select`, which computes both branches of an `if`, and what a texel does not take has no effect
(IF-02). Where the engine stops only with a device, says `../README.md`.

NaN and the infinities are numbers like others here too (`98-finite`). WGSL lets a compiler take it that none ever comes, and
then `x < y` can become `!(x >= y)`, `x - x` can become 0, and a test for NaN can go. So the shader asks the bits of a number
whether it is one of them, and every number that rounds, is compared or stands in the text goes through its bits with a
word that is 0, which the compiler does not know (`rounded`, `other` and `holds` in `src/wgsl.rs`). A NaN goes out with the
same bits always. What a cell takes of texels with such numbers, a small shader copies bit by bit (`src/parts.rs`). Whether
all of that is enough for a driver, no rule of WGSL says. So before anything else a GPU computes one small program with these
numbers (`src/trial.rs`), and where it gives another number than the CPU, it is no use, and the message names the call and
its two numbers. It is a trial with 18 calls and no proof for every shader; the tests hold many more against the CPU.
A `:fragment` in which such a number comes is drawn by the CPU, for all shapes of the drawing.

A channel of a colour in a raster has the digits of binary16 (RASTER-50). The shader rounds it in the bits
of the number: WGSL has a conversion for that, but leaves open to which side it rounds. For the way back it has
one as well, `unpack2x16float`, which may take the smallest numbers as zero, and of NaN and the infinities nothing is said. A
device has to show in the trial that it gives each of the 65 536 numbers as the CPU does, and that the 18 calls
come right with channels of a colour, too. Where it does not, its shaders widen the numbers with steps over their bits
(`Widens` in `src/wgsl.rs`).

A `sample` is written out step by step, as the CPU computes it, and does not use the filter that a
graphics card has: that mixes with fewer bits (RASTER-49 says binary32), and no two cards alike. Where a
place is so far outside that no `Int` holds the index, WGSL leaves open what `i32(…)` gives, so the
shader says itself that it is the nearer end (RASTER-94, `whole` in `src/wgsl.rs`).
Of the names of the library it says itself what WGSL leaves open: the sign of a zero that `floor`,
`ceil` or `round` gives, the root of a negative number, and a `Float` beyond the range of an `Int`. It
turns the sign of a `Float` in its bits, since the compiler of Windows gives up at `round(-1.0)`.

Of `sin`, `exp`, `pow` and their like (NUM-20) WGSL has functions, but its `sin` may miss the exact number by
2^-11, and beyond half a turn by anything. So the shader has its own (`src/near.rs`), in steps of binary32 and
of whole numbers, each written in Rust as well. What they give is at most 2 `Float` away from what the CPU
gives, at `tan` 4 and at `pow` 8, and by the greatest `Float` of all `pow` may give a number where the CPU has
none, or the other way round. AN-03 allows that: to round exactly, as the CPU does, takes binary64. The noise and
all that `78-math` says by other names compute step by step, as on the CPU.

A raster with a side of more than 2^23 texels stops for `larger sizes than the engine counts`: the
shader finds the middle of a texel as the quotient of two `Float`, which are exact only up to there,
and the index of a texel that is read likewise. So does one that no buffer of the device holds, and so
do those rasters that one kernel gets in one buffer, where they do not fit into it together: what the CPU sends, and all
pictures of a folder where each texel chooses one of them, each of them once. At 3840 × 2160 one of `Float` has 32 MiB, and
the software of Mesa takes 128 MiB, so a choice between five of them stops.

## One step after the other

WGSL lets the compiler of a shader reorder steps over `Float` and draw them together, and the
compilers of Mesa and Windows do: `(+ (- a b) b)` came out as `a`, with other bits than the CPU gives,
which rounds after each step. So the shader hides the value of every step that rounds from its
compiler (`rounded` in `src/wgsl.rs`), and a `Float` literal the same way: Mesa made `0.0` of
`(* x 0.0)`, where the CPU gives `-0.0` for a negative `x`. What a `Float` is divided by it hides once
more, since Windows made `1` of `(/ x x)`, also where `x` is 0. A literal and a step that rounds are hidden
in two ways, since Mesa sees through two that are alike in the branches of an `if`: it made `-0.0` of the
`(float 0)` in `(if c (float 0) -1.0)`. What that costs on a graphics card is not measured.

The shader that draws hides the steps that say on which side of an edge a probe lies, which colour a triangle has in a
texel, and how colours mix (`src/steps.wgsl`, `src/exact.wgsl`, and `height_over` and `mixed` in `src/draw.wgsl`). It also divides as the CPU
does, which WGSL lets be off by some last digits. So a colour gets the bits of the CPU, and a probe at the edge of a stroke
lies on the same side as there; `src/coarse.rs` draws with quotients and roots that are off. Where one of these steps has
no number, or loses digits because it is too small, the CPU draws the picture: so do the depths of strokes in a scene whose
sides are some 10^-5 long, or of one that stands still near the origin. Two hidings in a row take each other back: Mesa made
`b` of `a + (b - a) * 1.0`, so a number that the shader itself names is hidden, too. The steps that are not hidden say that
a whole texel is far from an edge, and the bounds for that have room for them.

## The comparison with the CPU

`tests/operators.rs` gives each computation, over the operators and the names of the library, to the GPU
as a kernel over some 8 000 lanes, and to the engine as a program for each lane. `tests/rasters.rs`
runs whole programs with the device `Compared`, which lets the GPU compute each raster and the CPU
too, step by step, and `tests/pools.rs` those with a `for-each` over a pool. And `compare` does the
same with every program with a `generate` that the engine is compared with the model on:

```
python engine/conformance/model.py ../fugator-model --with generate > ../programs.jsonl
cd engine/gpu && cargo run --release --locked --bin compare -- ../../../programs.jsonl
```

Of a function that the CPU rounds exactly the GPU has to give the bits of its own steps, which `Compared`
computes in Rust; the run goes on with what the CPU gives. `tests/functions.rs` gives each of these functions
half a million numbers.

`tests/drawings.rs` draws random triangles, strokes and texts (`../tests/shared/scenes.rs`) on the GPU and on the CPU. There a
texel may be another one where one of its probes lies so near the edge of a triangle that GPU-92 lets it flip, on a graphics
card a number may have another last digit, as one from a sine in `:fragment` may everywhere (AN-03), and nothing else.
`Compared` counts these by themselves. In a longer run on 28 December 2026, with the driver of Mesa, of ten million
texels of 8 442 drawings without `:fragment` one was another one, near an edge. Of three million of 2 696 drawings with it
five were, and 3 275 had another last digit.

`compare` says how many programs reach the GPU, and at which reasons the engine stops before. A stop that
only the GPU has counts as a difference, but for the parts it still lacks, which `compare` names with
their issue. What the model gives them is judged in [../conformance/](../conformance/README.md), not here.

One more stop is no fault of the GPU, and none of these programs has it: the engine computes what a
name from outside stands for before any texel shows whether it needs it (`../README.md`). Among random
programs such a one counts as a difference, so it has to be looked at. In this program no texel reads
`s`, and only with a GPU does the engine stop for `signatures` at that `sum`, over a port that no one
sends to:

```
(Pen stift)
(let [s (sum (port stift pen))]
  (generate (rel 1.0) (fn [p] (if (< p.uv.y 0.0) s 1))))
```

Both have to give the same bits; which ones a NaN has, no rule says. Counted and set aside are the lanes in which a
subnormal number occurs, also between two steps: WGSL lets a GPU take it as zero, some do, and so may a comparison (GPU-77).

Where no step rounds a `Float`, every GPU has to agree: over `Int` and `Bool`, and at `<`, `=`, a
change of the sign and names such as `min` and `floor` on the inputs themselves. Where a step
rounds, also before a comparison, only a GPU made of software has to agree to the bit; a graphics
card may round otherwise, and there the test says how many lanes differ and does not fail. How a
card is judged beside that, AN-03 and GPU-74 to GPU-78 say.

Without any GPU the tests fail, because then nothing was compared.

## Checks

In this folder; Cargo builds into `../target/gpu/`, which git and `risk` leave out:

```
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --release --locked -- --nocapture
cargo deny check licenses
```

`--nocapture` shows how many lanes each computation compared and set aside. The tests run one after
the other (`.cargo/config.toml`), because Windows' GPU made of software dies now and then where
several devices live at once. With `--release` the shaders are compiled as in use; without it, wgpu
asks the compiler of Windows for no optimisation. A computer without a graphics card needs a GPU
made of software: under Debian and Ubuntu the package `mesa-vulkan-drivers`; Windows brings one. The
last line needs [cargo-deny](https://github.com/EmbarkStudios/cargo-deny), a tool and no crate of
the engine.

At GitHub, `.github/workflows/engine-gpu.yml` runs the first three on Linux and Windows, and the
licences on Linux, for every pull request that changes something here or in the engine it is
compared with; for `compare` it asks the model for the programs. The check of the licences sees
every crate some system builds, not those that only stand in `Cargo.lock` because a crate could ask
for them.
