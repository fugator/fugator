---
type: rule
id: PORT-13
title: "Was hinter -> steht"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: E-FORM-03
implementation: "der Scanner von `send` in [[61-ports]] legt ein Ziel, das kein Name ist, zu den Formen, die [[FORM-01]] mit `E-FORM-03` meldet"
---
# PORT-13 Was hinter -> steht

> Hinter `->` steht der Name eines Ziels: im Körper einer Island ein eigener Ausgang, eine Deklaration, die Nachrichten annimmt, `show` oder `system`.

Aus F7, Antwort A ([[ADR-0056]]), als Satz N16. Ein Ziel ist ein Name, kein Ausdruck; steht dort etwas anderes, meldet der Prüfer `E-FORM-03` (F7 Folge 4, Lesart aus kern 2 Nr. 9: `(send wert -> port)`). Was ein Ziel auf oberster Ebene ist, sagt das Paket nicht: Ob `main` Ports hat, die niemand deklariert, gehörte zu NH (kern 10.3: „`main` und implizite Ports (K11, K12, P.3)“); seit [[ADR-0073]] ist dort ein Ziel, das keine Island und keine Deklaration und nicht `show` oder `system` ist, ein Ausgang von `main` ([[PORT-32]]). Welche Deklarationen Nachrichten annehmen, sagt [[86-devices]]; einen Eintrag eines Geräts nennt `g.n` ([[PORT-47]]). Was `show` oder `system` mit einer Nachricht tun, kennt das Modell nicht (Kasten `builtin-targets` in [[62-effects]]). In einem Operator gilt [[EFFECT-07]].

Ein eigener Ausgang:

```fuga clean value=-1,1,3
(defisland a :tick 120 :out [(n Int :init -1)]
  (let [k (+ (prev k -1) 1)] (send k -> n)))
(port a n)
```

Hinter `->` ein Ausdruck:

```fuga finding=E-FORM-03@2
(defisland w :tick 60 :out [(a Float :init 0.0) (b Float :init 0.0)]
  (send 1.0 -> (if true a b)))
```

`system` ist ein Ziel; was es mit der Nachricht tut, kennt das Modell nicht:

```fuga clean open=builtin-targets
(defisland w :tick 60 (send 1.0 -> system))
```

Auf oberster Ebene ist `p` ein Ausgang von `main` ([[PORT-32]]):

```fuga clean value=(),() effects=1->p,1->p
(send 1 -> p)
```
