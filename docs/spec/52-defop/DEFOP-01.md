---
type: rule
id: DEFOP-01
title: "Schreibweise"
status: proposed
source: "kern 2 Nr. 2 (W10)"
---
# DEFOP-01 Schreibweise

> `(defop name [(p Typ) …] -> Typ körper)`: ein Ergebnis ohne Namen; mehrere Ergebnisse sind ein Record.

Ein `defop` hat einen Namen, einen Vektor von Parametern, jeden mit seinem Typ, den Pfeil, den Typ des Ergebnisses und einen Körper. Was anders geschrieben ist, ist ein Fehler ([[FORM-01]]).

```fuga clean value=1
(defop f [(x Int)] -> Int x)
(f 1)
```

Ohne Pfeil, ohne Typ des Ergebnisses und ohne Körper ist er nicht so geschrieben. Damit `main` einen Ausdruck hat ([[NR-33]]), steht unter jedem dieser Programme eine `1`:

```fuga finding=E-FORM-03@1
(defop f [(x Int)] Int x)
1
```

```fuga finding=E-FORM-03@1
(defop f [(x Int)] -> x)
1
```

```fuga finding=E-FORM-03@1
(defop f [(x Int)] -> Int)
1
```

Ein anderes Zeichen an der Stelle des Pfeils ist keiner:

```fuga finding=E-FORM-03@1
(defop f [(x Int)] => Int x)
1
```

Ebenso mit einem Namen, der keiner ist, und mit Parametern außerhalb eines Vektors:

```fuga finding=E-FORM-03@1
(defop 3 [(x Int)] -> Int x)
1
```

```fuga finding=E-FORM-03@1
(defop f x -> Int x)
1
```

```fuga finding=E-FORM-03@1
(defop f ((x Int)) -> Int x)
1
```

Jeder Parameter steht mit seinem Typ in einer Klammer:

```fuga finding=E-FORM-03@1
(defop f [x] -> Int x)
1
```

```fuga finding=E-FORM-03@1
(defop f [(x)] -> Int x)
1
```

```fuga finding=E-FORM-03@1
(defop f [(3 Int)] -> Int 3)
1
```

Ob `_` an der Stelle des Namens oder eines Parameters ein Fehler ist, fragt [[NR-48]]; der Prüfer hält dort an.

Die Auslassungspunkte lassen mehrere Parameter zu und auch keinen, wie bei `malen-szene` in `korpus/07-szenen.fuga`:

```fuga clean value=1
(defop eins [] -> Int 1)
(eins)
```

```fuga clean value=2
(defop minus [(a Int) (b Int)] -> Int (- a b))
(minus 5 3)
```

Das Ergebnis hat keinen Namen: Nach dem Pfeil steht nur sein Typ, und der Wert des Körpers ist das Ergebnis. Mehrere Ergebnisse sind ein Record; Records kennt das Modell noch nicht (Kasten `values` in [[20-expressions]]). Typen prüft es nur, soweit es sie kennt ([[DEFOP-02]]). Ein Ergebnis mit Namen sähe aus wie ein Typ mit Argument, und mehrere Ergebnisse in einem Vektor wie ein Typ, den das Modell nicht kennt. Ob dort ein Fehler steht, hängt an den Typen; das Modell hält an (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
(defop f [(x Int)] -> (r Int) x)
(f 1)
```

```fuga clean open=signatures
(defop f [(x Int)] -> [Int Int] x)
(f 1)
```

Mit dem Typ allein ist dasselbe Programm bestimmt:

```fuga clean value=1
(defop f [(x Int)] -> Int x)
(f 1)
```
 Benannte Parameter, Vorgaben und Angaben wie `:pure` liest der Prüfer noch nicht und hält dort an (Kästen `parameters` und `options` in [[52-defop]]).

## Modell

```python
def defop_parts(node):
    """Name, parameters, result type and body of a defop; None if it is not written as one. _ in place of a name is NR-48."""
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
