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
