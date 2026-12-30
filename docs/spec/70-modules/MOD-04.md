---
type: rule
id: MOD-04
title: "Gleichnamige Typen zweier Module sind zwei Typen"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`in_program` in [[70-modules]]: Zwei Typen oder Interfaces desselben Namens in zwei Modulen tragen verschiedene Namen"
---
# MOD-04 Gleichnamige Typen zweier Module sind zwei Typen

> Zwei Records, Enums oder Interfaces desselben Namens in zwei Modulen sind zwei verschiedene Typen oder Interfaces.

N4 zu F1, Karte 1 ([[ADR-0073]]).

`a` und `b` haben je einen Record `P`, mit verschiedenen Feldern; jedes Modul meint seinen:

```fuga clean value=1.5
(module haupt)
(use a b)
(+ (fa) (fb))
;; ---
(module a)
(defrecord P (x Float))
(defop fa [] -> Float (let [p (P :x 0.5)] p.x))
;; ---
(module b)
(defrecord P (x Float) (y Float))
(defop fb [] -> Float (let [p (P :x 0.25 :y 1.0)] p.y))
```

Das gilt auch für ihre Fälle. Einer, der gegen [[REC-13]] klein heißt, hat nur diesen Befund, an jeder der beiden Definitionen:

```fuga finding=E-NAME-04@7,E-NAME-04@10
(module haupt)
(use a :as x)
(use b :as y)
1
;; ---
(module a)
(defenum S (Intro) (ende))
;; ---
(module b)
(defenum S (Intro) (ende))
```

```fuga finding=E-NAME-04@5
(use a)
(match (ende) ((Intro) 1) ((ende) 2))
;; ---
(module a)
(defenum S (Intro) (ende))
```

Ein Wert zeigt den Namen, wie das Programm ihn schreibt ([[ADR-0063]], T2), aus welchem Modul der Typ auch kommt:

```pycon
>>> text = '(module haupt)\n(use a b)\n(fa)\n;; ---\n(module b)\n(defop fb [] -> Int 1)\n;; ---\n(module a)\n(defrecord P (x Float))\n(defop fa [] -> P (P :x 0.5))'
>>> show_value(run_program(read(Block(text)), 1)[0])
'(P :x 0.5)'
```
