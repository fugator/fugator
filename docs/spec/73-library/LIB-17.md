---
type: rule
id: LIB-17
title: "Eine `Float` macht alle zur `Float`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-17 Eine `Float` macht alle zur `Float`

> Ist bei `min`, `max` oder `clamp` ein Argument ein `Float`, aber kein Zahlliteral ohne Punkt, wird für alle ein `Float` erwartet.

Satz N17 zu P4 ([[ADR-0088]]), wie [[NUM-07]] es für die Grundrechenarten sagt. Ein Wert vom Typ `Int`, der kein Literal ist, bleibt einer, und neben einer `Float` ist er `E-TYP-09` ([[NUM-05]]).

```fuga clean value=2.5
(min 4 2.5)
```

```fuga clean value=1.0
(clamp 3 0 1.0)
```

```fuga finding=E-TYP-09@1
(defop f [(i Int)] -> Float (max i 2.5))
(f 4)
```

## Modell

```python
# what LIB-17 says, the checker does where it makes the types of min, max and clamp one (smaller_or_larger, NUM-08)
```
