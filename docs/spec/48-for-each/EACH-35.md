---
type: rule
id: EACH-35
title: "for-each braucht seine Sammlung"
status: decided
source: "ne-abschluss.md 5.2b Regel 4"
decisions:
  - "[[ADR-0052]]"
implementation: "noch keine: Das Modell kennt keinen Ausdruck ohne Wert (Kasten `failure` in [[50-fn]])"
---
# EACH-35 `for-each` braucht seine Sammlung

> `for-each` braucht seine Sammlung.

Der erste Satz von Regel 4 in `ne-abschluss.md` 5.2b, wörtlich ([[ADR-0052]], Z14 und Z15). Hat die Sammlung in einem Tick keinen Wert, läuft der `for-each` in diesem Tick nicht; was dann mit den Elementen ist, sagt [[EACH-36]]. Eine Sammlung, die ein Gerät liefert, hat von Anfang an einen Wert, ihren Startwert ([[PORT-50]]):

```fuga clean value=[2|4],[2|4|6]
(OscIn stift :port 9000 :out [(striche (List Int) :init [1 2])])
(let [striche (port stift striche)]
  (for-each [s striche] (* s 2)))
;; @ 1 stift striche [1 2 3]
```
