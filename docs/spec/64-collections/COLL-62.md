---
type: rule
id: COLL-62
title: "Von zwei gleichen Elementen kommt das frühere heraus"
status: decided
decisions:
  - "[[ADR-0071]]"
---
# COLL-62 Von zwei gleichen Elementen kommt das frühere heraus

> Treffen im Baum von `min-of` oder `max-of` zwei gleiche Elemente aufeinander, kommt das frühere heraus.

Der Satz N6 aus [[ADR-0071]]; er beantwortet [[NR-55]] ohne Karte. [[COLL-59]] sagt: „`min-of` und `max-of` vergleichen im selben Baum.“ Zur Frage sagt [[ADR-0052]]: „P7 sagt nur, dass der feste Baum es festlegt.“ Gleich sind zwei Elemente, wenn `=` sie gleich nennt; nach [[ADR-0022]] gilt das für 0.0 und -0.0. Ein NaN ist nach derselben Entscheidung keinem Element gleich, und der Satz spricht nicht von ihm; was dann gilt, sagt [[COLL-77]]. Das frühere ist das aus dem linken Ast des Baums aus [[COLL-52]]:

```fuga clean value=0.0
(min-of [0.0 -0.0] :else 1.0)
```

```fuga clean value=-0.0
(max-of [-0.0 0.0] :else 1.0)
```

Bei drei Elementen vergleicht der Baum erst die ersten beiden, dann das Ergebnis mit dem dritten:

```fuga clean value=-0.0
(min-of [-0.0 1.0 0.0] :else 1.0)
```

```fuga clean value=0.0
(min-of [0.0 1.0 -0.0] :else 1.0)
```

Ist eines kleiner, kommt es heraus, wo es auch steht:

```fuga clean value=-0.0
(min-of [1.0 -0.0] :else 1.0)
```

WGSL, auf das die GPU-Körper übersetzt werden, gibt bei zwei gleichen Werten ebenso den ersten; ob die GPU das Vorzeichen einer Null hält, sagt [[AN-03]].

## Modell

```python
def pick(a, b, better):
    """Of two neighbours in the tree, a before b: b only where it is less (min-of) or greater (max-of); of two equal ones a (COLL-62)."""
    if is_nan(a) and not is_nan(b):
        return b                                         # COLL-77
    return b if apply_operator('<', [b, a] if better == 'min' else [a, b]) else a
```
