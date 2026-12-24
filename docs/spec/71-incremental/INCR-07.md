---
type: rule
id: INCR-07
title: "Zugesagt für alles, was nicht klein ist"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 14"
implementation: "kein eigener Code: Der Bericht schreibt eine Zeile je Ausdruck, der nicht klein ist ([[INCR-18]]); das Hochladen kennt das Modell nicht (Kasten `uploads`)"
---
# INCR-07 Zugesagt für alles, was nicht klein ist

> Das ist zugesagt für alles, was nicht klein ist (was über eine Sammlung, einen Block oder ein Raster rechnet, was rekursiv ist, was einen String baut, was nativer Code liefert), und für das Hochladen einer Sammlung oder eines Bildes auf die GPU.

Der zweite Satz von kern 7 Nr. 14, wörtlich ([[ADR-0085]]). Was über eine Sammlung rechnet, zeigen die Beispiele unter [[INCR-06]]. Auf der GPU meint „was über ein Raster rechnet“, was nicht feste Arbeit je Texel ist (F2; [[INCR-15]], [[INCR-33]]). Einen String bauen die Operatoren aus [[82-text]]. Blöcke kennt das Modell nicht (Takt der Blöcke, Kasten `library`), den Code hinter einem `defnative` ebenso wenig (Kasten `native-code` in [[89-native]]) und auch nicht das Hochladen (Kasten `uploads` in [[71-incremental]]).

Ein Aufruf eines rekursiven Operators steht, solange seine Argumente gleich bleiben; in seinen rekursiven Aufrufen steht nichts ([[INCR-21]]):

```fuga clean value=3,3,3,3
(defop tiefe [(n Int)] -> Int
  (if (< n 1) 0 (+ 1 (tiefe (- n 1)))))
(tiefe 3)
```

```pycon
>>> report('''(defop tiefe [(n Int)] -> Int
...   (if (< n 1) 0 (+ 1 (tiefe (- n 1)))))
... (tiefe 3)''')
L S S S  (tiefe 3)
```

```pycon
>>> report('(let [n 3 s (format "{} Gäste" n)] s)')
L S S S  (format "{} Gäste" n)
```
