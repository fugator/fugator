---
type: rule
id: ISLAND-32
title: "Zustellung an eine Island im Sample-Takt"
status: decided
decisions:
  - "[[ADR-0056]]"
---
# ISLAND-32 Zustellung an eine Island im Sample-Takt

> Eine Nachricht an eine Island im Sample-Takt geht an das erste Sample nach ihrer Sendezeit, dessen Block noch nicht begonnen hat; Events dazu mit dem Offset aus F8.

Aus Z20 ([[ADR-0056]]): [[ISLAND-22]] mit [[ISLAND-03]] und [[ISLAND-05]]. Jedes Sample ist ein Tick, und die Ticks eines Blocks beginnen zusammen; ein Sample, dessen Block begonnen hat, gilt also als gerechnet. Wie Events mit `:offset` ankommen, sagt [[ISLAND-33]]. `begun_samples(f, n, t)` zählt die Samples einer Island mit `:tick f :block n`, deren Block zur Show-Zeit t begonnen hat.

Die Island `show` sendet in Tick 1 (8,333 ms, Sample 400). Block 1 (Samples 256 bis 511) hat um 5,333 ms begonnen, also liest Sample 512 (10,667 ms) die Nachricht, das erste des nächsten Blocks. Ohne Blöcke läse Sample 401:

```pycon
>>> sent = tick_time(120, 1)
>>> sent == tick_time(48000, 400), begun_samples(48000, 256, sent)
(True, 512)
>>> deliver(48000, sent, begun_samples(48000, 256, sent)), deliver(48000, sent, 401)
(512, 401)
```

`takt` sendet mit 120 Hz die Nummer ihres Ticks, `klang` sendet in jedem Sample weiter, was es von `takt` liest. Was `takt` in Tick 1 sendet, liest `klang` ab Sample 512, was es in Tick 3 sendet (Sample 1200), ab Sample 1280. `main` liest in Tick 1 von Sample 799 die 1 und in Tick 2 von Sample 1599 die 3:

```fuga clean value=-1,1,3,5
(defisland takt :tick 120 :out [(n Int :init -1)]
  (let [k (+ (prev k -1) 1)]
    (send k -> n)))
(defisland klang :tick 48000 :block 256 :in [(n Int :from takt)] :out [(m Int :init -1)]
  (send n -> m))
(port klang m)
```

## Modell

`arrival` sagt für jede Uhr, welcher Tick eine Nachricht liest. Wann ein Tick einer Island im Sample-Takt begonnen hat, sagt ihre Uhr: wenn sein Block begonnen hat ([[ISLAND-22]]). Auf dem Raster ist es [[ISLAND-03]] mit den Ticks, die nach [[ISLAND-05]] als gerechnet zählen.

```python
def begun_samples(rate, block, t):
    """How many samples of an island on the sample clock have begun at time t: those of every block that has begun."""
    return Clock(rate, block=block).begun(t)


def arrival(clock, sent, leaves, offset):
    """The tick of a receiver on this clock that reads a message sent at `sent` that leaves at the moment `leaves`: the first
    after its send time that has not begun when it leaves; events to the sample clock offset samples later (ISLAND-33)."""
    return clock.first(sent + tick_time(clock.rate, offset), clock.begun(*leaves))
```
