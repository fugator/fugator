---
type: rule
id: SRC-20
title: "fired?"
status: decided
decisions:
  - "[[ADR-0090]]"
---
# SRC-20 `fired?`

> `(fired? t)` ist in einem Tick wahr, wenn ihm mindestens ein Event des Triggers `t` zugestellt ist, und sonst falsch.

Aus F6, Antwort A ([[ADR-0090]], Karte K4), als Satz N20. `fired?` liest Events; im Körper eines `every-when` ist es darum `E-TAKT-01` ([[EVERY-09]], [[EVERY-11]]; Z2).

Das Programm der Karte, gekürzt aus SZ-08 Zeile 40: Der erste Druck zeigt das Testbild, der zweite nimmt es weg. Ein Event aus Tick `k` von `show` kommt in Tick `k / 2 + 1` von `main` an, abgerundet:

```fuga clean value=false,false,true,true,false,false
(Trigger testbild)
(let [z (if (fired? testbild) (not (prev z false)) (prev z false))] z)
;; @ 3 testbild
;; @ 6 testbild
```

Zwei Drücke im selben Tick machen `fired?` einmal wahr:

```pycon
>>> island_values('''(Trigger leeren)
... (defisland w :tick 120 (if (fired? leeren) 1 0))
... ;; @ 1 leeren
... ;; @ 1 leeren''', 'w', 4)
[0, 0, 1, 0]
```

In `main` mit 60 Hz gelesen, wie im Dokument:

```fuga clean value=0,1,0
(Trigger leeren)
(if (fired? leeren) 1 0)
;; @ 1 leeren
;; @ 1 leeren
```

```fuga finding=E-TAKT-01@2
(Trigger leeren)
(every-when true (fired? leeren))
```

## Modell

```python
@form('fired?')
def eval_fired(node, env, run):
    turn = run.island
    return len(read_port(turn, 'show', node.items[1].text, events_of(Unit), offset_of(turn.head, None), None, node)) > 0
```
