---
type: rule
id: GPU-31
title: "Ein Operator mit Zustand geliftet"
status: decided
diagnostic: E-LIFT-02
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
---
# GPU-31 Ein Operator mit Zustand geliftet

> Ein Operator mit Zustand, über ein Raster geliftet, ist ein Fehler.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Operator mit Zustand geliftet“, mit der Quelle kern 9.2. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Zeile 6 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-LIFT-02`; der Ausweg ist `prev` auf dem Raster (F11). Im Dokument ist es `(hysterese (noise2 :scale 3.0) 0.4 0.6)`; hier hat `glatt` Zustand und bekommt ein Raster:

```fuga finding=E-LIFT-02@3 size=2x1
(defop glatt [(x Float)] -> Float (let [s (+ (prev s 0.0) x)] s))
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (glatt a))
```

Mit einem Wert der CPU geht es:

```fuga clean value=1.0,2.0
(defop glatt [(x Float)] -> Float (let [s (+ (prev s 0.0) x)] s))
(glatt 1.0)
```

Ein Wert auf der GPU ist ein Raster ohne Dimension ([[RASTER-03]]). Ob ein Operator mit Zustand auch über ihm ein Fehler ist oder seine Zelle auf der GPU liegt, hängt an den Typen, die der Prüfer dort nicht kennt; das Modell hält an (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures size=2x1
(defop glatt [(x Float)] -> Float (let [s (+ (prev s 0.0) x)] s))
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (glatt (mean a :else 0.0)))
```

So auch `abdunkeln` aus [[ENTER-05]], wenn es ein Raster bekommt; das zeigt die Regel dort.

## Modell

```python
@rule('GPU-31')
def lifted_state(facts):
    for call, defop in operator_calls(facts):
        given = [shown(a, facts) for a in call.items[1:]]
        if {0, 2, 3} & set(given) and in_body(defop, state_places(facts), facts):
            if {2, 3} & set(given):
                yield Finding('E-LIFT-02', call.line, 'ein Operator mit Zustand wird nicht geliftet; prev auf dem Raster')
            else:
                leave_open(facts, 'raster-signatures', f'ein Operator mit Zustand bekommt in Zeile {call.line} einen Wert auf der GPU')
```
