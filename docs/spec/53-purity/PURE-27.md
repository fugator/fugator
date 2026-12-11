---
type: rule
id: PURE-27
title: "Rekursion mit Zustand oder Wirkung"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Das Modell hält an jeder Rekursion an (Kasten `recursion` in [[52-defop]])"
---
# PURE-27 Rekursion mit Zustand oder Wirkung

> Mit Zustand oder Wirkung, auch über einen Aufruf, ist er E-REKURSION-01.

Der dritte Satz von Z12 ([[ADR-0042]]); „er“ ist ein rekursiver Operator ([[PURE-25]]). Der Code steht für Zustand in `kern.md` 9.1 (F19); F73 der Probe gibt ihn auch für eine Wirkung. Wo er steht, sagt [[PURE-24]]; über einen Aufruf steht er am Aufruf ([[PURE-10]]).

Mit Zustand verlangt der Satz E-REKURSION-01 an der Zelle in Zeile 3. Das Modell hält an jeder Rekursion an:

```fuga open=recursion
(defop zaehle [(n Int)] -> Int
  (if (= n 0)
      (prev n 0)
      (+ 1 (zaehle (- n 1)))))
(zaehle 3)
```

Ein rekursiver Operator, der `(entered?)` liest, hat Zustand, sobald sein rekursiver Aufruf in einem Zweig steht (Z5, [[DEFOP-18]]); auch hier verlangt der Satz E-REKURSION-01:

```fuga open=recursion
(defop g [(n Int)] -> Int (+ (if (entered?) 1 0) (if (< n 1) 0 (g (- n 1)))))
(g 2)
```

Über einen Aufruf von `zaehler`, der Zustand hat, am Aufruf in Zeile 2. Das Modell hält an jeder Rekursion an:

```fuga open=recursion
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(defop tiefer [(n Int)] -> Int (if (< n 1) (zaehler) (tiefer (- n 1))))
(tiefer 2)
```

Mit einer Wirkung über einen Aufruf, wie F73 mit `warne` aus [[FN-14]], am Aufruf in Zeile 3. Eine Wirkung meldet das Modell noch nicht als unrein; es hält an `Warn` an, das es nicht kennt (Kasten `library` in [[20-expressions]]), und am Ziel `system` (Kasten `builtin-targets` in [[62-effects]]):

```fuga open=library
(defop warne [(text String)] -> Unit (emit (Warn text)))
(defop zaehle [(n Int)] -> Int
  (if (= n 0) 0 (do (warne "Schritt") (+ 1 (zaehle (- n 1))))))
(zaehle 3)
```
