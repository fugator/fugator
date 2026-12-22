---
type: rule
id: MATH-01
title: "Die Namen liegen in `core`"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-01 Die Namen liegen in `core`

> Die Namen, die dieser Teil der Bibliothek gibt, liegen in `core`.

Satz N1 zu P1 ([[ADR-0107]]), wie die Namen von Teil 1 außer der Zeit und `StrokeId` ([[LIB-02]]). Ohne Vorsatz sieht jedes Modul jeden Namen der Bibliothek ([[MOD-05]]); mit dem Vorsatz eines Moduls der Bibliothek meint ein Name den Namen dieses Moduls, und hält ein anderes Modul ihn, ist es `E-NAME-07` ([[MOD-23]]).

```fuga clean value=0.5
(use core)
(smoothstep 0.0 1.0 0.5)
```

```fuga clean value=0.5
(use core :as c)
(c/smoothstep 0.0 1.0 0.5)
```

```fuga finding=E-NAME-07@2
(use time :as t)
(t/smoothstep 0.0 1.0 0.5)
```

```fuga clean value=3.1415927410125732
(use core :as c)
c/pi
```

## Modell

```python
LIBRARY_MODULES['core'].update({
    'pi', 'tau', 'sin', 'cos', 'tan', 'asin', 'acos', 'atan', 'atan2', 'exp', 'log', 'pow', 'unit-circle', 'angle-of',
    'rotate', 'limit-length', 'not=', 'smoothstep', 'step', 'noise2', 'noise3', 'fbm', 'fade', 'shift-hue', 'luma',
    'gradient-map', 'paper-grain'})
```
