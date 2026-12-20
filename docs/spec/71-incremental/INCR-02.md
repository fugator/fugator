---
type: rule
id: INCR-02
title: "Neu beim nächsten Bedarf"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "nf-abschluss.md Abschnitt 5, Punkt 6 (NF Schritt 3, erster Teil, entschieden am 03.12.2026)"
implementation: "`letter` in [[INCR-06]]: Ein Ausdruck, der zum ersten Mal gebraucht wird, läuft; danach vergleicht er seine Eingänge mit denen der Auswertung, nach der er zuletzt lief, auch über Ticks, in denen ihn niemand brauchte"
---
# INCR-02 Neu beim nächsten Bedarf

> Was länger nicht gebraucht wurde, wird beim nächsten Bedarf neu gerechnet, wenn sich inzwischen ein Eingang geändert hat.

Aus `nf-abschluss.md` Abschnitt 5, Punkt 6, wörtlich ([[ADR-0085]]); `kern.md` 7 Nr. 13 lässt den Satz weg (Z2). In Tick 2 braucht niemand `xs`; in Tick 3 hat sich `n` seit der letzten Auswertung in Tick 1 geändert, und der `for-each` läuft wieder:

```fuga clean value=6,0,18,24
(let [n  (+ (prev n 0) 1)
      xs (for-each [i [1 2 3]] (* i n))]
  (if (= n 2) 0 (fold 0 xs (fn [a x] (+ a x)))))
```

```pycon
>>> report('''(let [n  (+ (prev n 0) 1)
...       xs (for-each [i [1 2 3]] (* i n))]
...   (if (= n 2) 0 (fold 0 xs (fn [a x] (+ a x)))))''')
L - L L  (for-each [i [1 2 3]] (* i n))
L - S S  [1 2 3]
L - L L  (fold 0 xs (fn [a x] (+ a x)))
```

Ohne Änderung steht er wieder ([[INCR-22]]). Wird ein Ausdruck in einem Kontext zum ersten Mal gebraucht, läuft er, denn vor ihm gibt es nichts, das stehen könnte (P5):

```pycon
>>> report('''(let [n  (+ (prev n 0) 1)
...       xs (for-each [i [1 2 3]] (* i n))]
...   (if (< n 3) 0 (fold 0 xs (fn [a x] (+ a x)))))''')
- - L L  (for-each [i [1 2 3]] (* i n))
- - L S  [1 2 3]
- - L L  (fold 0 xs (fn [a x] (+ a x)))
```
