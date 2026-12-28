---
type: rule
id: MOD-02
title: "Im ganzen Programm heißt in diesen Modulen"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`in_program` in [[70-modules]]: Jede Definition trägt die Nummer ihres Moduls, also sehen [[DEFOP-07]], [[DEFOP-08]] und [[REC-14]] in einem Modul nur die Namen, die es sieht"
---
# MOD-02 Im ganzen Programm heißt in diesen Modulen

> „Im ganzen Programm“ heißt in [[DEFOP-07]], [[DEFOP-08]] und [[REC-14]] für einen solchen Namen: in diesen Modulen.

N2 zu F1, Karte 1 ([[ADR-0073]]).

`stat` hat einen eigenen `sum`, der immer 0 gibt; nach [[DEFOP-08]] meint `sum` in `stat` und in `mitte`, das `stat` benutzt, diesen `defop`. Das Wurzelmodul benutzt nur `mitte` und sieht das eingebaute `sum`: 6 und 0 ergeben 6.

```fuga clean value=6
(module haupt)
(use mitte)
(+ (sum [1 2 3]) (drei))
;; ---
(module stat)
(defop sum [(xs (List Int))] -> Int 0)
;; ---
(module mitte)
(use stat)
(defop drei [] -> Int (sum [1 1 1]))
```
