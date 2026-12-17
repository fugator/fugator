---
type: rule
id: EFFECT-04
title: "Unit in anderen Typen"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "folgt aus dem Gerüst: `type_from` in [[54-types]] liest `Unit` wie jeden Typ, auch in einem anderen; eine Island im Programmtext kennt das Modell nicht (Kasten `library` in [[20-expressions]], `island-syntax` in [[60-islands]])"
---
# EFFECT-04 `Unit` in anderen Typen

> `Unit` darf wie jeder Typ in einem anderen stehen, etwa `(Events Unit)` in 35-speichern.

Bestätigt als Z9 ([[ADR-0041]]). K4 nennt `Unit` einen Typ ([[ADR-0003]]), und 35-speichern bekam nach [[ADR-0010]] Satz 3 keinen Fehler; seit [[ADR-0088]] meldet der Prüfer dort die Ziele `files` und `pult`, nicht `Unit`. Dort liest die Island `archiv` die Auslösungen des `Trigger` `sichern` als `(Events Unit)`: "Ausloeser ist kein Control mit Wert, sondern ein Ereignis" (Befund N35.2 in der Datei).

Aus 35-speichern, gekürzt. Dort sendet die Island an `files`, das `(use core show files)` holen sollte; doch ein `use` eines Moduls der Bibliothek ([[LIB-01]]) bringt ohne `:as` keinen Namen ([[MOD-06]]), und dieses Ziel meldet der Prüfer seit [[ADR-0088]] ([[PORT-15]], wie in [[61-ports]]). Hier ohne das `send`; an `(Events Unit)` meldet er nichts, und das Modell hält an `Trigger` an (Kasten `library` in [[20-expressions]]) und an `sichern`, das keine Island des Programms ist (Kasten `sources` in [[61-ports]]):

```fuga clean open=library
(use core show files)
(Trigger sichern)
(defisland archiv :tick 10
  :in [(jetzt (Events Unit) :from sichern)]
  (for-each [_ jetzt] (nothing)))
```

Im Modell steht `Unit` in einer Liste, einem Parameter und einem Feld:

```fuga clean value=2
(defop zaehle [(xs (List Unit))] -> Int (count xs))
(zaehle [(nothing) (nothing)])
```

```fuga clean value=()
(defrecord Leer (x Unit))
(let [l (Leer :x (nothing))]
  l.x)
```
