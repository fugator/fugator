---
type: rule
id: STEREO-59
title: "Mischen zwischen zwei Stereo"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# STEREO-59 Mischen zwischen zwei Stereo

> Die Bibliothek hat eine Instanz von `Lerp` für `Stereo`, die je Seite rechnet wie die für `Float`.

Satz N59 zu P11 ([[ADR-0161]]), wie für Vektoren ([[LIB-40]]).

```fuga clean value=true
(= (mix (stereo 0.0 1.0) (stereo 1.0 0.0) 0.25) (stereo 0.25 0.75))
```

```fuga clean value=0.5
(let [x (lerp (stereo 0.0 1.0) (stereo 1.0 0.0) 0.5)] x.left)
```

## Modell

```python
LIBRARY_INSTANCES.append(('Lerp', 'Stereo'))
```
