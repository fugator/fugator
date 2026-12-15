---
type: rule
id: PORT-32
title: "Ein Ausgang von main"
status: decided
decisions:
  - "[[ADR-0073]]"
---
# PORT-32 Ein Ausgang von main

> In einem Ausdruck der Island `main`, außerhalb des Körpers eines `defop`, ist ein Ziel, das kein Modul des Programms als Island oder Deklaration trägt und das nicht `show` oder `system` ist, ein Ausgang der Island `main`.

N30 zu F9, Karte 9 ([[ADR-0073]]).

In jedem Tick geht die Nachricht 1 an den Ausgang `p` von `main`; der Wert des Programms ist `()` ([[EFFECT-19]]):

```fuga clean value=(),() effects=1->p,1->p ticks=2
(send 1 -> p)
```

Aus [[EFFECT-03]]: Im Zweig, der nicht läuft, geht keine Nachricht ab:

```fuga clean value=() effects=- ticks=1
(let [an false]
  (if an (send 1 -> p) (nothing)))
```

Eine Deklaration ist kein Ausgang von `main`; an `(OscOut qlab …)` hält das Modell an, bis es Deklarationen kennt (NK), und an einem `send` an sie (Kasten `sources`). Ist das Ziel vertippt, wird es ein Ausgang `qlb` von `main`, den niemand liest:

```fuga clean open=library
(OscOut qlab :address "10.0.0.5" :port 53000)
(send 1.0 -> qlb)
```

## Modell

```python
def main_target(node, target, facts):
    """A target in an expression of main, outside the body of a defop, that is no declaration and neither show nor
    system: an island of the program (PORT-33) or an output of main (PORT-32)."""
    facts.note('island-targets' if target in written_islands(facts.top) else 'main-targets', node)
```
