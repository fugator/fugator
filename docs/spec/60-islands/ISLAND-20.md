---
type: rule
id: ISLAND-20
title: "Zwei Arten Takt"
status: decided
source: "korpus/befunde.md E13"
decisions:
  - "[[ADR-0056]]"
---
# ISLAND-20 Zwei Arten Takt

> Zwei Arten Takt, eine Quelle pro Island: Raster der Show-Zeit (`:tick 120`, auch Klang mit `:tick 48000 :block 256`) und Bildtakt (`:tick :display`, Standard für `main`; ohne Bildschirm fester Takt 60).

Wortgleich aus E13, wie [[ADR-0056]] unter Z1 ihn zitiert; kern 7 Nr. 2 sagt es kürzer, und bei Abweichung gilt E13 (Vorrede von kern). Eine Quelle pro Island heißt: ein `:tick` ([[ISLAND-09]]). Auf dem Raster liegen die Ticks nach [[ISLAND-01]], in einer Island im Sample-Takt ist jedes Sample ein Tick ([[ISLAND-22]]); im Bildtakt rechnet das Modell ohne Bildschirm mit festem Takt 60 ([[ISLAND-23]]). Die Island im Block-Takt bleibt als eigene Art ([[ISLAND-21]]).

```fuga finding=E-FORM-03@1
(defisland a :tick 120 :tick :display :out [(n Int :init 0)] (send 1 -> n))
```

## Modell

Der Takt einer Island ist eine Uhr ([[60-islands]]): auf dem Raster mit ihrem Takt, im Sample-Takt mit ihrem Block ([[ISLAND-22]]), im Block-Takt mit einem Block je Tick ([[ISLAND-21]]), im Bildtakt mit 60 ([[ISLAND-23]]).

```python
def clock_of(head):
    """The clock of an island, from what stands after :tick and :block."""
    written = clock_written(head.get(':tick'))
    if written[0] == 'display':
        return DISPLAY
    if written[0] == 'block':
        return block_clock(written[1], written[2])
    block = head.get(':block')
    return Clock(written[1], block=integer(block.text) if block is not None else 1)
```
