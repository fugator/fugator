# engine

The engine of Fugator, in Rust. It reads a Fuga program, checks it and computes it tick by tick on
the CPU, without a window and without a GPU ([ADR-0053](../docs/decisions/ADR-0053.md)). The model
of the specification judges it ([ADR-0054](../docs/decisions/ADR-0054.md)): where the model gives
values or reports an error, the engine says the same, to the bit, or stops for a reason that its
list names with the number of an issue; where the model is not determined, the engine gives no
value, no effect and no finding the model does not give. Beside it, [gpu/](gpu/README.md) computes
on the GPU what this part already computes on the CPU
([ADR-0119](../docs/decisions/ADR-0119.md)): so far the texels of a raster and the elements of a pool.

Nothing in this folder says anything about Fuga or Fugator; that stands in the vault `docs/`
([ADR-0055](../docs/decisions/ADR-0055.md)). The rules for the code here are `AGENTS.md` rules 26
to 30, and its work comes as issues of the kind `engine`.

So far the engine reads every program and computes those of values (`Int`, `Float`, `Bool`,
strings, keywords), calls of the eight operators `+ - * / mod < = not` (`20-expressions`) and of
the names of the library that compute with numbers, `Bool`, vectors and colours (`73-library`: `and or
> >= <= min max clamp abs sqrt floor ceil round fract floor-int ceil-int round-int int float mix lerp
dot length distance normalize rgb rgba`, and `cross` of `79-poses`), `let`,
`do` and the names they bind (`30-names`), `if` (`35-if`), `prev`, `reset-when`, `every-when`,
`every`, `pulse-every` and `(entered?)` (`40-state`, `42-reset-when`, `44-every-when`,
`46-entered`), `defop` with its calls as far as said below (`52-defop`, `53-purity`), lists, pools
and the operations over them (`64-collections`), `for-each` (`48-for-each`),
`defrecord`, `defenum`, `with`, `match`, `definterface`, `instance` and `derive` (`56-records`,
`58-match`, `59-interfaces`), islands and their ports (`60-islands`, `61-ports`), effects
(`62-effects`), of rasters what is said below (`67-rasters`), Controls, triggers and the script of a
block (`72-sources`), the devices `OscIn`, `DmxOut` and `Pen` with `ok?`, `ready?` and `age`, and what
`output` gives something to but sound (`86-devices`), time (`74-time`), ids, `hash`, `random`, `random2` and `random3`
(`75-identity`), transitions
(`63-transitions`), stored state (`65-stored`), several modules (`70-modules`) and several versions
with the restarts and swaps between them (`69-swap`). It checks them, gives the findings, and
computes `main` for each tick (`20-expressions`, "Der Tick"); where `main` has no expression, a tick
has no value (TICK-04). It computes a binding only where the value of `main`, a cell or an effect
needs it (INCR-01), once in the tick.
It computes in columns with masks (ADR-0053 sentence 5): the top level is a column of length 1, and
the body of a `for-each` has a lane for each element, what computes a raster one for each texel. The
warnings at run time (NUM-04, NUM-16, EACH-27, TIME-08, TIME-14, LIB-10, LIB-27) it does not give yet,
and the model does not show them either.

What the library says by `<` and `=`, `> >= <= min max clamp`, takes times as well (TIME-06). A vector
and a colour are records of their components (LIB-30, LIB-32, LIB-42), so what computes over them per
component runs over a column for each (LIB-33, LIB-34, LIB-43, COLL-71), and a colour holds its
channels multiplied with its opacity (RASTER-53). What of the library it lacks stands in
`part::of_head` (`src/part.rs`): what `Option` and lists bring, what `79-poses` has beside `cross`, and
names such as `not=`, `step`, `smoothstep`, `pi`, `angle-of`, `limit-length`, `rotate`, `shift-hue` and
`noise2`; `sin`, `exp`, `pow` and their like wait for the decision on their bits (NR-77). `lerp`, and
`mix`, which is the same (LIB-29), it has for `Float`, step by step as FADE-18 writes it, for `Vec2`,
`Vec3` and `Color` per component (LIB-40), and for the types with an `instance` of an interface `Lerp`
that the program defines itself; an `instance` of the one of the library stops for `library`.

An `if` computes its condition and each branch that a lane takes; in the other a cell keeps what it
holds (IF-02, PREV-03). A cell is found by its place in the program: the name it belongs to, or
the `prev` itself where it looks back at no name (PREV-02, PREV-04). Cells change at the end of
the tick (TICK-02).

A `reset-when` whose condition holds takes what lies in its body, at any depth, before the body
is computed: the cells of the `prev`, the counts of `pulse-every`, the values an `every-when` holds
and the branches of `if`, also in a branch that does not run (RESET-02, RESET-03). A `prev` on a
name bound outside the body keeps its cell (RESET-04). An `every-when` computes its body in the
first tick in which it is computed, where its condition holds, and in the tick in which a
`reset-when` around it fires (EVERY-06), and holds the value in between (EVERY-02, EVERY-03); a
branch entered anew does not make it run (EVERY-05); `(every n k)` is that with
`(pulse-every n)` as its condition (EVERY-14, REWRITE-02). `(entered?)` is read as ENTER-02 to
ENTER-11 say.

A `defop` it computes where it stands on the top level, with positional and named parameters,
defaults that are a literal, the types of the values it has, `List` and `Fn` over them, type
variables, at most the option `:pure`, and a body. A call computes the body with the values of the
arguments (DEFOP-02) and with cells of its own (DEFOP-03): a cell is found by the way of calls that
leads to it and then by its place in the program; a `for-each` with state on that way adds the
element. It computes `fn` and the values that are functions, also the bare name of a `defop`
(`50-fn`), a chain with `|>`, which it writes out before it checks (`52-defop`), and recursion
without state up to four calls of recursive operators in one another, which the example of
PURE-26 needs. A type of another part stops the program under that part. In a program with both
`reset-when` and `every-when`, their hints follow the calls (RESET-05, EVERY-15).

A list is written as `[…]` or `(list …)`, also `(list T)` without an element. Of the operations it
has those that the model has: `range`, `bounded`, `append`, `filter`, `fold`, `iterate`,
`iterate-until`, `iterate-all`, `count`, `sum`, `any`, `all`, `mean`, `min-of` and `max-of`. A
function that one of them calls for each element is computed for all elements at once; `fold` and
the forms of `iterate` go step by step (COLL-33, COLL-34). Several lanes share the elements of a
list they all hold.

A `pool` it has with `:capacity`, `:init`, `:overflow :ring` and `:domain`. `append` fills the first
empty place (COLL-24) or, in a ring, replaces the oldest (COLL-26), a `filter` empties places, and a
place that is filled again is another element (EACH-14). Without `:domain :cpu` a pool lies on the GPU
(GPU-03): it computes there as on the CPU, the body of a `for-each` over it is a GPU body (GPU-05), and
what an aggregate over it gives is a value on the GPU (GPU-61).

A `for-each` computes its body for all elements at once, over several collections by index, with
`:index`, `:key` and `:wrap`. With state in its body an element is found by its key and its rank
among those with the same key (EACH-28), over a pool by its place and generation, and without a key
by its index; one that is gone takes its state with it (EACH-16). A key is an `Int`, a `String`, an
`Id` or an enum of them (EACH-21, EACH-24). With a body of the type `Unit` it gives `Unit` and only
does what the body does, element by element (EFFECT-05, EFFECT-16). A binder that takes its element
apart stops it for `destructuring`.

It computes the records and enums that a program defines: their constructors, a field path, `with`,
and `=` as IFACE-01 and IFACE-14 say; a cell holds such a value whole, and so do a Control and the port
of another island (PORT-17). A vector or a colour goes through such a port too, but where the model asks
for the type of what comes, it stops for `type at a port` (box `signatures`).
The options of a record and of a field (REC-06) it reads and uses for nothing. A `match` computes its
value and then the branch that a lane takes (MATCH-03); in the others a cell keeps what it holds, as
in an `if`. It stops for `holes` at a `match` that has no branch for some value of its type
(MATCH-06), and for `match-entry` where `(entered?)` reads the bit of a branch of a `match` (box of
`46-entered`).

An `xfade` computes each branch whose case has a weight above 0 (FADE-10, FADE-13) and gives the
weighted mean of what they give (FADE-17); with a `:time` the weights are state of the `xfade`
(FADE-29). A `retain` keeps an element that is missing from its list for its time, found by its key
and its rank among those with the same key (FADE-43, FADE-47).

An own interface may have one type parameter; at more the engine stops for `NR-41`. The checker
finds out what the type variables of an operator or a method stand for at each use (TYPE-18): a
type, or a type variable of the operator around it. With that a call of a method takes the body of
the instance for its type (IFACE-11). Of the interfaces of the library it knows only `Eq`, by
`(derive Eq …)`; a `derive` of another one, or for a name that is no type of the program, and an
`instance` of one of them stop for the part of that interface.

Each island has a clock (ISLAND-10, ISLAND-20 to ISLAND-23) and state of its own (ISLAND-19). A run
takes the ticks of all islands in the order of their begin (ISLAND-01) and ends with the last tick
of `main`. A message lies at its output until every island is past the tick that could read it; a
tick finds by the clock what is delivered to it (ISLAND-03, ISLAND-08, ISLAND-32, ISLAND-33) and
reads it as PORT-03 to PORT-09 say. The effects of a tick are the messages `main` sends to its
outputs (EFFECT-01, PORT-32), in the order EFFECT-14 and EFFECT-15 name. `show` is an island at
120 Hz (PORT-27) that sends what the faders and triggers do (SRC-09 to SRC-19). What happens there
comes in with the recording (ADR-0053 sentence 5), also what a block says in its lines `;; @`
(ADR-0091): `Recording::of_block` takes them up, and without it they are comments. A time is a
whole number of units (TIME-01, TIME-02), and what `seconds` and `cycle` give is rounded once from
the exact fraction (TIME-10, TIME-12). A call site (RAND-02) is found before the run, the way of
calls to it in the tick.

A block of several modules (`;; ---`) the engine writes as one program: the root and every module
that `use` reaches (MOD-33), each name that a module defines with the number of its module. What a
module does not see it finds as MOD-12 and MOD-13 say.

A block of several versions (`;; ===`) is read and checked version by version (ADR-0076), and
computed where none has an error. A `Save` is on its way like a message (STORE-03, STORE-04). After
a restart an island begins as at the first start and each `Stored` keeps what it holds (STORE-21,
STORE-28); an island with `:resume true` goes on (STORE-23). A swap takes over the state of each
island: it pairs the bodies of the calls and of the `for-each` of the two versions from outside in
(SWAP-03 to SWAP-07) and finds for each cell the place its name has in the new version (SWAP-08 to
SWAP-10). What finds none is a loss, and without the word `confirm` in the line the old version then
runs on (SWAP-12, SWAP-14).

Of rasters (`67-rasters`) it reads and checks `rel`, `vox`, `size-of` and `generate`, with what
computes on the GPU because a `generate` does (`66-gpu`, GPU-05): state in a delegate (RASTER-14),
recursion and strings there or in what is called from there (GPU-37, GPU-41), a raster as the
condition of a form (GPU-30, RASTER-41), a raster as a side of a size (RASTER-28), and a `(rel k)`
without a size of reference (RASTER-17). It computes the sizes (RASTER-18, RASTER-20) and the texels,
each from its place `p` (RASTER-09 to RASTER-11), 1024 at a time, so that a large raster takes no
more memory than its texels. In a delegate it computes numbers, `Bool`, records, enums, vectors,
loops and lists. A list there needs a length that the text shows, or a `bounded` (GPU-41, GPU-42), and a
loop a number of steps that it shows, or a `:max` (GPU-46); a field with a collection in it is an error
(GPU-28), and state for the elements of a `Seq` as well (GPU-63). A delegate reads ports, Controls and
triggers like any body, each texel what its tick reads. A `random` in it needs a salt that reads the place
`p` (RAND-08), itself or through names that a `let` in the delegate binds; where a salt reads a name that
something else binds there, the model does not follow it and the engine stops too (box `salt-reads`), and
an id in a GPU body is an open question (`NR-13`). A `generate` in the body of a
`for-each` gives its hint, and so does what is lifted there (GPU-68).

An operator that gets a raster is lifted: it gives a raster of the same size and computes on the
texels at the same place, with a value of the CPU for every texel (RASTER-29, RASTER-30). So is a call
of a `defop` that gets one, if its parameters and what it gives are `Int`, `Float` or `Bool`
(RASTER-31), and `select`, which computes both sides and takes for each texel one of them (RASTER-35,
RASTER-36). They compute on the GPU as well, so in the body of such a `defop` the same is an error as
in a delegate, and state in it is (GPU-31). The rasters that meet have one size (RASTER-25). Where the
text shows two to be different, through the names they have, that is an error (RASTER-22, RASTER-26),
and where they differ only in a tick, the engine stops for `sizes that differ in a tick`, as the model
is not determined there (RASTER-24, box `failure`). Each call of a `|>` sees the size of the one before
it; what stands around the `|>` does not see its size in the text.

`texel` and `sample` read a raster at a place (RASTER-42 to RASTER-49, RASTER-61): `texel` at the
number of a texel, `sample` between 0 and 1, where it mixes the nearest texels or takes the one under
the place. Outside the raster one of four rules says what is read. Such a place is a vector:
`p.px`, `p.uv`, `p.uvw` and `p.size` as a whole, or what `vec2`, `vec3`, `ivec2` and `ivec3` build
(LIB-30 to LIB-32), and a texel, or a value on the GPU, may be a vector or a colour as well. An aggregate, such as `sum` or `max-of`, goes over the texels of a
raster row by row as over a list, with the same `:else` (RASTER-54 to RASTER-56). What these give is a
value on the GPU, a raster of no dimension (RASTER-33): the model writes it `gpu[…]` where `main` gives
it, and in the checker it is no value of the CPU, so it is no condition of a form there, nor what a
`match` goes over (GPU-30), and it lifts an operator. Lists, records and cells hold rasters and such
values like any other, so `(prev img img)` is the raster of the tick before and a feedback computes a
new one from it. A loop that goes over rasters on the CPU, such as an `iterate` that blurs one again and
again, needs one of the two as well (GPU-46).

A raster holds each channel of a `Color` in binary16 (RASTER-50), so the engine rounds colours where they
come into a raster and where a value on the GPU arises, also those in the fields of a record
(`src/half.rs`); the body of a delegate computes with what it reads in `Float` (RASTER-51). A colour with a
channel beyond binary16 stops for `non-finite`.

`readback` brings a value on the GPU back to the CPU (GPU-51): it gives what the value was a tick ago,
or `k` ticks ago with `:delay k` (GPU-55, GPU-57), and its start value until there is one (GPU-53,
GPU-59). The engine has each of them when its tick comes, so no deadline is missed (GPU-50). What a
raster with sides or a pool gives there is open (`NR-78`), and so is `:scale` (`NR-81`).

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
the first message comes to a port. Two things make another one, which a device has to compile: a `prev`
in the delegate, which gives its start value in the first tick (PREV-06), and a keyword that comes in
and does not stand in the text, where the kernel mixes keywords into a `hash`, as it holds their texts.

The elements of a pool are the texels of a raster of one row, one for each filled place, and what the
binders and `:index` give lies in rasters from outside. The body may have state (GPU-63), and that lies
in the cells of the CPU (`src/compute/pooled.rs`). The kernel gets what the cells of each element hold
and whether they hold something, and gives several values for each element: that of the body, and what
the CPU writes down for it, such as what the cells hold from then on, where a `reset-when` took state
away, which branches ran and where an `every-when` was due. The CPU writes that down only where it
computes the form for the element, which it does not in a branch that the element does not take or for a
name that nothing reads, and in a `fn` it writes nothing down (FN-02). The kernel computes everything,
and knows of each step whether the element needs it, since only what is needed stops the engine where it
is not finite; so it says that of each such form as well (`Note` in `src/kernel.rs`). So an element that
comes or goes makes no other kernel, a swap finds the state as on the CPU, and the device keeps nothing
between two ticks. `:init`, `append`, `filter` and the aggregates over a pool are no GPU bodies
(GPU-05), so the CPU computes them.

Nothing falls back to the CPU in silence (GPU-09). With a device the engine stops where
without one it computes:

- for `GPU body without a kernel` (#517) at a raster that arises in a GPU body, as in
  `(texel (generate …) p.px)` or `(sum (+ r 1.0))` in a delegate, where the CPU computes one for each
  texel; at a list, a raster or a function as the value so far of a loop, and at a time there that the
  loop replaces; at an aggregate over a
  list of vectors or colours, while a `fold` over them has one; at a `sample` that mixes colours, whose
  result a value on the GPU holds in binary16 (RASTER-50); at a list from
  outside whose elements hold more than numbers, `Bool` and keywords, such as rasters, lists, times or
  records with a text; at a time that a texel or a round computes; at a list with gaps, which a
  `filter` leaves, beside another one; at an `xfade` with a `:time` in the body of a `for-each` over a
  pool, and there at a swap that asks more of a second `for-each` than whether it had elements: where
  its body has an `if`, to which branches they came, and where the pool goes over to the CPU, which ones
  they were; where a texel needs a reader of a port with an `:init` that the engine does not know to be
  the same in all of them, whether it is or not: where it is not, it stops for `NR-74` without a device;
  and at a reader of a port of which nobody knows the type (#356), also where no texel needs it;
- for `larger kernels than the engine counts`, a limit of the engine, at more than 4096 steps or
  bodies of calls, so also where a `defop` calls itself, which a delegate reaches only through a name
  outside it (#449), at more than 32 loops in one another, at values from outside whose types have too
  many parts, and where a texel makes more than 4 194 304 steps, those of a loop once for each round,
  as no one can stop a GPU that computes;
- for `more steps than the engine counts` where all texels of a tick together can make more than
  68 719 476 736 of these steps. That is more than a tick has on the CPU, which therefore stops at
  programs that a device computes, also for `more elements than the engine counts`; what compares them
  is the same kernel over fewer texels;
- for `non-finite` in place of `raster-signatures` at a `sum` over nothing of which no one knows
  whether it is `0` or `0.0` (#361): a kernel says there what it says of a number that is not finite;
- for `NR-68` at a `cycle` over a length that the body computes of a time in the payload of a case, where
  a value from outside has another case in this tick: the kernel stays the same, so the CPU computes
  with a time of no meaning there, and `(cycle now (- d d))` has no answer;
- for `larger sizes than the engine counts` also at a raster that the device does not take, and where
  it takes each raster that one kernel gets, but not all of them in one buffer (`gpu/README.md`);
- for `lost GPU` where the device goes while it computes, as after a crash of its driver or where memory
  runs out in the middle of a pass: nothing moves to the CPU in its place (GPU-09);
- for any reason to stop, such as `non-finite` or `depth`, in what a name from outside or the `:init` of
  a port in the head of an island stands for that only a branch reads which no texel and no element
  takes, or the body of a loop over nothing: nobody knows that before the kernel has run. So also where the call site of a `random` in such a branch has no
  name that is known, for `NR-40`, `call-sites` or `fault of the model`.

The engine keeps its own stack over the calls, so no program makes it recurse with them. It stops
for `depth` at recursion that goes further (PURE-30), at the fifth call in a circle as the model
does. A function lies in the calls around the place where it stands, not where it is called. At a
call from the elements of a `for-each` in such a recursion the engine stops already where the calls
around the `for-each`, counted twice, are more than four: there the model has no answer, by a fault
(#353, #471), as PURE-31 counts them once.

A short program can ask for more than any computer does, so a tick has limits. The engine stops for
`more instances than the engine counts` where it would hold more than 4096 instances or 4 194 304
places in their columns; for `more elements than the engine counts` where its lists and pools get
more than 16 777 216 together, or the value of `main` holds as many once it is written out, texts
counted by their bytes; for `larger values than the engine counts` at a value made of more than
65 536 plain ones or with values in one another more than 512 deep, and where a tick makes or
compares records and enums of more than 4 194 304 parts together; and for `more steps than the
engine counts` after 4 294 967 296 steps.
To look at an element is a step; an expression takes one for each of its lanes and 256 more, and
where it reads a name from outside a function or a `for-each`, some for each of them around it; an
instance takes 1024 and 16 for each expression in it. So a tick that goes on to this limit takes
some seconds and not hours, whatever it computes.

It also stops for `instances` where a program without an error calls an operator with state at more
than one place, one of them in a branch (box of `52-defop`, DEFOP-04), and for `fn-flow` where a
program with both forms gives the value of a `fn` another way to its calls than the hints follow.

Every other program it stops at. In this order:

1. A block with a line that begins as `;; ===` and is not written as ADR-0076 says stops before
   reading, for `no line between versions`, or for `fault of the model` where the model reads the
   line as a comment (#471). From here on each version is taken for itself.
2. A text that cannot be read gets `E-READ-01` in the line of its first error (`10-reading`).
   Where that error touches two lines and no rule says which one counts, such as a bracket of
   one line closed by another kind in a later one, the engine stops for `line of a reading
   error` instead: only the model's code chooses there (`AGENTS.md` rule 26; the question is #330).
3. A module behind the first `;; ---` without a `(module …)` stops for `module without a name`, a
   `use` with both `:only` and `:as` for `NR-59`, a recording with a line that ADR-0091 does not
   allow in a script, or with a script in a block of several versions, for `no line of a script`,
   where the model cannot run the block either.
4. A leaf that begins, maybe after a minus sign, with a character that Unicode 14.0 does not know or
   that cannot be seen stops it for `unicode`: the model does not know there whether it is a digit
   (box `unicode` of `10-reading`), as it asks the tables of its Python, and Python 3.11 has those
   of Unicode 14.0. Every other leaf the engine tells apart by a table of its own, made from the
   newest Unicode (READ-13, READ-15, READ-22).
5. Otherwise the first node in reading order whose part the engine lacks names the reason. A name
   that no `let` binds brings the part of that name: `library` for a function of the library that
   it does not have yet, or for one that stands as a value and not at the head of a call. A `prev`
   with more than its expression and start value stops for `rewrites`, as the model is not
   determined there.
   What nobody knows is no such part. The engine passes over it, reads nothing in it and checks
   what stands around it (ADR-0010): a map, a bracket without a name at its head, a field path
   with no name before its first point or at the head of a call, a `_` where an expression stands,
   a name of no part, as a value or at the head of a call, and in a pattern a case that the program
   does not define. For the checker such a part has a type that fits every place and fixes none
   (TYPE-06, TYPE-07, TYPE-13; `src/check/unknown.rs`).
   A call on the top level whose head begins with a capital letter is a declaration and no
   expression of `main` (TICK-05); it is passed over in the same way. Where a `defop`, a type or a
   case has that name and more than values stand in the call, and where a chain writes the call
   out, no rule says what is read in it or whether it is a declaration, and the engine stops for
   `findings on fn and defop` (#434).
6. A program of which it lacks no part is checked. It stops where no rule says what the checker
   reports, which only the code of the model says, or where the code of the model says something
   else than a rule (the files of `src/scope/` and `src/check/` list the places):
   - `number of findings`: whether there are two findings of a type or one, whether one follows from
     another, or which ones are given beside a form of which the model is not sure (#342);
   - `types beside an unknown part`: what a type is that only its meeting with an unknown part would
     fix, such as that of a parameter which is called with a `_` and with a `true`. The engine
     checks such a program twice, once as if that type were unknown itself and once as if the
     unknown part said nothing, and stops where the findings differ (#447);
   - `line of a finding`: a finding whose parts stand in different lines, other than at a `prev`
     or an `if` (#342, #357);
   - `condition of reset-when`: a condition that is no `Bool`, for which no rule gives a finding
     (#373);
   - `findings on fn and defop`: what the checker reports on a `fn`, a `defop` or a function
     value, or what it means, where no rule says so or the model says something else than a rule,
     also in a `:pure` body with two `prev` of one name (#434);
   - `findings on collections`: what the checker reports on a list, a pool, an operation over a
     collection or a `for-each`, where no rule says so or the model says something else than a rule,
     such as which of `E-TYP-06` and `E-TYP-07` it is where a collection stands beside an element
     and neither is the expected one, whether a body has state that reads the bit of its element
     only through the bare name of a `defop`, what is found beside a `fn` that an aggregate does
     not take, or which code it has where the value of a called function meets a collection (#465);
   - `findings on calls of the library`: whether `int`, `float` and their like fix the type of
     their argument, which code two types for one name have there, and whether `mix` lacks `Lerp`
     (`E-TYP-12`) beside another finding or over a parameter that could be a `Float` (#440);
   - `default that is no literal`: a default of a parameter that is no literal (#435);
   - `chain beside a bound head of a rewrite`: a `|>` in a program that may bind the head of a
     rewrite (LET-11) (#435);
   - `findings on records, match and interfaces`: what the checker reports on a record, an enum, a
     `match` or an interface, or what it means, where no rule says so, such as an instance that is
     wrong in several lines, two parameters of one name in a method of an instance, a record in a
     pattern, an own interface named like one of the library, a function that a method calls in
     another context than it stands in, and the hints of `reset-when` and `every-when` in a program
     with an interface or where a condition builds a record or a case (#456);
   - `keyword as the value of a field`: a keyword written as the value of a field of another type,
     where the model does not look at its type, or as a part of the payload of a case, where the
     model reports it whatever the type of the part is (#457);
   - `method that reads`: a method of an instance that reads a port, a Control, a trigger, the time
     or its place, itself or in what it calls: PURE-22 wants `E-FREI-01` there, and the model of
     `spec-commit` does not give it; #371 mends that;
   - `prev on a field path`: its cell is that of the name by PREV-04, and the model gives it one of
     its own (#312);
   - `more calls than the hints follow` and `larger types than the engine counts`, the second also
     where types hold one another more than 64 deep: limits of the engine (ADR-0053 sentence 5);
   - `findings on reset-when, every-when and entered?`: how many findings, and in which line, the
     three forms and `every` give where no rule says so, such as two hints of one code in one line,
     a form not written as one, an `every` without a body, or a condition that reads a name only
     through a `prev` (#373);
   - `code of a finding at reset-when or every-when`: a value of another type than its cell, where
     its type comes from a name before the last expression of the body of one of the two forms;
     here the model says something else than PREV-12 and LET-12 (#373);
   - `findings on prev and if`: how many findings, and in which line, a `prev` or an `if` gives
     (PREV-04, PURE-09), whether two start values that are the same expression in another text are
     written alike (PREV-04), what is found under an `if` not written as one or beside a `prev`
     without a start value (#362);
   - `code of a finding`: a value of another type than its cell, or an `if` or a `prev` before the
     last expression of a body, where the type comes from a name; here the model says something
     else than PREV-12 and LET-12; and, where no rule says which finding it is, arithmetic over a
     parameter whose use needs no number, a value that is `Unit` by where it stands (LET-12) beside
     another type, a `fn` with a `prev` in it that does not have the type of its signature, and a
     cell that gives its type to a call of the value of a name (#362);
   - `type of a start value`: a start value that holds a name from outside it, where that would
     make the cell a `Float` otherwise than by a `Float` literal in it or a bare name, where the
     model does not find its type, or where a finding may carry the type expected around the cell
     into the name, such as an operator over a parameter; and two `prev` of one name with start
     values of two types (#362);
   - `circle or forward reference`: whether a reference lies on a circle (CYCLE-01) or looks
     forward (LET-03), and how many findings circles give that overlap, or several circles or
     forward references in one line (#357);
   - `circle through prev`: whether a circle through a start value, or through what a `prev`
     computes, runs through a `prev` (#362);
   - `capital and small letters`: whether a name that begins beyond ASCII begins with a capital or a
     small letter (TICK-05, DEFOP-12), where that letter has no partner of the other kind, such as
     `ß`, or one whose own partner is another letter, such as `µ`, or where it is both in one, such
     as `ǅ`, or a sign or a number that looks like a letter (#454);
   - `findings on names`: how many findings a name bound more than twice gives, which binding a
     use of a name bound twice means, such as whether the salt of a `random` reads the place
     through it (RAND-08), and whether anything is checked in a form not written as one (#357);
   - `type at a port`: what a port reads has the type of the port (PORT-17), but the model of
     `spec-commit` does not know it when it checks, so it finds an error only where a tick
     computes it, or not at all. The engine stops where the types of the ports would show an error
     or make another number of a literal, where a method may meet a reader before anything else says
     which instance it takes (`check/hidden.rs`), as in `(let [x 1.0] (m x (control d)))`, where only a
     port says which type the elements have that a `for-each` over a pool gives, as in
     `(for-each [x ps] (port i n))`, for which the model has the box `raster-signatures`, and where a
     Control without a `:default` gets a value of another type than its first reader has under
     `:init`, or that `:init` reads the Control itself. #356 and #388 bring the types and the answers
     of Johannes on them;
   - `function as a message`: a `send` whose value is a function, for which no rule gives a
     finding (#434);
   - `more findings than the engine counts`: more than 10 000 findings of states in start values
     (PURE-09), more than 10 000 bodies that the GPU bodies reach (GPU-25), or more than 4 194 304
     steps through names to the sizes that the text shows (RASTER-22);
   - `types of rasters`: which types the forms of rasters take and give, and what is found where
     another one stands there, such as an `Int` in `(rel 1)`, a delegate with two parameters, a
     raster given to a `defop` that takes a string, a `defop` over a raster that the text does not
     show where something in it does not compute on the GPU, or two rasters beside each other whose
     texels the text does not show to be alike. No rule says it; the model stops there or lets the
     value stand (box `raster-signatures`, #361). Only at the result of a `defop` that gets a raster
     it goes by the type in the signature and may find more, so there the engine stops beside another
     finding too. The model also gives up the type of a name from outside in an argument of these
     forms, although TYPE-02 carries it there:
     `(let [h 0.5] (generate (rel 1.0) (fn [p] (if false h 1))))` has `Float` texels by NUM-08 and
     `Int` ones in the model. The engine stops where its answer hangs on such a type, also
     where nothing at all fixes one, as in `(rel (sum []))`. So it is with values on the GPU: which
     type an expression has that one of them stands in, the model says for some forms only. No rule
     says either whether one of them and a value of the CPU have one type, as at the cell of
     `(prev s 0.0)` or in a `fold` from `0` over what `texel` gives, nor what the parameter of a `fn`
     is that only its call shows to be a raster, as in `(iterate g 2 (fn [t i] (* t t)))`;
   - `library`: a name of the library that the engine lacks and that meets a raster or a value on the GPU
     (`73-library`, #326);
   - `findings on GPU bodies` (#449): state in a delegate that a name stands for, and the bit of a
     branch in a delegate that a `defop` reads there, for which the model gives one finding fewer
     than RASTER-14 says; a `defop` that a GPU body names without calling it, which the model does
     not follow (GPU-37, GPU-41); a name from outside with a `fn` in its expression, whose body the
     model takes for one that the GPU body calls; and a string from outside where another type is
     expected, for which the model gives only that finding (GPU-41). Also a `random` in a delegate
     whose salts read the place only in what a `|>` gives it, where the model misses that and
     reports `E-ZUFALL-01` (RAND-08, DEFOP-31). Also a value on the GPU as a
     condition, as what a `match` goes over or as a number of elements in a `defop` that a GPU body
     calls: by GPU-07 it decides about a texel there, and the model looks for it as on the top
     level. Also a method of an interface in a `defop` that gets a raster, as only the types say
     which body that is; and the hint at a raster for each element of a `for-each`, where the model
     gives it in another line than that of the call, or where the text does not show the raster and
     the model gives none (GPU-68). And every program with a form of rasters or a vector and a part
     that nobody knows: the model reads the text of a GPU body and of a condition in that part, too,
     and reports some of what it finds there (GPU-29, GPU-30, GPU-36, RAND-08), and no rule says
     whether it is read;
7. Without an error a program with a part that nobody knows has no value (ADR-0010). It stops for
   `maps`, `call without a name`, `field path without a name`, `holes` or `unknown name`, by the
   first one in reading order, if it does not stop for one of the reasons that follow.
   Every other one is computed. It stops for `larger sizes than the engine counts` at a `(rel k)`
   with a side beyond what 32 bits hold, at a raster of more than 33 554 432 texels, and where the
   rasters of one tick have more than 134 217 728 texels together. Each step of a delegate counts
   for each texel, so a large raster with a long delegate can stop for `more steps than the engine
   counts`. It stops where the program is not determined: for `non-finite`
   at a number that is infinity or NaN, or at a literal with a point that rounds to infinity
   wherever it stands (NUM-10), for `NR-92` at a literal of type `Int` outside its range, for
   `library` at `<` and what is said by it, such as `min`, between two values that are no numbers,
   at `=` between values with a list in them and at a `pulse-every` with `:phase`, for
   `NR-88` at a `(pulse-every n)` or `(every n k)` whose `n` is no `Int` of at least 1 written in
   the text, for `NR-89` where something that may be a `Seq` stands where a `Seq` is an error, for
   `NR-54` where a `for-each` goes by index over collections whose length is not known before the
   program runs, for `small-instances` where a `for-each` with a `:key` and no state in its body
   calls a function there that the text does not show, so that it is open whether something stands
   for each element (INCR-18, COLL-56), for `texel-types` at a pool of values that no rule lets a
   pool carry or forbids it, and for `NR-93` where the value of `main` is a function. So it does for
   `NR-90` at the name of a record without its brackets, for `NR-94` at a record with two fields of
   one name, for `NR-95` at `=` and `<` between values of a type variable, and for `NR-96` at a
   `:where` that names a type variable of no parameter and not of the result. It stops for
   `literal beyond Float` at a literal of type `Float` without a point that rounds to infinity:
   NUM-10 makes the program undetermined, but the model gives values there, as its check looks only
   at literals with a point (#363); for `tick-rate beyond binary32` where the reciprocal of
   ISLAND-30 is no number a `Float` can hold (NUM-02), as at `:tick 165`, because the model gives it
   in 64 bits (#452); and for `fault of the model` at an `(entered?)` in the key of a `for-each`
   that is asked for the first time after the first tick, where ENTER-03 makes it true in the first
   tick alone and the model says true there, at a device that goes whose `held`, `level` or `audio` begins with
   a list in brackets or an operation over one, which the model computes without the types there
   (DEVICE-43), at an effect or a `when` in what gives `filter` its
   function, which COLL-30 forbids and the model lets pass, at a name that nothing binds under
   `:init` in the head of an island, which the model overlooks, and where the elements of a
   `for-each` have different start values at one reader: the question NR-74 stands there, too, but
   the model lets each element have its own (#471).

Islands, ports, sources, time and ids add the boxes of their chapters, each a place where the model
is not determined: `signatures`, `output-status`, `emit-hint`, `builtin-targets` and `effect-purity` at
effects; `cluster`, `offline`, `time-values`, `rates` and `island-rasters` at the head of an island
and at its time; `device-entries`, `fallback`, `signatures` and `show-engine` at devices and at what the
show sends; `event-ids` and
`call-sites` at ids; and the questions NR-40, NR-68, NR-69, NR-73, NR-74, NR-75, NR-76 and NR-86. Where
the program has an error as well, the engine gives the findings it is sure of beside the reason. Its
own limits are `faster clocks than the engine counts`, `later events than the engine counts`,
`longer times than the engine counts`, `more events than an Int counts` and `more messages than the
engine keeps`, at more than 1 048 576 on their way.

Versions, `Stored` and transitions add `journal`, where an exact island saves; `shapes`, where a
cell or a `Stored` goes on under another type; `gpu-state`, where a swap leaves a cell without a place
that holds a value on the GPU; `hints` at `Keep` and `Moved`; `show-engine` at an
effect in a branch of an `xfade` while another one runs; the questions NR-40, NR-42 and NR-60 of
which place a cell has for a swap; NR-91 at a name that is the whole pattern of a branch of an
`xfade`; NR-97 where the time and the weight of a missing element of a `retain` do not end in one
tick; and NR-99 at a Control with `:slew` after a swap. Where the model says something else than the
rules of a swap or a restart, the engine stops for `fault of the model` (#471), such as at an input
of an island, at a definition that changed, or where modules stand in another order and a value that
goes on has a type of theirs, and at any swap of a version that holds a `readback`, whose state the
model begins anew without a loss under its name (#387); `src/session/` and `src/compute/swap.rs` list these places. It does so,
too, where a module defines a name with a `/` at its end or a port called `module` or `use`, and where
a `random` or a `new-id` stands in a part of a function that nobody knows.

Every reason at which the model gives values or reports an error among the programs compared
stands in `conformance/stops.txt` with the issue that brings its part or asks its question; a line
no compared program needs would fail the comparison (ADR-0054 sentence 7). So some reasons stand
there although the model is not determined at what they name, because it reports an error elsewhere
in the program: `rewrites`, as in `(let [a (+ true 1)] (prev 1 2 3))`, where no sentence says that
the error comes before the box, `NR-88`, as in `(+ (pulse-every 0) 1)` (both #362), and `NR-41`,
`NR-90`, `NR-94` and `NR-96` (#456). `type at a port` (#356, #388) stands there for a port whose type
is no type, as in `(x nt :from a)`. Most of these programs are broken ones (`conformance/README.md`).

Some reasons stand nowhere, although outside the compared programs the engine meets them where the
model gives a verdict:

- `literal beyond Float` (#363), where the model gives values, and `more findings than the engine
  counts`;
- `capital and small letters` (#454);
- `unicode`, only where a newer Python than 3.11 runs the model and knows the character, which needs
  no issue as long as `.github/workflows/engine.yml` judges with 3.11;
- `function as a message` (#434);
- `bare name that reads` (#371): the bare name of an operator that reads stands under `:init` in the
  head of an island or in the declaration of a Control. PORT-22 wants `E-FREI-01` there, the model
  of `spec-commit` gives no finding, and where the operator reads what it starts, there is no end to
  reach;
- `no line of a script`, where the model gives a verdict only if it never comes to the script;
- `signatures` (#356), at a script that sends a number without a point to a `Float`, also in a field
  of a record or in a case, and at an output of `main` that also gets a message read from an output
  of `main` or from a Control, as in
  `(send (count (port main q :read :all)) -> q) (send (port main q :init 2) -> q)`.

`NR-93`, `NR-95`, `depth`, `fn-flow`, `instances` and the five reasons for a part that nobody knows
have no line, as the model is not determined at them among the programs compared, and neither have
the limits of the engine. The stops at `non-finite` in a binding nobody needs that holds a
`reset-when` with `(entered?)` in its body, or a `prev` in a branch that never runs, are what #377
asks (INCR-01, INCR-27).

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
                      line and place, and the counters of its size and depth (ADR-0053 sentence 5)
src/leaf.rs           what a leaf is, by its text
src/unicode/          which characters are digits, and in `normal/` a text in the form NFC (DEVICE-61): the
                      tables, what makes them, and the licence of Unicode for them
src/block.rs          the lines of a block that say how it is taken: ;; ===, ;; --- and ;; @
src/module.rs         several modules as one program: which belong to it, and what each name means
src/part.rs           the reasons to stop: the part a program needs next
src/scope/            the expressions of a program: what each node is, what each name means, where
                      the state is, and the findings that need no types
src/hints.rs          the hints of reset-when and every-when (RESET-05, EVERY-15) and of what
                      a fn reads elsewhere (FN-17)
src/calls.rs          the two hints of reset-when and every-when where a body reaches into calls
src/op.rs             the eight operators and how many arguments each takes
src/collection.rs     the operations over collections and what each takes
src/library.rs        the names of the library over numbers, vectors and colours, and how many arguments
                      each takes
src/check/            the checker of types, and all findings together
src/half.rs           a number in binary16, and the colours of a raster in it
src/column.rs         columns of values with their masks
src/compute/          one tick: a column for each expression, the instances of the calls and their
                      cells; and in kernel.rs, held.rs, loops.rs, outside.rs, pooled.rs and same.rs
                      what computes on the GPU as a kernel
src/kernel.rs         a kernel, and what a device has to do that computes one
src/shelf.rs          values that come one after another and all stay, such as the versions of a program
src/reading.rs        which texels a `texel` or a `sample` reads, and how they are mixed
src/arithmetic.rs     Int in 32 bits, wrapping, and the way from a Float to one
src/island.rs         the clocks of the islands
src/session/          the run of all islands beside each other, its restarts and its swaps, also one that plays
src/stored.rs         what a program declares as Stored, and what each holds in a run
src/port.rs           the outputs, their messages and what a tick reads of them
src/source.rs         Controls, triggers, devices and the script: what `show` sends
src/device.rs         the kinds of device, what a declaration of one says, and what `output` gives something to
src/osc.rs            messages of OSC, out of a packet
src/message.rs        a message as the line of a script that delivers it
src/dmx.rs            light as sACN and as Art-Net, and when a packet of it is due
src/light.rs          where the lamps of a program stand, at each time of `show`
src/network.rs        the devices that a program opens on the network while it plays
src/effect.rs, src/time.rs, src/identity.rs
                      what the three folders share of effects, of times and of ids and `random`
src/shown.rs          a value and an effect as text, as the model shows them
src/project.rs        a program out of several files, and in which of them a line of it stands
src/picture.rs        a value as a picture, and that as a PNG
src/play.rs           a program that runs on while values and new versions come in, and its recording
src/command.rs        what one can ask the engine for: data in, data out
src/json.rs           data as JSON
src/files.rs          what the commands read from files, also when they change, and write into them
src/mcp.rs, src/mcp/  the commands for a client of MCP
src/line.rs           the command line, for every program that is the engine
src/main.rs           the command fugator, below
tests/                relations every answer keeps, whatever the program (AGENTS.md rule 30); in
                      tests/shared/ programs that the tests of gpu/ use too
conformance/          the comparison with the model, on whole and on broken programs, and the list of
                      reasons to stop
gpu/                  the part that computes on the GPU, a workspace of its own and the only one with
                      crates from outside (ADR-0117)
deny.toml             the licences those crates may carry (ADR-0083)
```

A program goes through `scope`, then `check`, then `compute` for each tick. Each of the three is a
folder: its `mod.rs` holds what the parts of the language share and the walk over the program,
which matches the head or the role of a node and calls into the file of its part. A part has the
same name in all three:

| File | The part | scope | check | compute |
| --- | --- | --- | --- | --- |
| `literal.rs` | leaves that are values | | x | x |
| `operators.rs` | the eight operators | | x | x |
| `library.rs` | the names of the library over single numbers and `Bool` | | x | x |
| `components.rs` | `dot`, `cross`, `length`, `distance`, `normalize`, `rgb`, `rgba` | | | x |
| `names.rs` | names, field paths, `let`, `do` | x | x | x |
| `branch.rs` | `if` | x | x | x |
| `state.rs` | `prev` | x | x | x |
| `renew.rs` | `reset-when`, `every-when`, `every`, `pulse-every`, `(entered?)` | x | x | x |
| `function.rs` | `fn` and the calls of its value | x | x | x |
| `defop.rs` | definitions, signatures and calls, also of a method | x | x | x |
| `collections.rs` | lists, pools and the operations over them | x | x | x |
| `each.rs` | `for-each` | x | x | x |
| `record.rs` | records, enums, what builds a value of one, `with` | x | x | x |
| `matching.rs` | `match` and its patterns, `xfade` | x | x | x |
| `interface.rs` | interfaces, instances, `derive`, and what type variables stand for | x | x | |
| `raster.rs` | `rel`, `vox`, `size-of`, `generate`, `select` and what computes on the GPU | x | x | x |
| `reading.rs` | `texel`, `sample`, aggregates over a raster, and vectors | | x | x |
| `readback.rs` | `readback`, in `scope/state.rs` beside `prev` | | x | x |
| `effect.rs` | `send`, `emit`, `output`, `(nothing)`, `when` | x | x | x |
| `island.rs` | `defisland` and the words of its head | x | x | |
| `port.rs` | `port`, `:in`, `:out`, events and their `count` | x | x | x |
| `stored.rs` | `Stored`, `(stored x)`, `Save` | x | x | x |
| `source.rs` | `Control`, `Trigger`, `control`, `fired?` | x | x | |
| `device.rs` | `Pen`, `OscIn`, `DmxOut`, `ok?`, `ready?`, `age` | x | x | |
| `time.rs` | `now`, `tick-dt`, `tick-rate`, `seconds`, `cycle`, sums of times | x | x | x |
| `identity.rs` | `random`, `random2`, `random3`, `new-id`, `id-of`, `hash`, `hash-float` | x | x | x |

Beside them, `scope/unknown.rs` passes over what nobody knows and `check/unknown.rs` holds its type
and what meets it; `scope/purity.rs` finds where state arises over the calls and `scope/eager.rs`
which bindings are computed though nobody reads them, `scope/small.rs` whether something stands for
each element of a `for-each` (COLL-56), `scope/shown.rs` which size the text shows a raster to have;
`check/types.rs` holds the types and `check/later.rs` what can only be told once they are known,
`check/hidden.rs` what the model does not see of them beside a reader of a port,
`check/on_the_gpu.rs` what is found in a GPU body, and `check/looped.rs` where a loop there gives a
value on the GPU that has the type of its start value;
`compute/instances.rs` holds the instances of the calls, `compute/cells.rs` the state between two ticks,
and `compute/lifted.rs` computes what is lifted over rasters; `compute/kernel.rs` builds kernels, with
loops and lists in `compute/loops.rs`, what comes from outside in `compute/outside.rs`, the elements
of a pool and their state in `compute/pooled.rs` and what all texels share in `compute/same.rs`;
`compute/held.rs` says what a node gives there, and
`compute/trace.rs` computes a kernel on the CPU. `scope/modules.rs` reads `module` and `use`;
`check/swap.rs` holds the types of the cells and `compute/swap.rs` what another version takes over of
them; `compute/fade.rs` computes `xfade` and `compute/retain.rs` `retain`.

Every tick comes through a recording of what came in (`Recording`), beside the clock what a script
says happens at the Controls, triggers and open inputs, so that a run can be computed again from it
(ADR-0053 sentence 5).

## The command

`fugator run show.fuga lib/ --size 640x360 --ticks 60 --pictures out/` computes a program without a
window and writes the picture of each tick, `out/000001.png` and so on; a file of that name is
overwritten, every other one stays. With `--json` its answer is data instead of lines of text, with
the names that the model uses over MCP (`model/mcp_server.py`):

```
{"findings": [{"code", "file", "line", "error"}], "ticks": [{"value", "effects", "picture", "no_picture"}],
 "stops", "where": {"word", "file", "line"}}
```

- `picture` stands only where one was written, and `no_picture` only where `--pictures` asks for one and the
  value is none: it says why, such as that the texels are `Int`. As text that is one line, `picture  none from
  tick 1 on: …`, until a tick has a picture or another reason.
- `stops` stands only where the engine stopped, with its reason; the ticks before that are those of a shorter
  run. `where` names the word and the line that gives the reason, if it is one place that the engine knows: a
  name that nobody knows, a type, the head of a form, a line of the script or one between two versions. As
  text that is one line, such as `stops    unknown name: hel, line 2`. A stop that only a tick brings, such
  as `non-finite`, has no place, unless it is a line of the script that stops it, and as text `run` says
  behind which tick it came: `stops    non-finite, after tick 2`. The lines of those ticks it leaves out
  then, but for the ones with a picture.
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
- A file that cannot be read tells no name. Where a `use` names a module that no file is, and such a
  file writes `module` before that name, the error of that file is reported in the place of the missing
  module.
- `--size` is the size of reference of `main` (RASTER-16). Without it a program is computed as one of
  which nobody names a size.
- The picture of a tick is what the output shows to which the program gives one with `output`, `main` or one
  of a `Venue`. It stays until another one is given (DEVICE-63), also over a swap; of several outputs it is
  that of the one which was given something first. A program that gives none shows the value of `main`.
- A picture is a raster of `Float` with two axes, in greys; any other value is none. A picture output shows
  a `Float` `v` like `(rgb v v v)` (DEVICE-68), and a file holds the colours that a picture output would
  show, so that 0.5 stands in a PNG as 188 of 255 (package #419, N92). The files are not compressed, as the
  engine has no crate for that (ADR-0059 sentence 2).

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
a script says behind its tick (ADR-0091), so `speed 1.5` for a Control, `flash` for a trigger and `world
cmd 7` for an input without `:from`.

- A tick of `main` begins every sixtieth of a second and one of `show` every 120th (ISLAND-23, PORT-27),
  and none of them begins before its time; the ticks of a faster island are computed together, with the
  tick of `show` before them. A line goes to the next tick of `show`; the end of the input ends nothing.
- A value is an expression over the definitions of the program, as in a script. A line that the engine
  cannot take, such as `1` for a Control of `Float` or one that is no text in UTF-8, is refused with the
  reason, and the run goes on as if it had not come. The reasons are those of the engine where it stops.
- A number, `true`, a string, a keyword, and `list`, `vec2`, `vec3`, `ivec2`, `ivec3`, `rgb` and `rgba` over
  such are judged at once. Any other expression, such as a record, has the engine read the whole program
  again, which in one of several hundred definitions takes longer than a tick.
- `--record` writes the program into a new file, and behind it each line that was taken with its tick of
  `show`, as a script and at once. `fugator run evening.fuga` with the same `--size` and as many ticks
  gives the same run again, to the bit (ZS-10); what `fugator-gpu` has recorded, `fugator-gpu` gives again
  on the same GPU. In this way a film of an evening can be computed the day
  after with `--pictures`.
- The lines `;; @` of the file itself are the comments that they are for Fuga: they belong to a
  rehearsal. A file of several versions, with lines `;; ===`, is only rehearsed.
- No tick is left out. One that was done only after the next was to begin says how `late` it was, and
  those after it follow without a pause until they are on time again. What `:on-overrun` and
  `:max-catchup` do instead no rule says yet (box `overrun` of `60-islands`).
- What a tick gives is told at once. Where the engine stops at a tick of an island before the next one of
  `main`, that of `main` has been told already; `run` leaves it out.

#### Messages in, light out

The engine opens each `OscIn` and each `DmxOut` that a program declares (chapter `86-devices`):

```
(OscIn sensor :port 9000 :timeout 2.0 :out [(abstand Float :init 3.0) (schritt (Events Unit))])
(DmxOut boden :universe 1 :in [(kreis Float :at 1 :count 12)])
```

- `OscIn` listens on its port on every network of the computer, for messages and bundles of OSC 1.0 over UDP.
  The messages of a bundle count in their order and all at the time at which it comes in (DEVICE-05); the
  engine does not wait for the time that it names. What has come in goes to the next tick of `show`, up to
  1000 packets or 128 KB of a device; what comes faster than that is lost.
- A message becomes the line of a script that delivers the same, such as `sensor abstand 1.5`, and is judged
  like one that is typed. So `--record` writes it down, and `run` gives the same evening again without the
  sensor (ZS-10).
- A message that no entry takes, by its address or by what it holds, does nothing (DEVICE-12). The command says
  so once for each address, up to 100 of them in each version. It says so, too, where the entry has a type that
  the engine lacks, such as `TouchPoint` (#598), and where no line can write the value: it needs `vec2` or
  another name of the library that the program has given a meaning of its own, or lies more than 64 values deep.
- No sender brings a show to its end: of what a slow island has still to read, half of the room is for what
  comes from outside, and a message that does not fit in there is lost like one that no entry takes.
- `DmxOut` sends its universe as sACN (ANSI E1.31), at most 44 times a second while something moves and once a
  second at least; when the program ends or no longer has the device, it says that no more comes. Broken off
  with Ctrl-C it cannot, and a receiver finds out after 2.5 seconds; so a show ends with the line `;; end`.
  Which universes it sends it does not announce (universe discovery). Without
  `:address` it goes to the multicast group of the universe, on the network that the system takes for that,
  with `:address "10.0.0.7"` to there alone. Nothing says yet how `:protocol` is written, so a device that has
  one stays closed. Art-Net the engine can write, but nothing asks for it.
- What a tick gives a lamp counts from the time of that tick on, also in an island whose ticks are computed
  together with those before it.
- A device that cannot be opened, as another program has its port or the network is not there, is gone for the
  program: `ok?` is false (DEVICE-52). Once a second the engine tries again. A device that lacks its `:port` or
  its `:universe` is not opened (W-HINWEIS-23). A swap opens one again only where something else than its
  entries or its `:timeout` has changed (DEVICE-54).
- What a `Pen` does the engine does not see; it comes in as lines.
- `run` opens nothing. Which lamps it would have lit stands among the effects of its ticks.

#### Changing it while it plays

Save one of its files, and the program goes on as the new version from the next tick of `main` on: with
its state, as a swap keeps it (chapter `69-swap`), and with each Control where it was moved to (SRC-16) and
what `show` sent of it last (SRC-24). A file that comes into a folder that was named, or leaves it, counts as
well. This is the swap that a block with a line `;; === swap k` rehearses, and `run` gives such a block the
same values.

What cannot take its place does not end the run. The old version plays on, standard error says `kept` with
the reason, and the next time a file is saved is the next try:

- The new version has an error: its findings stand behind the reason. A file that cannot be read, or that has
  become empty, is no version either.
- It has no place for something that the old one holds, such as a counter whose name is gone (SWAP-12,
  SWAP-14). It waits: the line `;; confirm` on standard input takes it and lets go what is lost, and
  `--confirm` says so beforehand for every version of this run. A line that came before the loss was told is
  refused. The agent that changes a program does not decide this for the one who plays it.
- The engine stops at it, in the swap or in its first tick. It does so where the model that judges it
  (`spec-commit`) does, at a raster or a pool on the GPU that a `prev` or a `readback` reads, so at every
  feedback of a picture (box `gpu-state`, #575), and at what its list of reasons names, above all at a program
  that brings back an island that a swap took away (`fault of the model`, #471).
- It could read messages that the run has dropped, as no island of the old one could read them any more
  (`messages that the engine has dropped`). The run keeps what was sent in the last second at least, as long
  as that is no more than half a million messages; so this takes a longer `:offset`, a slower island, or very
  many messages.

The run itself reads and checks a version, between two ticks, and computes its first tick before it takes it.
One of 600 lines costs about 15 ms, once, and that tick, so the ticks behind it can be late; a version whose
first tick takes long holds up the old one, also when it is refused then. Each version that was read stays
in memory, about 30 to 50 KB for one of 20 KB.

The command looks at the files 20 times a second and reads one once it stands still between two looks. A
program that writes a file in pieces, with a pause between them, had better write another file and give that
its name: the first piece can be a version by itself, and with `--confirm` it lets go what the whole still
needs.

`--record` writes each version behind a line `;; === swap k`, with `confirm` where a loss was let go. If
nothing came in meanwhile, `run` computes the recording again. With lines `;; @` as well it does not yet, as
ADR-0091 refuses a script beside several versions; the recording holds both all the same. While it plays,
the recording is none of the modules in a folder that was named, but the next time it is one like any other
`*.fuga`, so it belongs in another folder.

#### What is told

With `--json` each thing that is told is one line of data, in the order it happens:

```
{"findings": [{"code", "file", "line", "error"}]}
{"took", "at", "after"}
{"refused", "reason"}
{"device", "open" | "gone" | "closed"}
{"heard", "at", "after"}
{"missed", "device", "reason"}
{"tick", "value", "effects", "picture", "no_picture", "late"}
{"swapped", "findings"}
{"kept", "where", "findings"}
{"stops", "where"}
```

`findings` stands first and once; where one is an error, nothing follows. `at` is the tick of `show`, 120 in
a second, and `after` the number of the last tick of `main` before it, 0 before the first. `device` is the
name of one, with what it is `open` as, why it is `gone`, or that the program no longer has it, `closed`.
`heard` is a line that came from a device, as `took` is one that was typed, and `missed` a message that
nothing was taken of. `tick` is the number of the tick of `main`, counted from 1, 60 in a second, and `late`
stands there in milliseconds, only where the tick was late. `swapped` is the number of the first tick of a new version and `kept` the reason
why the old one plays on; the findings beside them are those of the new one, and `where` is a place in it.
Without `--json` the ticks are the lines that `run` prints, and what was refused, missed, swapped, kept or
late, how it is with a device, and why there is no picture, stands on standard error; what was heard does not. The
same comes from `fugator::command::perform`, and without a clock from `fugator::play`.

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
| `look` | | the last tick of the program that plays, with its picture |
| `stop` | | the same, and ends it |

- The data of an answer are those of the command line with `--json`, as text and as `structuredContent`,
  but a value is cut off after 4000 characters, and in the answer of `run` ticks that show the same, one
  after the other, are one entry whose `times` says how many; what is left out of a value that is cut short
  can differ in them. A picture stands behind them as an image in PNG, and the data call it `image 1` and so
  on. `no_picture` stands at the ticks whose picture was asked for, and else at a raster that is none, such
  as one of `Int`.
- A program that plays opens its devices, as `fugator play` does. `devices` says at `play` and at `look` how it
  is with each, and `missed` which messages came that nothing was taken of.
- `plays` says whether the program goes on. Where it does not, `stops` says what the engine lacks for it,
  and `problem` what else ended it, such as a recording that cannot be written.
- A `program` is the text itself. A `file` and the `others` are named in the folder that the command was
  given, and so is the new file of a `record`; what lies outside of it, also behind a link, is neither
  read nor written. Without a folder there are no files.
- `run` computes up to 600 ticks, and after twenty seconds it begins no other one of `main`: the answer
  then has those that are done, and `stops` says that the time was over. A `size` has up to 4 194 304
  texels, as 2048x2048 has, and a picture with more of them is not given.
- Each `run` and the program that plays are computed in a process of their own (`fugator mcp --apart`). A
  call without an answer after thirty seconds is ended with its process, and so is what plays where the
  call was for it. A program that takes all time or all memory costs only its own call in this way.
- An answer comes when the tick that is being computed is done, and one after the other. When the input
  closes, the server answers what it was asked before, and ends with all its processes.

## Where a new part of the language goes

A part gets a file of its own in each of the three folders, or a place in one of the files above,
and one arm in each walk. The arm calls into the file of the part; only what is a single line may
stand in the arm itself. In this order:

1. `scope/`: `Walk::enter` (`scope/mod.rs`) calls a method that reads the form, gives its node a
   [`Role`](src/scope/mod.rs) and puts what stands in it on the stack of the walk. A form with a
   head gets an arm at its head, a literal in square or curly brackets one at its bracket, before
   the head is asked for. A role holds the numbers of the nodes it needs, so that the other two need
   not read the form again. What brings state says so with `state_in_a_start` and `state_in_a_fn`,
   and counts in `scope/eager.rs`; what the hints on `reset-when` and `every-when` reach counts in
   `src/hints.rs` and `src/calls.rs`.
2. `check/`: the role in `Checker::node` (`check/mod.rs`) calls `check_…`, which returns what is
   known of the node; the compiler asks for this arm. A type that is made of others, such as a list
   or an option, is a new `ShapeKind` in `check/types.rs` with its parts; the walks over types go
   over the parts and need nothing new. Compare two types with `can_be_one`, never with `==`, which
   compares their numbers in the table. What depends on types that are not fixed yet is a new
   `Later`. A type that a signature names is one of `Declared` (`scope/defop.rs`): `Walk::declared`
   reads it, `lacking_type` gives up the reason to stop there, and it gets its type in
   `Checker::of_signature` (`check/defop.rs`).
3. `compute/`: a node begins once what decides about it is computed (`begin_…`), names what it
   needs (`needs_of_…`) and is computed (`compute_…`). `begin`, `needs` and `compute` in
   `compute/mod.rs` get an arm each, as far as the part has something to say there; the compiler
   does not ask for these. A new kind of value is a variant of `Data` (`src/column.rs`); the
   compiler asks for it wherever lanes are taken apart, and at `=`, all in that file. What lives
   from one tick to the next is a map of `Cells` (`compute/cells.rs`), found by instance and place
   and taken away in `Cells::take_away`. A key that makes several instances of one call goes into
   `Way`.
4. `src/part.rs`: the heads that the engine now has leave their reason to stop. What the part still
   lacks keeps one, and what no rule says gets one with the number of a question (`AGENTS.md`
   rules 5 and 26); the comment at the top of the file says what it is about. Where one node gives the
   reason, `Walk::open_at`, `Walk::unstated_at` and `Checker::leave_open_at` keep it, so that a command can
   say the word and the line.
5. `conformance/stops.txt`: the line of a reason goes once no compared program needs it, as the
   comparison then demands (ADR-0054 sentence 7).
6. `tests/`: a file for the part, with relations every answer keeps and no expected value
   (`AGENTS.md` rule 30).

A definition on the top level, such as `defrecord`, needs more, as the program may use its names
before it stands there:

- The definitions are read before the walk: `Walk::define_types` (`scope/record.rs`) reads the
  records and the enums, then the interfaces, and `Walk::define` (`scope/defop.rs`) what a call of
  its name means: every `defop` and the methods. `Scoped::main` (`scope/mod.rs`) leaves them out of
  `main` (TICK-03).
- A head that a definition of the program makes is asked for in `Walk::enter` where `defined` and
  `builders` are, and on the top level a head with a capital letter is a declaration before that
  (TICK-05).
- `Declared::of` knows the plain types; one that the program defines stands in the table
  `Walk::types`, which `Walk::declared` asks first.
- A type with a name is `Type::Defined` with the number of its definition in `Scoped::types`. So a
  record that holds a list of itself has no end to reach. A kind of type with a name whose parts
  differ from use to use is a `ShapeKind` that holds that number, with only those parts.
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
