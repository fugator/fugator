---
type: rule
id: STEREO-61
title: "Die Namen liegen in media"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# STEREO-61 Die Namen liegen in media

> `Stereo`, `stereo` und `pan` liegen in `media`.

Satz N61 zu W4 ([[ADR-0161]]), neben `audio` und `Audio` ([[FILE-93]]). Ein Name geht mit dem Vorsatz seines Moduls und ohne `use` ([[MOD-05]], [[MOD-21]]):

```fuga clean value=true
(use media :as m)
(= (m/stereo 0.5 0.25) (stereo 0.5 0.25))
```

```fuga clean value=Ton[]
(use media :as m)
(m/pan (m/silence) 0.0)
```

```fuga clean value=0.5
(use media :as m)
(defop links [(x m/Stereo)] -> Float x.left)
(links (stereo 0.5 0.25))
```

```fuga finding=E-NAME-07@2
(use audio :as a)
(a/pan (silence) 0.0)
```

Nennt ein Programm etwas Eigenes so, meint der Name das Eigene:

```fuga clean value=3.0
(defop pan [(x Float) (y Float)] -> Float (+ x y))
(pan 1.0 2.0)
```

```fuga finding=E-TYP-09@4
(defrecord Stereo (n Int))
(defop zahl [(x Stereo)] -> Int x.n)
(+ (zahl (Stereo :n 1))
   (zahl (stereo 0.5 0.25)))
```

## Modell

```python
LIBRARY_MODULES['media'].update(('Stereo', 'stereo', 'pan'))
LIBRARY_NAMES.extend(('Stereo', 'stereo', 'pan'))
```
