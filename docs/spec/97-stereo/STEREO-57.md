---
type: rule
id: STEREO-57
title: "Ein Stereo bauen"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# STEREO-57 Ein Stereo bauen

> `(stereo l r)` ist das `Stereo` mit `left` = `l` und `right` = `r`.

Satz N57 zu P11 ([[ADR-0161]]).

```fuga clean value=0.25
(let [x (stereo 0.5 0.25)] x.right)
```

```fuga clean value=1.0
(let [x (stereo 1 0)] x.left)
```

```fuga finding=E-TYP-09@1
(stereo 0.5 "laut")
```

```fuga finding=E-TYP-09@1
(stereo (vec2 0.5 0.25) 0.0)
```

```fuga finding=E-AUFRUF-01@1
(stereo 0.5)
```

```fuga finding=E-AUFRUF-01@1
(stereo 0.5 0.25 0.0)
```

Eine Island gibt so zwei Kanäle aus ([[DEVICE-76]]), oder sendet sie:

```fuga clean value=0.0,0.25
(defisland klang :tick 48000 :block 256 :out [(audio Stereo :init (stereo 0.0 0.0))]
  (send (stereo 0.5 0.25) -> audio))
(let [x (port klang audio)] x.right)
```

## Modell

```python
library_calls('stereo')
ALWAYS['stereo'] = SAMPLE
TYPERS['stereo'] = lambda node, t: library_placed('stereo', node, t, 2, 2, (FLOAT, FLOAT))


@form('stereo')
def eval_stereo(node, env, run):
    return Stereo(tuple(library_values(node, env, run)))
```
