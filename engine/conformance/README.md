# conformance

The comparison of the engine with the model ([ADR-0054](../../docs/decisions/ADR-0054.md),
[ADR-0060](../../docs/decisions/ADR-0060.md) sentence 1). It has two halves:

- `model.py` asks the model of a checkout what it says to every program the engine is compared on,
  and writes one JSON line per program. The programs are those of ADR-0054 sentence 1: every
  example in Fuga with attributes that `python model/spec.py check` runs, every small program of
  `model/drivers/small.py` and every file of the corpus as `model/drivers/korpus.py` reads it,
  with the modules it reaches. Not compared are the examples in Python and the runs of
  `islands.py`, which are no programs (ADR-0054, "Vorschlag"). Beside them come programs that are
  broken, below.
- A program of the corpus is asked as one block of its modules, with no size, as `korpus.py`
  asks it. Where a finding lies in a module that `uses` reaches, `korpus.py` then counts it to the
  file it was reached from ([ADR-0075](../../docs/decisions/ADR-0075.md)); that is how the driver
  reports, not what the model says to the program, so the comparison takes the model's own answer.
- `src/` is the program `conformance`: it runs the engine on every line, in each of the two ways in which
  the CPU computes the texels of a raster ([../README.md](../README.md)), and judges each answer.
  `tests/` runs that program on answers made up there, to see that it fails where it has to.

Nothing here says what a program gives: every value, finding and effect the engine must give
comes from the model of the commit `../spec-commit` names, through `model.py` (`AGENTS.md` rule 30).

## Broken programs

A text half written is the normal case in live coding, and hardly an example is one. So `damage.py`
copies every example and every program of the corpus once per kind of damage, with one thing broken:
a bracket gone or of another kind, a character changed in a literal or in any leaf, a leaf gone or
written twice, two tokens swapped, a character gone or added. The model is asked what it says to
each copy, and the engine must say the same, as to any other program. Where the damage falls is
drawn from the seed and the text of the program alone, so the same commit gives the same copies on
every machine. In a block of modules or versions only what stands before its first separating line
is damaged, and a block with a script not at all: most of what falls on a line of the script would
only show that it is refused.

- `kept.jsonl` holds the programs worth keeping, one JSON array per line: the program, as small as
  it still shows the difference, and why it is kept. They are compared in every run. What they give
  says the model, not this file (`AGENTS.md` rule 30), and nothing reads the reason. Whoever finds a
  difference at a damaged copy, or at a program that the comparison does not hold, adds its smallest
  program here. Others are kept because without them nothing noticed a fault that
  [../mutation/](../mutation/README.md) built into the engine.
- `crashes.txt` lists how the model fails itself at broken programs, one line per failure in the
  form of `stops.txt`: the error of Python, the function it came from and the issue that repairs
  it. At such a program nothing is compared, except that the engine must not panic and that it says
  the same with a device. The list is empty now. A failure
  that is not in the list fails the comparison, and so does a line at which the model fails
  nowhere any more; it is struck when `../spec-commit` moves to a model that is repaired. A line
  names a place, not a cause: a second fault that fails in the same function with the same error
  hides behind it until the first is repaired. At any other program every failure of the model
  fails the comparison. Only where it reads a line of a script a `ValueError` of Python itself, such as at a number of
  5 000 digits, looks as if the model had refused the line.
- No rule bounds how large a size may be, and damage can make one very large. A copy that keeps the
  model busy for more than ten seconds, or for which it runs out of memory, is left out, and the
  comparison counts it as `left out`. Today these are some copies
  of one large scenario of the corpus. So is any program at which the stack of Python ends before the thousand calls
  inside one another that PURE-59 allows (box `depth` in `53-purity`): what it gives is determined, the model
  does not get there, and how far it gets hangs on which Python runs it.

## What stands in files

What a `File` reads is no program, so the source `files` compares it by itself: `files.jsonl` holds contents of files,
each a JSON array of the definitions of a program, the path, the type and the `:else` of its `File`, the content and
why it is there. `model.py` asks the model for what the `File` gives (`value_in_file`), or in which line the content
cannot be read (FILE-45), at each of them, at the same text in Windows-1252 and at damaged copies of it, twenty per
kind of damage. The engine reads the same bytes in a program that plays, and must give the same value, or name the
same line. What the message says beside the line is not compared, neither where it stands in the text of an `Error`
(FILE-46). The clock of the computer has the zone +01:00 on both sides. A copy with a power of four digits or more is left
out, as the model writes such a number out.

## What the host does with voices, late pictures and a new version

That a voice waits, goes on or jumps in a tick, and where in its sound (FILE-08 to FILE-12, FILE-96), no value of a
program shows. So the source `voices` compares it by itself: `voices.py` draws ninety programs with several voices whose
times go on, stand still and jump, and which come and go; thirty of them take sounds from a `Timeline`, whose clips each
give a voice of their own (LINE-36). In sixty more each element of a list has its sound, often from a function that stands
outside of the list. Most of all these programs another version replaces while they play, also one that has other files
under the same names (MEDIA-01, MEDIA-02) or other clips, and lines of the script say that pictures of a film and of a
folder were not there in time (MEDIA-05). `model.py` asks `voices_played` for each tick, and beside the voices for the
value of `main`; the engine plays the same program while the lines of its script come in. What is heard of it, no one
compares: how a voice fades, the model does not compute (FILE-09).

## What is unfinished

That a program has holes and that a `match` lacks cases is no finding (HOLE-02), so the source `unfinished` compares it by
itself: for each program of the sources `kept`, `examples`, `small`, `korpus` and `damaged` in which a `_`, a `match` or an
`xfade` stands, `model.py` asks what `check` lists there (`unfinished_text`), and the engine must list the same, with the
same lines, the same types and the same cases. Each entry of the list stands for a tick whose value is its text;
`src/unfinished.rs` writes what the engine says in the words of the model. Of a hole in a part of a declaration such as
behind `:port` the model says that it does not know the type, and so does the engine.

To hunt with other copies, and more of them:

```
python engine/conformance/model.py ../fugator-model kept damaged --seed 7 --rounds 10 > ../hunt.jsonl
cd engine && cargo run --release --locked -p conformance -- ../../hunt.jsonl
```

This run says `Result: FAIL` also where a line of `stops.txt` is needed only by the small programs;
what counts are its deviations.

## How to run it

From the root of the repository, with a checkout at the commit `engine/spec-commit` names:

```
git worktree add --detach ../fugator-model "$(cat engine/spec-commit)"
python engine/conformance/model.py ../fugator-model > ../verdicts.jsonl
cd engine && cargo run --release --locked -p conformance -- ../../verdicts.jsonl
```

`model.py` takes most of the time: it checks and runs every small program in the model, on all
cores. `model.py CHECKOUT kept examples korpus damaged files voices unfinished` leaves the small programs out, for a quick
look of less than a minute; the comparison with the model is only the one over all of them.
`--part kept` asks only about the programs of `kept.jsonl` and the voices, `--part most` about all others: GitHub keeps
the answers of the two apart. `--with WORD` leaves only the programs that hold a word, such as `--with generate` for
those that [../gpu/](../gpu/README.md) compares.
`conformance` takes `--stops FILE`, `--crashes FILE` and `--device FILE` for other lists and `--report`, after which
it fails at nothing; `.github/workflows/engine.yml` uses `--report` for the run on `main` against
the newest model.

## What model.py writes

One JSON array per program, `[source, case, program, ticks, size, verdict]`:

| Entry | What it is |
| --- | --- |
| source | `kept`, `examples`, `small`, `korpus`, `damaged`, `files`, `voices` or `unfinished` |
| case | the program itself, or for the corpus the name of the file; for `files` the bytes in the file of the source `x` of the program, each as the character with its number |
| program | the text the engine reads, every module of it in one block; `null` where it is the case |
| ticks | how many ticks the program runs: four, or for an example as many as its attributes name; for a damaged copy as many as for its program, for `unfinished` none |
| size | `[width, height]` where an example names the size; `[]` for an example that names none, where `main` has no size of reference; `null` for a small program and the corpus, where no one names the size (RASTER-17); for a damaged copy as for its program, for a kept program `[]` |
| verdict | what the model says, below |

| Verdict | The model |
| --- | --- |
| `["values", findings, values]` | gives values; the findings are warnings; for `unfinished` the entries of the list are the values |
| `["values", findings, values, effects]` | the same where the size is not `null`, with the effects of each tick |
| `["error", findings]` | reports an error; for `files` the finding `E-UNREADABLE`, a code of no rule, stands for a content that cannot be read, with its line |
| `["open", question, findings]` | is not determined: it stops at a box or an open question, maybe after findings |
| `["refused", line, why, findings, question]` | says that this line `;; @` of the script is none, such as one whose value has a finding, reads something or is not finite (SRC-06, SRC-33), or that this line `;; ===` between versions is none (ADR-0076). The findings are those of the program without its script, none at a line between versions, and the question is what is not determined there, or `null`. Where the model fails at the program without its script, that is the verdict. A `ValueError` whose text begins with the line is taken for that, every other error of Python is a `crash` |
| `["crash", text]` | failed itself; the text begins with the error and the function it came from, such as `KeyError in id_on_the_gpu: …` |
| `["left out", why]` | came to no end with it, as said above; nothing is compared |

The lines `;; @` of a program (ADR-0091) come into the engine as they do into the model: as the
script of the block, through the recording of the run (`Recording::of_block`).

A finding is `[code, line]`. A value or an effect is written as the model shows it (`show_value`,
`show_effect`). The comparison takes two such texts as the same where they are the same apart from
their numbers, and every number is the same number of the same kind: an `Int` by its digits, a
`Float` by its bits, read in 64 bits, which hold every value of 32 bits exactly, and with the sign
of zero. So `1.0000000200408773e+20` and `1.0000000200408773e20` are the same, `1` and `1.0` are
not, and the engine shows a `Float` by its value in 64 bits, not by the shortest text of 32. The
small programs and the corpus show no effects (ADR-0057, "Folgen"), so there none are compared
(ADR-0054, "Entscheidung").

Where `main` has no expression, a tick of the model has no value, and it shows that as `None`
(TICK-04); the comparison takes a tick of the engine without a value for it.

## How an answer is judged

| The model | The engine | Judged |
| --- | --- | --- |
| gives values | the same findings, and in every tick the same value and the same effects | the same |
| reports an error | an error with the same findings | the same |
| is not determined | stops, or reports only findings the model gives | allowed (ADR-0054 sentence 4) |
| refuses a line of a script or between versions | stops at this line because it is none (`REFUSALS` in `src/compare.rs`), with only findings the model gives | the same |
| refuses a line of a script, and the program without it has an error | an error with the findings that the model gives without the script: nothing computes such a program, whatever its script says | the same |
| refuses a line | stops anywhere else or for something else, with only findings the model gives | a stop, as at the program without its script: it holds only if its reason stands in `stops.txt`, or if that program is not determined |
| gives values or reports an error | stops, with only findings the model gives | a stop: it holds only if its reason stands in `stops.txt` (sentence 6) |
| anything | anything else, or a finding the model does not give, an error without a finding that is an error, or a panic | a deviation |
| fails itself | anything | a deviation: the comparison cannot judge the program; at a broken program allowed if the failure stands in `crashes.txt` and the engine does not panic |
| came to no end with a damaged copy, or is deeper than the stack of Python | is not asked | allowed and counted |

The engine computes a large raster in blocks and a small one without them, a long loop as a kernel and a
short one round by round, and the programs here have small and short ones. So it answers each program twice:
once without blocks and once with every raster in blocks, on two threads, and every loop as a kernel. What
the table says of its answer holds for both, and where the two are not judged alike, that is a deviation, too.

Every program with a `generate` or a `pool` in its text runs a second time, with a device that takes
the steps of each kernel on the CPU (`src/device.rs`), and the engine must say the same as without it,
whatever the model says to the program: what computes on the GPU means what it means on the CPU
(GPU-16). It may stop there for a reason in `device.txt`, with the same findings. Anything else is a
deviation, a panic too. What a GPU computes of the same kernels is compared in
[../gpu/](../gpu/README.md).

Findings are compared as a list without their order: the same codes in the same lines, each as
often. The comparison fails at every deviation, at every stop whose reason the list does not name,
and at every line of the list at which the engine stops nowhere, among all programs (sentence 7).
It also fails when it compared no program.

## stops.txt

The list of reasons to stop: one line per reason, the reason and then a space, `#` and the number
of the issue that brings the part the engine lacks, such as

```
records #323
```

A reason is what the engine names when it stops; it holds no ` #` and begins and ends with no
space. The list has no other lines, and no reason stands in it twice. Striking a line is class A, any other change class B
(ADR-0060 sentences 3 and 4).

## device.txt

The reasons for which the engine stops only with a device, in the form of `stops.txt`, each with the
issue that brings what is missing. `../README.md` says where that is ("Nothing falls back to the CPU in
silence"), and names more reasons than this list: a line belongs here only once a program of the
comparison needs it, and it fails the comparison where the engine stops for it nowhere. So a new program
at which only a device stops fails first. If the README names the reason for what the program does, the
line comes with the program; if not, it is a fault of the engine. The other way round, where a device
computes what is too much for a tick on the CPU, there is nothing to compare: such a program does not
belong here, or it asks for fewer texels.
