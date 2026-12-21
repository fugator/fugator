---
type: rule
id: EACH-29
title: "Der Rang zählt überall, wo ein Satz den Element-Schlüssel nennt"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "`new-id` nimmt den Schritt des Elements mit Schlüssel und Rang ([[ID-03]]); beim Swap gibt `frame` ([[69-swap]]) jedem Element die Zellen des Elements mit demselben Schlüssel und Rang"
---
# EACH-29 Der Rang zählt überall, wo ein Satz den Element-Schlüssel nennt

> Der Rang zählt überall, wo ein Satz den Element-Schlüssel nennt: `new-id` gibt zwei Gleichen verschiedene Ids, und beim Swap bekommt das zweite Element mit einem Schlüssel, was das zweite vorher hatte.

Antwort A auf die Karte zu N3 ([[ADR-0052]]): „Rang zählt überall“. E8 bildet `(new-id salz…)` „aus Session, logischer Island, Aufrufstelle samt Element-Schlüssel, Tick und Salz“; der Rang gehört nun zum Element-Schlüssel, und zwei Elemente mit demselben Schlüssel bekommen im selben Tick verschiedene Ids. Das ändert, was E8 gibt. Der Körper hat keinen Zustand, und `check` gibt den Hinweis `W-HINWEIS-01` ([[COLL-56]]); ob auch `W-KOSTEN-02`, leitet das Modell nicht ab (Kasten `rates` in [[71-incremental]]):

```fuga finding=W-HINWEIS-01@1 open=rates
(for-each [x [1 2 2] :key x]
  (new-id x))
```

Ohne den Prüfer gerechnet, bekommen die zwei Elemente mit dem Schlüssel 2 verschiedene Ids ([[ID-03]]); ein `Id` zeigt sich nicht ([[ID-01]]):

```pycon
>>> ids = run_ticks(read('(for-each [x [1 2 2] :key x]\n  (new-id x))'), 1)[0][0]
>>> show_value(ids), ids[1] == ids[2]
('[Id|Id|Id]', False)
```

Beim Swap bekommt jedes Element den Zustand, den das Element mit demselben Schlüssel und demselben Rang vorher hatte ([[SWAP-07]]). Hier haben zwei Elemente den Schlüssel 2; jedes zählt nach dem Swap mit seinem Rang weiter:

```fuga clean value=[1|2|2],[2|4|4],[4|8|8],[6|12|12]
(for-each [x [1 2 2] :key x]
  (let [c (+ (prev c 0) x)] c))
;; === swap 2
(for-each [x [1 2 2] :key x]
  (let [c (+ (prev c 0) (* 2 x))] c))
```

Der Rang zählt, nicht der Wert: 2 und 4 haben denselben Schlüssel 0. Nach dem Swap steht 4 vorn und bekommt die Zelle des ersten Elements mit diesem Schlüssel, die vorher zu 2 gehörte; 2 bekommt die Zelle von 4:

```fuga clean value=[1|2|4],[2|4|8],[3|8|10],[4|12|12]
(for-each [x [1 2 4] :key (mod x 2)]
  (let [c (+ (prev c 0) x)] c))
;; === swap 2
(for-each [x [1 4 2] :key (mod x 2)]
  (let [c (+ (prev c 0) x)] c))
```
