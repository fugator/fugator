---
type: rule
id: STEP-17
title: "Werte eines Typs"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`type_sequence` in [[91-sequences]]"
---
# STEP-17 Werte eines Typs

> Alle Warteschritte eines Ablaufs geben ihm Werte eines Typs, `wait` und `wait-for` den Wert `()`; ein anderer Typ ist der Fehler zweier Zweige eines `if`.

S17 des Pakets ([[ADR-0134]], Karte 1). Während des `wait` sagt niemand, welcher Wert gilt; das ist derselbe Fehler wie `(if c 1 (nothing))`:

```fuga finding=E-TYP-09@1
(sequence (stay 1 :for 0.05) (wait 0.05) (stay 2))
```

```fuga finding=E-TYP-09@2
(sequence (stay 1 :for 0.05)
          (stay true))
```

```fuga finding=E-TYP-09@2
(let [n (+ (prev n -1) 1)]
  (sequence (stay 1 :for 0.05) (wait-for (= n 9)) (stay 2)))
```

Passen sie nicht zueinander, meldet der Prüfer nur das, wie bei zwei Zweigen ([[TYPE-25]]):

```fuga finding=E-TYP-09@3
(not (sequence
  (stay 1 :for 0.05)
  (stay true)))
```

Ein Ablauf ohne Warteschritt oder nur mit `wait` und `wait-for` ist vom Typ `Unit`:

```fuga clean value=(),(),()
(sequence (send 1 -> p))
```

```fuga finding=E-TYP-09@1
(+ 1 (sequence (wait 1.0)))
```

Ist ein Schritt falsch geschrieben oder ein Loch, kann er der sein, der den Wert gibt ([[FIND-12]]):

```fuga finding=E-FORM-03@1
(+ 1 (sequence (stay 1 :fro 0.05)))
```

```fuga clean open=holes
(+ 1 (sequence _))
```

Eine Funktion ist als Wert ausgeschlossen, wie an einem `if` ([[IF-04]]):

```fuga finding=E-FUNKTION-01@1
(let [g (sequence (stay (fn [x] (+ x 1))))] (g 1))
```

Ein Schritt, der dauert, hat keinen Wert, den er weitergäbe; solange der Ablauf in ihm steht, ist sein Wert `()` ([[STEP-28]]):

```fuga finding=E-TYP-09@1
(sequence (sequence (wait 0.05)) (stay 1))
```

Auch ein Raster kann der Wert sein. Ob zwei Raster einen gleichen Typ haben, sieht der Prüfer nur, wo der Text ihn zeigt, und sonst hält das Modell an ([[67-rasters]]). Das Bild ist hier drei Ticks lang weiß und dann schwarz; `readback` liefert jedes einen Tick später:

```fuga clean value=0.0,1.0,1.0,1.0,0.0 size=2x1
(readback
  (mean (sequence (stay (generate (rel 1.0) (fn [p] 1.0)) :for 0.05)
                  (stay (generate (rel 1.0) (fn [p] 0.0))))
    :else 0.0)
  0.0 :latest)
```

```fuga clean open=raster-signatures size=2x1
(sequence (stay (generate (rel 1.0) (fn [p] 1.0)) :for 0.05)
          (stay (generate (vox 2 1 1) (fn [p] 1.0))))
```
