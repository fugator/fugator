---
type: rule
id: IFACE-15
title: "= an einer Typvariable braucht Eq"
status: decided
diagnostic: E-TYP-13
decisions:
  - "[[ADR-0100]]"
implementation: "`variable_equality` und `wants_where` in [[59-interfaces]]; den Befund gibt [[IFACE-03]]"
---
# IFACE-15 `=` an einer Typvariable braucht `Eq`

> Für [[IFACE-03]] braucht `=` an Werten einer Typvariable das Interface `Eq`.

Der Satz S6a aus [[ADR-0100]]; mit [[IFACE-16]] beantwortet er [[NR-95]] ohne Karte. [[IFACE-03]] nennt Ort und Code: `E-TYP-13` in der Zeile des `defop`, mit dem Vorschlag. Dass `=` an einem Record über `Eq` kommt, zeigt `(derive Eq …)` ([[IFACE-01]]):

```fuga finding=E-TYP-13@1
(defop gleich [(x t) (y t)] -> Bool
  (= x y))
(gleich 1 2)
```

Der Vorschlag nennt das Interface:

```pycon
>>> [f.text for f in typing(gather(read('(defop gleich [(x t) (y t)] -> Bool\n  (= x y))\n(gleich 1 2)'))).found.values()]
['gleich braucht (Eq t); schreibe :where [(Eq t)]']
```

Der Prüfer der Typen meldet je Code und Zeile einen Befund ([[54-types]]). Stehen zwei `defop` in einer Zeile, ist es der des ersten, und sein Vorschlag nennt nur, was diesem fehlt:

```pycon
>>> [f.text for f in typing(gather(read('(defop f [(x t) (y t)] -> Bool (= x y)) (defop g [(x t) (y t)] -> Bool (< x y))\n1'))).found.values()]
['f braucht (Eq t); schreibe :where [(Eq t)]']
```

So geht auch ein Record ohne `(derive Eq …)` über eine Typvariable nicht an seinem fehlenden `=` vorbei ([[IFACE-08]]); der Befund steht an `gleich`, in Zeile 2:

```fuga finding=E-TYP-13@2
(defrecord D (id Int))
(defop gleich [(x t) (y t)] -> Bool
  (= x y))
(gleich (D :id 1) (D :id 1))
```

Nennt `:where` das Interface `Eq`, sagt die Bibliothek, was `=` dort tut, und das Modell hält an `library` an:

```fuga clean open=library
(defop gleich [(x t) (y t)] -> Bool :where [(Eq t)]
  (= x y))
(gleich 1 2)
```

`Ord` bringt `Eq` nicht mit; kein Text sagt es. `<=` ist `<` oder `=` ([[LIB-12]]), und mit `(Ord t)` allein fehlt `(Eq t)`; der Vorschlag nennt nur, was fehlt. Was `<` dort tut, sagt `Ord` der Bibliothek, und daneben hält das Modell an `library` an:

```pycon
>>> facts = gather(read('(defop f [(x t) (y t)] -> Bool :where [(Ord t)]\n  (<= x y))\n(f 1 2)'))
>>> [f.text for f in typing(facts).found.values()], facts.undetermined
(['f braucht (Eq t); schreibe :where [(Eq t)]'], ['library: das Interface Ord in Zeile 1'])
```

Ohne Typvariable fragt der Satz nichts; `=` vergleicht zwei Zahlen ([[IFACE-01]]):

```fuga clean value=false
(defop gleich [(x Int) (y Int)] -> Bool
  (= x y))
(gleich 1 2)
```
