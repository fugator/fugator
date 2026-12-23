---
type: rule
id: STEP-49
title: "Die Schreibweise der Schritte"
status: decided
decisions:
  - "[[ADR-0134]]"
diagnostic: E-FORM-03
implementation: "`waiting_parts`, `repeat_parts` und `KERN_FORMS` in [[91-sequences]]"
---
# STEP-49 Die Schreibweise der Schritte

> `wait`, `wait-for`, `stay`, `repeat` und `together` haben wie eine Kernform genau die Schreibweise, die ihr Kapitel nennt, und stehen in keiner Kette von `|>`; sonst ist es `E-FORM-03`.

Aus dem Bau des Pakets ([[ADR-0134]], Nachtrag 2), wie [[FORM-01]] und [[DEFOP-32]]. Die Schreibweisen stehen am Anfang von [[91-sequences]].

```fuga finding=E-FORM-03@1
(sequence (wait))
```

```fuga finding=E-FORM-03@1
(sequence (wait 1.0 2.0))
```

```fuga finding=E-FORM-03@1
(sequence (wait 1.0 :for 2.0))
```

```fuga finding=E-FORM-03@1
(sequence (wait 1.0 :step 5))
```

```fuga finding=E-FORM-03@1
(sequence (stay 1 :for 1.0 :for 2.0) (stay 2))
```

```fuga finding=E-FORM-03@1
(sequence (repeat))
```

```fuga finding=E-FORM-03@1
(sequence (repeat :times 3))
```

```fuga finding=E-FORM-03@1
(sequence (repeat :until true (wait 1.0)))
```

```fuga finding=E-FORM-03@1
(sequence (together))
```

```fuga finding=E-FORM-03@1
(sequence (|> 0.05 (wait)))
```

Die Angaben stehen in beliebiger Folge:

```fuga clean value=1,1,1,2
(let [n (+ (prev n -1) 1)]
  (sequence (stay 1 :step a :until (= n 9) :for 0.05) (stay 2)))
```

Die Ausdrücke in einem falsch geschriebenen Schritt prüft der Prüfer trotzdem, jeden für sich ([[FIND-09]]):

```fuga finding=E-FORM-03@1,E-TYP-09@1
(sequence (wait (+ 1 true) 2.0))
```

```fuga finding=E-FORM-03@1,E-TYP-09@1
(sequence (repeat :times (+ 1 true)))
```
