# speed

Has the engine become slower? `run.py` counts what it needs for the programs of `../benches/programs/`
([ADR-0194](../../docs/decisions/ADR-0194.md)). `.github/workflows/engine-speed-nightly.yml` runs it every night on
`main` and keeps one issue of what needs clearly more than before, "engine speed: n programs slower on main at ...".
No pull request waits for it.

## What is counted

For each program, the instructions of the processor and the bytes of memory that the engine asks for, all together and
also those that it gives back, each

- at the start: reading and checking the program, and its first tick;
- for a tick behind that: the mean of 10, 100 or 1000 of them, the more the less a tick needs beside the start.

It counts and takes no times, because the computers at GitHub differ from night to night, and one alone is up to 1.7
times as slow at one time as at another. What Valgrind counts differs by less than one in a hundred from one run to the
next, because the order in a hash map does. So a night can be held against the nights before it, without building their
engine again.

## What counts as slower

A count that is more than a tenth above the least of the last run and of those of the last thirty days, or a program
that does not come to its end: no count takes longer than fifteen minutes. The issue names the commit at which it was
least. A night in which the engine did not change counts nothing.

- What becomes slower little by little is found that way too, if it is more than three in a thousand each night.
- What is meant to need more leaves the list by itself once the runs with less are older than thirty days. So does what
  is not meant to, and after one run where the engine did not change for thirty days before.
- A program whose text changes begins anew, as one does that is new in the folder.

The run must be able to say both. So it starts at three small programs of its own, two of them the same and one with
more elements: it must find the third one slower and the second one not, else it ends without a word about the engine.

## What it does not see

- How much memory the engine holds at one time: it counts what is asked for, not what is there.
- What the graphics card does, and how long the engine waits for it.
- Threads: Valgrind lets one of them run at a time, so work that waits for other work costs nothing here.
- That memory is far from the processor. A tick that reads the same numbers in a worse order has the same count.
- Whose fault it is, where not the engine: a new Valgrind or a new system at GitHub can move a count a little.

For those, `cargo bench --bench ticks` takes times on one computer ([../README.md](../README.md)).

## How to run it

It needs Linux with Valgrind. From the root of the repository:

```
cd engine && cargo build --release --locked && cd ..
python engine/speed/run.py
```

It takes some minutes and prints a table. With `--history FILE` it holds the counts against those in the file and
writes its own behind them, so two runs with one file compare two states of the engine; `--engine` names another
engine than `engine/target/release/fugator`. One more program in `../benches/programs/` is counted too, from the next
night on.
