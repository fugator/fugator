---
type: rule
id: EACH-36
title: "Fehlt die Sammlung, ist das Pause"
status: decided
decisions:
  - "[[ADR-0052]]"
  - "[[ADR-0080]]"
implementation: "`eval_for_each` in [[48-for-each]] und `ended` in [[EACH-16]]: Ohne Sammlung läuft kein Element, und keine Zelle ändert sich"
---
# EACH-36 Fehlt die Sammlung, ist das Pause

> Fehlt einem `for-each` seine Sammlung, läuft kein Element, und alle Elemente bleiben bestehen: Das ist Pause, nicht das Ende der Instanz (E14 meint mit dem fehlenden Schlüssel eine vorhandene Sammlung ohne ihn).

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Fehlt sie, läuft kein Element, und alle Elemente bleiben bestehen: Das ist Pause, nicht das Ende der Instanz (E14 meint mit dem fehlenden Schlüssel eine vorhandene Sammlung ohne ihn).“, mit der Quelle ne-abschluss.md 5.2b Regel 4. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der zweite Satz von Regel 4 in `ne-abschluss.md` 5.2b, wörtlich ([[ADR-0052]], Z14 und Z15). Z14 rechnet es am Zähler aus Z1: Hat die Sammlung in Tick 4 keinen Wert, ist der Zähler von Strich 7 in Tick 3 bei 3, hat in Tick 4 keinen Wert und ist in Tick 5 bei 4; das Element lebt weiter wie in einem Zweig, der nicht läuft ([[EACH-17]]). So rechnet es das Modell; im letzten Tick kommt ein zweiter Strich dazu:

```fuga finding=W-HINWEIS-30@2 value=[1],[2],[3],_,[4],[5|1]
(let [t (+ (prev t -1) 1)
      striche (if (= t 3) (raise "Verbindung weg") (if (< t 5) [7] [7 8]))]
  (for-each [s striche :key s]
    (let [n (+ (prev n 0) 1)] n)))
```

Ebenso mit einem Gerät, dessen Sammlung in jedem Tick einen Wert hat:

```fuga clean value=[1],[2|1]
(OscIn stift :port 9000 :out [(striche (List Int) :init [7])])
(let [striche (port stift striche)]
  (for-each [s striche :key s]
    (let [n (+ (prev n 0) 1)] n)))
;; @ 1 stift striche [7 8]
```
