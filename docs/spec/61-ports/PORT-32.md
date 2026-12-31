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

Eine Deklaration ist kein Ausgang von `main`; an `(OscOut qlab …)` geht die Nachricht hinaus ([[DEVICE-90]]). Ist das Ziel vertippt, wird es ein Ausgang `qlb` von `main`, den niemand liest:

```fuga clean value=() effects=1.0->qlb
(OscOut qlab :address "10.0.0.5" :port 53000)
(send 1.0 -> qlb)
```

Im Körper eines `defop` ist ein solches Ziel kein Ausgang von `main`; dort ist es `E-PORT-04` ([[EFFECT-20]]):

```fuga finding=E-PORT-04@1
(defop f [] -> Unit (send 1 -> p))
(f)
```

Eine Island liest einen Ausgang von `main` wie den jeder anderen Island, mit `(port main p)` oder einem Eingang mit `:from main` (Antwort A zu F9, [[ADR-0073]]). Die Nachricht aus Tick 0 von `main` kommt in Tick 1 der Island an, und `main` liest, was die Island sendet, einen Tick später ([[ISLAND-07]]):

```fuga clean value=0,0,1,1 effects=1->p,1->p,1->p,1->p
(defisland w :tick 60 :out [(y Int :init 0)] (send (port main p :init 0) -> y))
(send 1 -> p)
(port w y)
```

```fuga clean value=0,1,2,3
(defisland w :tick 60 :in [(p Int :from main :init 0)] :out [(y Int :init 0)] (send (+ p 1) -> y))
(let [n (+ (prev n 0) 1)] (send n -> p) (port w y))
```

Ein Ausgang von `main` hat keinen Kopf und also kein `:init`; ohne `:init` am Leser ist es `E-PORT-02` ([[PORT-07]]), und einen Ausgang, an den `main` nicht sendet, gibt es nicht ([[PORT-18]], [[PORT-19]]):

```fuga finding=E-PORT-02@1
(defisland w :tick 60 :out [(y Int :init 0)] (send (port main p) -> y))
(send 1 -> p)
(port w y)
```

```fuga finding=E-PORT-03@1
(defisland w :tick 60 :out [(y Int :init 0)] (send (port main q :init 0) -> y))
(send 1 -> p)
(port w y)
```

```fuga finding=E-PORT-03@1
(defisland w :tick 60 :in [(q Int :from main :init 0)] :out [(y Int :init 0)] (send q -> y))
(send 1 -> p)
(port w y)
```

## Modell

```python
def main_target(node, target, facts):
    """A target in an expression of main, outside the body of a defop, that is no declaration and neither show nor
    system: an island of the program (PORT-33) or an output of main (PORT-32)."""
    if target in written_islands(facts.top):
        facts.note('island-targets', node)
    elif facts.top[node.path[0]] in expressions(facts.top):      # not where it is only written and computes elsewhere (LINE-41)
        facts.note('main-targets', node)
```
