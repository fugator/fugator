---
type: rule
id: EVERY-07
title: "Die Zeit im Körper"
status: decided
source: "korpus/befunde.md E14"
decisions:
  - "[[ADR-0056]]"
---
# EVERY-07 Die Zeit im Körper

> `tick-dt` im Körper ist die Summe der äußeren `tick-dt` seit dem letzten Lauf, `tick-rate` der Kehrwert.

Wortgleich aus E14, wie [[ADR-0056]] es unter Z1 zitiert; kern 7 Nr. 9 sagt: „`tick-dt` im Körper ist die Summe seit dem letzten Lauf.“ Was beim ersten Lauf gilt, sagt [[EVERY-08]]. `tick-rate` ist überall der Kehrwert von `tick-dt` in Sekunden ([[ISLAND-30]]); `tick-dt` ist eine `Duration` ([[TIME-04]]), und `seconds` gibt sie in Sekunden ([[TIME-10]]).

Das Beispiel aus P7: `main` rechnet mit 60 Hz, und der Körper läuft in den Ticks 0, 3 und 6. In Tick 3 und 6 ist `tick-dt` im Körper die Summe dreier Perioden, 50 ms:

```fuga clean value=60.0,60.0,60.0,20.0,20.0,20.0,20.0
(let [t (+ (prev t -1) 1)]
  (every-when (= (mod t 3) 0) tick-rate))
```

```fuga clean value=0.01666666753590107,0.01666666753590107,0.01666666753590107,0.05000000074505806,0.05000000074505806,0.05000000074505806,0.05000000074505806
(let [t (+ (prev t -1) 1)]
  (every-when (= (mod t 3) 0) (seconds tick-dt)))
```

Die Summe ist genau, auf die Einheit des Rasters ([[ISLAND-27]]). `tick-rate` und `seconds` sind gerundet ([[ISLAND-30]], [[TIME-10]]) und zeigen bei 60 Ticks je Sekunde eine Einheit mehr nicht. Hier ist die Summe im ersten Lauf eine Periode ([[EVERY-08]]) und danach drei; wäre sie weder das eine noch das andere, käme 0:

```fuga clean value=1,1,1,3,3,3,3
(let [d tick-dt
      t (+ (prev t -1) 1)]
  (every-when (= (mod t 3) 0)
    (if (= tick-dt d) 1 (if (= tick-dt (+ d d d)) 3 0))))
```

Fehlt der Bedingung ein Wert, läuft der Körper nicht ([[FAIL-06]]), und die Zeit zählt weiter:

```fuga finding=W-HINWEIS-30@2 value=60.0,60.0,_,20.0
(let [t (+ (prev t -1) 1)]
  (every-when (if (= t 2) (raise "x") (= (mod t 3) 0)) tick-rate))
```

## Modell

Was `tick-dt` an einem Ort ist, sagt der Tick: Im Körper eines `every-when`, das in diesem Tick läuft, ist es die Zeit seit dessen letztem Lauf, sonst das `tick-dt` der Island ([[ISLAND-27]]). Liegt der Ort in mehreren solchen Körpern, gilt der innerste. Ein Operator rechnet an seiner Instanz, also im Kontext des Aufrufs (kern 3 Nr. 8); ein `fn` dort, wo er steht (kern 3 Nr. 4). Die Summe hält eine zweite Zelle am Ort der Form: Jede Aktivierung zählt das äußere `tick-dt` dazu, und ein Lauf nimmt sie und beginnt sie neu.

Fallen Ticks aus, vergeht zwischen zwei gerechneten Ticks mehr Zeit, als `tick-dt` sagt ([[68-lag]]). Ein `Lapse` hält deshalb drei Längen nebeneinander, und ein `every-when` zählt jede für sich zusammen: `tick-dt`, wie ein Programm es liest, die ganze Zeit, die die Sprache selbst zählt ([[LAG-14]]), und den Teil davon, der keine Lücke ist. Was erst in diesem Tick zu rechnen beginnt, hat keine Lücke gesehen ([[LAG-15]]); ob das so ist, sagt ein späteres Kapitel, das die Kontexte kennt (`BEGINS`).

```python
BEGINS = []               # functions(place, body, run): does a branch around the place, in the body at that place, begin to compute in this tick (46-entered)


@dataclass(frozen=True)
class Lapse:
    """The time from one computed tick to the next, in units of show time."""
    dt: int               # tick-dt, as a program reads it
    whole: int            # all of it, also beyond :max-dt (LAG-14)
    beat: int             # the part that is no gap: a period (LAG-15)

    def __add__(self, more):
        return Lapse(self.dt + more.dt, self.whole + more.whole, self.beat + more.beat)


def lapse(place, run):
    """The time that passes at a place in this tick: in the body of an every-when that runs, since its last run; elsewhere
    since the last tick of the island. What begins to compute in this tick has seen no gap."""
    around = [p for p in run.slower if lies_in(place, p) and len(place) > len(p) and place[len(p)] > 1]
    body = max(around, key=len, default=())
    time = run.slower[body] if around else run.island.lapse
    if time.whole > time.beat and any(begins(place, body, run) for begins in BEGINS):
        return Lapse(time.dt, time.beat, time.beat)
    return time


def tick_dt(place, run):
    """tick-dt at a place in this tick, in units of show time."""
    return lapse(place, run).dt


def waited(node, run, runs=None, due=None):
    """The outer tick-dt adds up at the every-when until its body runs; then it is tick-dt in the body. A run that its
    condition did not bring leaves the sum adding up (EVERY-17)."""
    before, now = run.cells.get((node.path, 'dt')), lapse(node.path, run)
    since = before + now if before else now              # 0 after a run
    if runs:
        run.slower[node.path] = since
    run.fresh[(node.path, 'dt')] = 0 if due else since
```
