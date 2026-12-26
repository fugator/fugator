---
type: rule
id: FINITE-18
title: "Andere Startwerte"
status: decided
decisions:
  - "[[ADR-0162]]"
---
# FINITE-18 Andere Startwerte

> Das `:init` eines Ports, der `:default` eines Controls und das `:else` eines `Stored` gelten wie der Startwert einer Zelle mit Schutz.

Satz N40 zu P6 ([[ADR-0162]]). Sind sie nicht endlich, gilt also der neutrale Wert ([[FINITE-15]]):

```fuga clean value=0.0,0.0,0.0
(Control c :default (/ 0.0 0.0))
(control c)
```

```fuga clean value=0.0,1.0,1.0
(defisland a :tick 60 :out [(n Float :init (/ 1.0 0.0))] (send 1.0 -> n))
(port a n)
```

Auch am Leser und in einer Island mit `:nan-guard false`:

```fuga clean value=0.0,0.0,1.0
(defisland a :tick 60 :out [(n Float :init 5.0)] (send 1.0 -> n))
(defisland b :tick 60 :nan-guard false :out [(m Float :init 0.0)] (send (port a n :init (/ 1.0 0.0)) -> m))
(port b m)
```

```fuga clean value=0.0
(Stored hoch :type Float :else (/ 0.0 0.0))
(stored hoch)
```

```fuga clean value=[1.0|0.0]
(Stored paar :type (List Float) :else [1.0 (/ 1.0 0.0)])
(stored paar)
```

## Modell

```python
GUARD['start'] = lambda value: neutral_rest(cell_takes(value, None))
```
