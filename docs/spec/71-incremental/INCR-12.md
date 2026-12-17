---
type: rule
id: INCR-12
title: "Wann sich eine Funktion geändert hat"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "nf-abschluss.md Abschnitt 5, Punkt 2 (NF Schritt 3, erster Teil, entschieden am 03.12.2026)"
implementation: "`value_of` in [[INCR-10]], `inputs` in [[INCR-09]]; Deklarationen kennt das Modell nicht ([[TICK-05]])"
---
# INCR-12 Wann sich eine Funktion geändert hat

> Eine Funktion hat sich geändert, wenn sich etwas geändert hat, das sie einfängt oder liest; ebenso eine Deklaration, die ein Aufruf nennt, mit ihren Daten und Delegates.

Aus `nf-abschluss.md` Abschnitt 5, Punkt 2, wörtlich; `kern.md` 7 Nr. 14 lässt „mit ihren Daten und Delegates“ weg (Z2, [[ADR-0085]]). Was ein `fn` einfängt, ist ein Eingang dessen, der ihn bekommt. `f` fängt `g` ein, und `g` ändert sich in Tick 3:

```fuga clean value=6,6,12,12
(let [n (+ (prev n 0) 1)
      g (if (< n 3) 1 2)
      f (fn [a x] (+ a (* x g)))]
  (fold 0 [1 2 3] f))
```

```pycon
>>> report('''(let [n (+ (prev n 0) 1)
...       g (if (< n 3) 1 2)
...       f (fn [a x] (+ a (* x g)))]
...   (fold 0 [1 2 3] f))''')
L S L S  (fold 0 [1 2 3] f)
L S S S  [1 2 3]
```

Ohne den Satz stünde der `fold` in Tick 3, und ein Lauf, der stehen lässt, gäbe 6, 6, 6, 6 ([[ZS-30]]). Der bloße Name eines Operators ist eine Funktion, die nichts einfängt ([[FN-16]]); sie ändert sich, wenn ein Swap den Operator ändert:

```fuga clean value=3,3,6,6
(defop plus [(a Int) (x Int)] -> Int (+ a x))
(fold 0 [1 2] plus)
;; === swap 2
(defop plus [(a Int) (x Int)] -> Int (+ a (* x 2)))
(fold 0 [1 2] plus)
```

```pycon
>>> report('''(defop plus [(a Int) (x Int)] -> Int (+ a x))
... (fold 0 [1 2] plus)
... ;; === swap 2
... (defop plus [(a Int) (x Int)] -> Int (+ a (* x 2)))
... (fold 0 [1 2] plus)''')
L S L S  (fold 0 [1 2] plus)
L S S S  [1 2]
```
