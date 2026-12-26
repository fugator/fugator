---
type: rule
id: LINE-13
title: "Mit einer Kurve"
status: decided
decisions:
  - "[[ADR-0145]]"
---
# LINE-13 Mit einer Kurve

> Mit `:ease :in`, `:out` oder `:in-out` an einem `Key` geht der Wert statt in einer geraden Linie mit der Kurve `ease-in`, `ease-out` oder `ease-in-out` auf ihn zu.

T8 des Pakets ([[ADR-0145]], Karte 8: „A: Für den Weg zu diesem Punkt“). Der Titel aus der Karte, von 0:10 bis 0:12 mit `:ease :out`, danach gerade zurück:

```fuga clean value=[0.4375|0.75|0.9375|1.0|0.5]
(Timeline stueck (Track titel (Key 0:10 0.0) (Key 0:12 1.0 :ease :out) (Key 0:20 0.0)))
(let [t (fn [s] (track stueck.titel (seconds s)))] [(t 10.5) (t 11.0) (t 11.5) (t 12.0) (t 16.0)])
```

```fuga clean value=[0.0625|0.125]
(Timeline stueck
  (Track a (Key 0:00 0.0) (Key 0:04 1.0 :ease :in))
  (Track b (Key 0:00 0.0) (Key 0:04 1.0 :ease :in-out)))
(let [k (seconds 1.0)] [(track stueck.a k) (track stueck.b k)])
```

Am ersten `Key` führt kein Weg zu ihm, und an einem Wert, der springt, ändert die Kurve nichts:

```fuga clean value=[0.0|1.0]
(Timeline stueck
  (Track a (Key 0:02 0.0 :ease :in) (Key 0:04 1.0))
  (Track b (Key 0:00 1) (Key 0:04 2 :ease :out)))
[(track stueck.a (seconds 1.0)) (float (track stueck.b (seconds 3.0)))]
```

## Modell

```python
def curved(key, u):
    """The share on the way to this Key, along its curve."""
    word = key.options.get(':ease')
    return u if word is None else EASED[CURVES[text_of(word)]](u)
```
