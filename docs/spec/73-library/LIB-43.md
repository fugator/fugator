---
type: rule
id: LIB-43
title: "Farben rechnen über alle vier Kanäle"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-43 Farben rechnen über alle vier Kanäle

> Mit `Color` rechnen die Operatoren aus N33 und `=` wie mit einem Vektor aus ihren vier Kanälen.

Satz N43, die Antwort A auf Karte 6 ([[ADR-0088]]); „N33“ ist [[LIB-33]]. Auch `a` wird mitgerechnet, also halbiert `(* 0.5 …)` auch die Deckkraft.

```fuga clean value=0.5
(let [c (* 0.5 (rgb 1.0 0.0 0.0))] c.a)
```

```fuga clean value=2.0
(let [c (+ (rgb 0.2 0.2 0.2) (rgb 0.1 0.0 0.0))] c.a)
```

```fuga clean value=0.5
(let [c (lerp (rgba 1.0 0.0 0.0 0.0) (rgb 1.0 0.0 0.0) 0.5)] c.a)
```

```fuga clean value=true
(= (rgb 1 0 0) (rgba 1.0 0.0 0.0 1.0))
```

## Modell

```python
COMPONENTWISE['Color'] = (FLOAT, None)    # four channels, which no constructor of a vector counts (LIB-31)
EQUAL.add('Color')
```
