---
type: rule
id: TYPE-29
title: "Ein Typ, der offen bleibt"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`left_open` in [[54-types]]"
---
# TYPE-29 Ein Typ, der offen bleibt

> Bleibt ein Typ offen, ist das ein `E-TYP-01`, bei der ersten leeren Liste oder dem ersten `(None)`, deren Typ er ist, sonst beim ersten Aufruf, sonst beim ersten Parameter; was nur auf einen anderen offenen Typ wartet, bekommt keinen eigenen.

Satz S4h aus dem Nachtrag des Pakets ([[ADR-0109]]). Die Liste in Zeile 2 ist es, die einen Typ braucht, nicht der Name und nicht das `count`:

```fuga finding=E-TYP-01@2
(let [xs
      (list)]
  (count xs))
```

```fuga finding=E-TYP-01@2
(let [c (prev c
           [])]
  (count c))
```

Kein zweiter Fehler ist es, wo zwei Typen nicht zueinander passten ([[TYPE-20]]), und an den Stellen, die [[FIND-04]], [[FIND-13]] und [[FIND-14]] nennen. Wo die Regel einer Stelle etwas anderes verlangt als einen Typ, bleibt `E-TYP-01` daneben stehen: neben `E-FUNKTION-03`, `E-FUNKTION-04`, `E-TYP-11` und `E-TYP-12`. Hier ist `t` eine Funktion, und welche, legt niemand fest; dort hat die leere Liste kein Feld, und ihr Typ ist offen:

```fuga finding=E-FUNKTION-03@2,E-TYP-01@2
(defop f [(x t)] -> Int 1)
(f (fn [y] 1))
```

```fuga finding=E-TYP-01@1,E-TYP-11@2
(let [v []]
  v.x)
```

Teilen zwei leere Listen einen Typ, ist es einer, an der ersten:

```fuga finding=E-TYP-01@2
(count
  (append (list)
    (list)))
```

Zwei Typen, die offen bleiben, sind zwei Fehler:

```fuga finding=E-TYP-01@1,E-TYP-01@2
(+ (count (list))
   (count (list)))
```

Ob jemand den `defop` aufruft, in dem ein Typ offen bleibt, ändert daran nichts:

```fuga finding=E-TYP-01@1
(defop leer [(k Int)] -> Int (count []))
(leer 1)
```

Ohne eine leere Liste ist es der Aufruf, dessen Ergebnis offen bleibt, und ohne einen solchen der Parameter:

```fuga finding=E-TYP-01@3
(defop leer [] -> (List t) (list))
(+ 1
   (count (leer)))
```

```fuga finding=E-TYP-01@3
(let [f (fn [g] 1)]
  (f
    (fn [x] 2)))
```
