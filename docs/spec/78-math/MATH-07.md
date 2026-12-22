---
type: rule
id: MATH-07
title: "`pi`"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-07 `pi`

> `pi` ist die `Float`, die π am nächsten liegt.

Satz N6 zu P2 ([[ADR-0107]]). `pi` hat die Bits 0x40490FDB und ist etwas größer als π. Es ist eine Konstante, keine Funktion, und hängt nicht an [[NR-77]].

```fuga clean value=3.1415927410125732
pi
```

```pycon
>>> struct.pack('>f', PI).hex(), PI > math.pi
('40490fdb', True)
```

18-klang rechnet damit `(* pi (/ fc tick-rate))`. Ein Name, den ein `let` bindet, verdeckt `pi` ([[LET-08]]):

```fuga clean value=3
(let [pi 3] pi)
```

## Modell

`math.pi` liegt weniger als 2⁻⁵¹ neben π und weit von der Mitte zwischen zwei Nachbarn in binary32; einmal gerundet gibt es die nächste `Float` zu π.

```python
PI = float_result(math.pi, 'pi')
NAMES['pi'] = lambda node, run: PI
GIVEN['pi'] = FLOAT
```
