---
type: rule
id: FAIL-30
title: "`oks`"
status: decided
decisions:
  - "[[ADR-0125]]"
---
# FAIL-30 `oks`

> `(oks xs)` ist über einer Liste `xs` vom Typ `(List (Result T E))` die Liste der `v` aller `(Ok v)` in ihrer Folge, vom Typ `(List T)`.

Satz S3 zu P3 ([[ADR-0125]]). Ein Element, das scheitert, nimmt sonst die ganze Liste mit ([[EACH-37]]). Mit `catch` im Körper und `oks` darum fällt nur das eine weg:

```fuga clean value=[10|30]
(oks (for-each [x [1 2 3]] (catch (if (= x 2) (raise "x") (* x 10)))))
```

```fuga clean value=[]
(oks (list (Result Int)))
```

Eine Tafel mit Punkten, aus einer Datei gelesen; der Zeile „Ben“ fehlt die Zahl:

```fuga clean value=["Anna-12"|"Cem-31"]
(defop lies [(zeile String)] -> String
  (let [teile (split zeile ";")]
    (str (at! teile 0) "-" (at! teile 1))))
(oks (for-each [z (split "Anna;12|Ben|Cem;31" "|")]
       (catch (lies z))))
```

Wovon `oks` weglässt, ist eine Liste von `Result`; an einer Liste von Zahlen ist es ein Fehler:

```fuga finding=E-TYP-09@1
(oks [1 2])
```

Es läuft über die Liste und ist deshalb nicht klein ([[INCR-17]]):

```pycon
>>> report('(let [xs (range 3) n (+ (prev n 0) 1)] (+ n (count (oks (for-each [x xs] (catch x))))))')
L S S S  (range 3)
L S S S  (count (oks (for-each [x xs] (catch x))))
L S S S  (oks (for-each [x xs] (catch x)))
L S S S  (for-each [x xs] (catch x))
```

Wie lang das Ergebnis ist, weiß erst der Lauf; in einem GPU-Körper geht es nicht ([[GPU-29]]):

```fuga finding=E-GPU-04@3 size=2x1
(let [werte (list (Result Float))]
  (generate (rel 1.0) (fn [p]
    (mean (oks werte) :else 0.0))))
```

## Modell

```python
R_T, E_T = Con('r'), Con('e')
data_signature('oks', [list_type(result_type(R_T, E_T))], list_type(R_T))
LOOPS.append('oks')


@form('oks')
def eval_oks(node, env, run):
    (xs,) = library_values(node, env, run)
    return Items(x.payload[0] for x in xs if x.name == 'Ok')
```
