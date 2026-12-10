---
type: rule
id: DEFOP-18
title: "Das Bit über einen Aufruf in einem eigenen Zweig"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Das Modell leitet nicht ab, was ein Operator liest, und hält an, wo ein Startwert einen defop aufruft, der Zustand haben kann (Kasten `derived` in [[52-defop]]), und wo ein defop einen anderen aufruft ([[NR-34]])"
---
# DEFOP-18 Das Bit über einen Aufruf in einem eigenen Zweig

> Ruft ein Startwert oder ein `defop` einen solchen Operator selbst in einem eigenen Zweig oder Element-Körper auf, ohne `fn` dazwischen, wird das Bit sein Zustand: im Startwert E-REIN-05, im `defop` hat der Operator dann Zustand.

Der erste Satz von Z5 ([[ADR-0042]]). „Ein solcher Operator“ ist einer, der `(entered?)` nur liest, wie `frisch` aus [[DEFOP-17]]; er liest an seiner Aufrufstelle, und in einem eigenen Zweig ist das Bit Zustand des Zweigs (kern 4.4 Nr. 1 und Nr. 5). Für `(entered?)` direkt in einem eigenen Zweig eines Startwerts gilt dasselbe schon ([[ENTER-09]]). Steht ein `fn` dazwischen, gilt [[FN-12]].

Im Startwert verlangt der Satz E-REIN-05 am Aufruf `(frisch)` in Zeile 2. Das Modell hält an:

```fuga open=derived
(defop frisch [] -> Bool (entered?))
(let [a (prev a (if true (frisch) false))]
  a)
```

Mit `(entered?)` statt `frisch` meldet das Modell es schon:

```fuga finding=E-REIN-05@1
(let [a (prev a (if true (entered?) false))]
  a)
```

Außerhalb eines eigenen Zweigs darf ein Startwert `frisch` aufrufen; das Modell hält an, weil es nicht ableitet, dass `frisch` keinen Zustand hat:

```fuga clean open=derived
(defop frisch [] -> Bool (entered?))
(let [a (prev a (frisch))]
  a)
```

Im `defop` hat `d` dann Zustand, und ein `fn`, der `d` aufruft, ist E-REIN-01 am Aufruf `(d c)` in Zeile 3 ([[FN-13]]). Das Modell hält an, auch weil ein `defop` einen anderen aufruft ([[NR-34]]):

```fuga open=derived
(defop frisch [] -> Bool (entered?))
(defop d [(c Bool)] -> Bool (if c (frisch) false))
(let [f (fn [c] (d c))]
  (f true))
```

Darum hat ein rekursiver Operator, der `(entered?)` liest, Zustand, sobald sein rekursiver Aufruf in einem Zweig steht, wie Z5 weiter sagt: Hier verlangt [[PURE-27]] E-REKURSION-01. Das Modell hält an jeder Rekursion an:

```fuga open=recursion
(defop g [(n Int)] -> Int (+ (if (entered?) 1 0) (if (< n 1) 0 (g (- n 1)))))
(g 2)
```

Ebenso in einem Element-Körper: Ruft der Startwert `frisch` im Körper eines `for-each` auf, verlangt der Satz E-REIN-05 am Aufruf `(frisch)` in Zeile 2. Das Modell kennt `for-each` nicht (Kasten `library` in [[20-expressions]]):

```fuga open=library
(defop frisch [] -> Bool (entered?))
(let [a (prev a (for-each [x (list 1 2)] (frisch)))]
  a)
```
