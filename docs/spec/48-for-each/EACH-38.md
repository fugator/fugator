---
type: rule
id: EACH-38
title: "Ein Tick ohne Wert zählt für (entered?) nicht"
status: decided
source: "ne-abschluss.md 5.2b Regel 5"
decisions:
  - "[[ADR-0052]]"
implementation: "noch keine: Das Modell kennt keinen Ausdruck ohne Wert (Kasten `missing-value-entry` in [[46-entered]], Kasten `failure` in [[50-fn]])"
---
# EACH-38 Ein Tick ohne Wert zählt für `(entered?)` nicht

> Für `(entered?)` zählt ein Tick nicht, in dem ein Zweig oder ein Element nur deshalb nicht lief, weil ein Wert fehlte: Läuft danach dasselbe weiter, gibt es keinen Eintritt (Ergänzung zu E7).

Regel 5 in `ne-abschluss.md` 5.2b, wörtlich ([[ADR-0052]], Z14 und Z15). Für Zweige stand der Satz schon als Kasten `missing-value-entry` in [[46-entered]]; nun ist er eine Regel, für Zweige und Elemente. Z14: Fehlt die Sammlung in Tick 4 und läuft Strich 7 in Tick 5 weiter, ist `(entered?)` für ihn in Tick 5 nicht wahr. Einen Ausdruck ohne Wert kennt das Modell nicht; hier hat die Sammlung in jedem Tick einen, und nur der neue Strich tritt ein:

```fuga clean value=[true],[false|true]
(OscIn stift :port 9000 :out [(striche (List Int) :init [7])])
(let [striche (port stift striche)]
  (for-each [s striche :key s]
    (entered?)))
;; @ 1 stift striche [7 8]
```
