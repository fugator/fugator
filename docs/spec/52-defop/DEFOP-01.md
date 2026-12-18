---
type: rule
id: DEFOP-01
title: "Schreibweise"
status: decided
decisions:
  - "[[ADR-0080]]"
---
# DEFOP-01 Schreibweise

> Ein `defop` hat die Gestalt `(defop name [(p Typ) …] -> Typ körper)`, mit einem Ergebnis ohne Namen; mehrere Ergebnisse sind ein Record.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „`(defop name [(p Typ) …] -> Typ körper)`: ein Ergebnis ohne Namen; mehrere Ergebnisse sind ein Record.“, mit der Quelle kern 2 Nr. 2 (W10). Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Ein `defop` hat einen Namen, einen Vektor von Parametern, jeden mit seinem Typ, den Pfeil, den Typ des Ergebnisses und einen Körper. Was anders geschrieben ist, ist ein Fehler ([[FORM-01]]).

```fuga clean value=1
(defop f [(x Int)] -> Int x)
(f 1)
```

Ohne Pfeil, ohne Typ des Ergebnisses und ohne Körper ist er nicht so geschrieben:

```fuga finding=E-FORM-03@1
(defop f [(x Int)] Int x)
```

```fuga finding=E-FORM-03@1
(defop f [(x Int)] -> x)
```

```fuga finding=E-FORM-03@1
(defop f [(x Int)] -> Int)
```

Ein anderes Zeichen an der Stelle des Pfeils ist keiner:

```fuga finding=E-FORM-03@1
(defop f [(x Int)] => Int x)
```

Ebenso mit einem Namen, der keiner ist, und mit Parametern außerhalb eines Vektors:

```fuga finding=E-FORM-03@1
(defop 3 [(x Int)] -> Int x)
```

```fuga finding=E-FORM-03@1
(defop f x -> Int x)
```

```fuga finding=E-FORM-03@1
(defop f ((x Int)) -> Int x)
```

Jeder Parameter steht mit seinem Typ in einer Klammer:

```fuga finding=E-FORM-03@1
(defop f [x] -> Int x)
```

```fuga finding=E-FORM-03@1
(defop f [(x)] -> Int x)
```

```fuga finding=E-FORM-03@1
(defop f [(3 Int)] -> Int 3)
```

`_` an der Stelle des Namens oder eines Parameters ist kein Fehler: Ein Parameter `_` bindet nichts ([[DEFOP-36]]), und ein `defop`, der `_` heißt, definiert keinen Namen ([[DEFOP-37]]).

Die Auslassungspunkte lassen mehrere Parameter zu und auch keinen, wie bei `malen-szene` in `korpus/07-szenen.fuga`:

```fuga clean value=1
(defop eins [] -> Int 1)
(eins)
```

```fuga clean value=2
(defop minus [(a Int) (b Int)] -> Int (- a b))
(minus 5 3)
```

Das Ergebnis hat keinen Namen: Nach dem Pfeil steht nur sein Typ, und der Wert des Körpers ist das Ergebnis. Mehrere Ergebnisse sind ein Record ([[56-records]]):

```fuga clean value=6
(defrecord Paar (a Int) (b Int))
(defop teile [(x Int)] -> Paar (Paar :a x :b (* x 2)))
(let [p (teile 3)]
  p.b)
```

Ein Ergebnis mit Namen sähe aus wie ein Typ mit Argument, und mehrere Ergebnisse in einem Vektor wie ein Typ in eckigen Klammern. Beides ist kein Typ, den der Prüfer kennt, und das ist `E-TYP-03` ([[TYPE-09]]):

```fuga finding=E-TYP-03@1
(defop f [(x Int)] -> (r Int) x)
(f 1)
```

```fuga finding=E-TYP-03@1
(defop f [(x Int)] -> [Int Int] x)
(f 1)
```

Mit dem Typ allein ist dasselbe Programm bestimmt:

```fuga clean value=1
(defop f [(x Int)] -> Int x)
(f 1)
```
 Benannte Parameter und Vorgaben liest der Prüfer noch nicht, von den Angaben nur `:pure` ([[PURE-16]]); an den anderen hält er an (Kästen `parameters` und `options` in [[52-defop]]).

## Modell

```python
def defop_parts(node):
    """Name, parameters, result type and body of a defop; None if it is not written as one. _ may stand in place of a name (DEFOP-36, DEFOP-37)."""
    items = node.items
    if len(items) < 6 or not (is_name(items[1]) or is_blank(items[1])) or not (isinstance(items[2], Seq) and items[2].open == '['):
        return None
    if text_of(items[3]) != '->':
        return None
    params = items[2].items
    if not all(is_keyword(p) or (isinstance(p, Seq) and p.open == '(' and len(p.items) > 1 and (is_name(p.items[0]) or is_blank(p.items[0])))
               for p in params):
        return None
    return items[1], params, items[4], items[5:]
```
