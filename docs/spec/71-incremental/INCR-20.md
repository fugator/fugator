---
type: rule
id: INCR-20
title: "Eine Funktion rechnet am Aufruf"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 16"
implementation: "`Report.called` in [[71-incremental]]"
---
# INCR-20 Eine Funktion rechnet am Aufruf

> Eine Funktion wird dort gerechnet, wo sie aufgerufen wird.

Der zweite Satz von kern 7 Nr. 16, wörtlich ([[ADR-0085]]). Was in ihrem Körper steht, gehört zum Kontext des Aufrufs; was sie liest, liest sie dort, wo sie steht ([[FN-04]], Z4). Hier steht der `fold` je Element, in dem `f` aufgerufen wird:

```fuga clean value=[0|1],[0|1],[0|1],[0|1]
(let [f (fn [k] (fold 0 (range k) (fn [a i] (+ a i))))]
  (for-each [x [1 2]] (f x)))
```

```pycon
>>> report('''(let [f (fn [k] (fold 0 (range k) (fn [a i] (+ a i))))]
...   (for-each [x [1 2]] (f x)))''')
L S S S  (fold 0 (range k) (fn [a i] (+ a i)))  (im Element 0, im Aufruf (f x))
L S S S  (fold 0 (range k) (fn [a i] (+ a i)))  (im Element 1, im Aufruf (f x))
L S S S  (range k)  (im Element 0, im Aufruf (f x))
L S S S  (range k)  (im Element 1, im Aufruf (f x))
L S S S  (for-each [x [1 2]] (f x))
L S S S  [1 2]
```

Zwei Aufrufe derselben Funktion sind zwei Kontexte:

```pycon
>>> report('''(let [n (+ (prev n 0) 1)
...       f (fn [k] (fold 0 (range k) (fn [a i] (+ a i))))]
...   (+ (f 3) (f (if (< n 3) 1 2))))''')
L S S S  (fold 0 (range k) (fn [a i] (+ a i)))  (im Aufruf (f 3))
L S L S  (fold 0 (range k) (fn [a i] (+ a i)))  (im Aufruf (f (if (< n 3) 1 2)))
L S S S  (range k)  (im Aufruf (f 3))
L S L S  (range k)  (im Aufruf (f (if (< n 3) 1 2)))
```
