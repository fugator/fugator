---
type: rule
id: IFACE-16
title: "< an einer Typvariable braucht Ord"
status: decided
diagnostic: E-TYP-13
decisions:
  - "[[ADR-0100]]"
implementation: "`variable_order` und `wants_where` in [[59-interfaces]]; den Befund gibt [[IFACE-03]]"
---
# IFACE-16 `<` an einer Typvariable braucht `Ord`

> Für [[IFACE-03]] braucht `<` an Werten einer Typvariable das Interface `Ord`.

Der Satz S6b aus [[ADR-0100]]; mit [[IFACE-15]] beantwortet er [[NR-95]] ohne Karte. Wie dort steht der Befund `E-TYP-13` in der Zeile des `defop`, mit dem Vorschlag ([[IFACE-03]]):

```fuga finding=E-TYP-13@1
(defop kleiner [(x t) (y t)] -> Bool
  (< x y))
(kleiner 1 2)
```

`>` ist `<` ([[LIB-11]]) und braucht ebenso `Ord`. `<=` und `>=` sind `<` oder `=` ([[LIB-12]], [[LIB-13]]) und brauchen beide Interfaces; ein Befund je Zeile nennt sie zusammen:

```pycon
>>> def vorschlag(text):
...     return [f.text for f in typing(gather(read(text))).found.values()]
>>> vorschlag('(defop f [(x t) (y t)] -> Bool\n  (> x y))\n(f 1 2)')
['f braucht (Ord t); schreibe :where [(Ord t)]']
>>> vorschlag('(defop f [(x t) (y t)] -> Bool\n  (<= x y))\n(f 1 2)')
['f braucht (Ord t) (Eq t); schreibe :where [(Ord t) (Eq t)]']
>>> vorschlag('(defop f [(x t) (y t)] -> Bool\n  (>= x y))\n(f 1 2)')
['f braucht (Ord t) (Eq t); schreibe :where [(Ord t) (Eq t)]']
```

Nennt `:where` das Interface `Ord`, sagt die Bibliothek, was `<` dort tut, und das Modell hält an `library` an:

```fuga clean open=library
(defop kleiner [(x t) (y t)] -> Bool :where [(Ord t)]
  (< x y))
(kleiner 1 2)
```

Ohne Typvariable vergleicht `<` zwei Zahlen ([[NUM-07]]):

```fuga clean value=true
(defop kleiner [(x Int) (y Int)] -> Bool
  (< x y))
(kleiner 1 2)
```
