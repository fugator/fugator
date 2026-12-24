---
type: rule
id: STATE-16
title: "Schlüssel von `added` und `removed`"
status: decided
diagnostic: E-TYP-02
decisions:
  - "[[ADR-0113]]"
implementation: "`keyed` prüft es mit dem Typ von `added` und `removed` (`state_operator` in [[83-state-operators]])"
---
# STATE-16 Schlüssel von `added` und `removed`

> Schlüssel von `added` und `removed` sind die von `retain`; jeder andere Typ ist `E-TYP-02`.

Satz N16 zu W1 ([[ADR-0113]]); die von `retain` nennt [[FADE-48]].

```fuga finding=E-TYP-02@1
(added [0.5 1.5] :key (fn [x] x))
```

```fuga finding=E-TYP-02@1
(removed [true] :key (fn [x] x))
```

```fuga clean value=[],["Ben"]
(let [t (+ (prev t 0) 1)]
  (added (if (< t 2) ["Anna"] ["Anna" "Ben"]) :key (fn [x] x)))
```

## Modell

```python
def keyed(node, t):
    """What :key gives is a key."""
    key(t.facts.notes['instantiated'][node.path]['k'], node, t)
```
