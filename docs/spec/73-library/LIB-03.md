---
type: rule
id: LIB-03
title: "Rechenzeichen mit zwei oder mehr Argumenten"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-03 Rechenzeichen mit zwei oder mehr Argumenten

> `+`, `*`, `/`, `and` und `or` nehmen zwei oder mehr Argumente.

Satz N3 zu W3 ([[ADR-0088]]). Eine andere Zahl von Argumenten ist `E-AUFRUF-01` ([[DEFOP-34]]). `mod`, `<`, `=`, `>`, `<=` und `>=` nehmen genau zwei, `not` genau eines (W3).

```fuga clean value=6
(+ 1 2 3)
```

```fuga clean value=3.5
(+ 1 2 0.5)
```

```fuga finding=E-AUFRUF-01@1
(+ 1)
```

```fuga finding=E-AUFRUF-01@1
(not true false)
```

```fuga finding=E-AUFRUF-01@1
(mod 7 2 1)
```

Aus diesem Fehler folgt kein zweiter: Den Typ von `x` legt nichts fest, doch das meldet der Prüfer nicht (`give_up` in [[54-types]]). Der Wert von `main` ist hier der `fn`, und das ist `E-FUNKTION-02` in Zeile 1 ([[FN-32]]); das folgt nicht aus dem Fehler.

```fuga finding=E-AUFRUF-01@2,E-FUNKTION-02@1
(fn [x]
  (not x x))
```

## Modell

```python
MANY = {'+': (2, None), '*': (2, None), '/': (2, None), 'and': (2, None), 'or': (2, None)}    # at least two, as many as it likes
```
