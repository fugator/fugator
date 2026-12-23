---
type: rule
id: EACH-38
title: "Ein Tick ohne Wert zählt für (entered?) nicht"
status: decided
source: "ne-abschluss.md 5.2b Regel 5"
decisions:
  - "[[ADR-0052]]"
implementation: "`ended` in [[EACH-16]]: Nur ein Lauf des `for-each` beendet ein Element; sein Bit bleibt, bis das geschieht"
---
# EACH-38 Ein Tick ohne Wert zählt für `(entered?)` nicht

> Für `(entered?)` zählt ein Tick nicht, in dem ein Zweig oder ein Element nur deshalb nicht lief, weil ein Wert fehlte: Läuft danach dasselbe weiter, gibt es keinen Eintritt (Ergänzung zu E7).

Regel 5 in `ne-abschluss.md` 5.2b, wörtlich ([[ADR-0052]], Z14 und Z15). Für Zweige zeigt ihn [[FAIL-06]]. Z14: Fehlt die Sammlung in Tick 4 und läuft Strich 7 in Tick 5 weiter, ist `(entered?)` für ihn in Tick 5 nicht wahr. So rechnet es das Modell; der Strich 8 kommt in Tick 5 dazu und tritt ein:

```fuga clean value=[true],[false],[false],_,[false],[false|true]
(let [t (+ (prev t -1) 1)
      striche (if (= t 3) (raise "Verbindung weg") (if (< t 5) [7] [7 8]))]
  (for-each [s striche :key s]
    (entered?)))
```

Die Sammlung eines Geräts hat in jedem Tick einen Wert, und nur der neue Strich tritt ein:

```fuga clean value=[true],[false|true]
(OscIn stift :port 9000 :out [(striche (List Int) :init [7])])
(let [striche (port stift striche)]
  (for-each [s striche :key s]
    (entered?)))
;; @ 1 stift striche [7 8]
```
