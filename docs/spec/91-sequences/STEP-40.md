---
type: rule
id: STEP-40
title: "Jeder Schritt ist Unit"
status: decided
decisions:
  - "[[ADR-0134]]"
diagnostic: E-TYP-08
implementation: "`type_step` in [[91-sequences]]"
---
# STEP-40 Jeder Schritt ist Unit

> Jeder Schritt hat als Ausdruck den Typ `Unit`, auch der letzte eines Ablaufs; sonst ist es `E-TYP-08`.

Aus dem Bau des Pakets ([[ADR-0134]], Nachtrag 2), zu S6 und S14. In einem Körper sagt [[LET-12]] das nur für die Ausdrücke vor dem letzten; der Wert eines Ablaufs kommt aber aus seinen Warteschritten und nie aus dem letzten Schritt ([[STEP-16]]), also nähme auch dessen Wert niemand.

```fuga finding=E-TYP-08@1
(sequence (wait 0.05) 5)
```

```fuga finding=E-TYP-08@1
(sequence (wait-for (Some 3)))
```

```fuga finding=E-TYP-08@1
(sequence (stay 1 :until (Some 3)) (stay 2))
```

Der Befund steht an dem Ausdruck, der den Wert gibt ([[TYPE-28]]):

```fuga finding=E-TYP-08@2
(sequence (let [a 1]
            a)
          (wait 0.05))
```

```fuga clean value=1,2,2
(sequence (let [_ (stay 1 :until (Some 3))] (stay 2)))
```

Dass der Wert eines `stay` ein anderer ist als seine Antwort, stört nicht: `(stay 2)` gibt 2 an den Ablauf und ist als Ausdruck `()`.
