---
type: rule
id: IFACE-21
title: "Was `Ord` von selbst hat"
status: decided
decisions:
  - "[[ADR-0112]]"
  - "[[ADR-0133]]"
---
# IFACE-21 Was `Ord` von selbst hat

> `Int`, `Float`, `String`, `ShowTime`, `Duration`, `WallTime`, `Date` und `TimeOfDay` haben `Ord` von selbst.

Satz N51 zu P11 ([[ADR-0112]]), um die drei Typen von [[TIME-35]] länger ([[ADR-0133]]). `min`, `max` und `clamp` nehmen, was `<` nimmt ([[LIB-14]]).

```fuga clean value=true
(< 1 2)
```

```fuga clean value=true
(< 0.5 1.0)
```

```fuga clean value=true
(< "bar" "foyer")
```

```fuga clean value=true
(< (seconds 1) (seconds 2))
```

```fuga clean value="bar"
(min "foyer" "bar")
```

Ein Typparameter mit `(Ord t)` nimmt jeden davon:

```fuga clean value="b"
(defop groesste [(x t) (y t)] -> t :where [(Ord t)] (if (< x y) y x))
(groesste "a" "b")
```

```fuga clean value=true
(defop frueher [(x t) (y t)] -> t :where [(Ord t)] (if (< x y) x y))
(= (seconds 1) (frueher (seconds 2) (seconds 1)))
```

```fuga finding=E-TYP-12@2
(defop groesste [(x t) (y t)] -> t :where [(Ord t)] (if (< x y) y x))
(groesste true false)
```

```fuga clean value=18:30:00
(max 08:00 18:30)
```

## Modell

```python
HAS['Ord'].append(lambda whole, node, t: True if whole in (INT, FLOAT, STRING) else None)    # the times: LIB-35, TIME-35
```
