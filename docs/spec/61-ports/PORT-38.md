---
type: rule
id: PORT-38
title: "Die Grenzen eines Control wertet der Host aus"
status: decided
decisions:
  - "[[ADR-0099]]"
diagnostic: E-FREI-01
implementation: "`range_by_host` in [[PORT-38]] meldet nach [[PURE-58]] ein `:range`, dessen Grenzen lesen, Zustand haben oder wirken"
---
# PORT-38 Die Grenzen eines Control wertet der Host aus

> Die Grenzen von `:range` eines Control wertet der Host außerhalb eines Ticks aus.

Aus F3 ([[ADR-0099]], ohne Karte), wie [[PORT-37]] für den `:default`: Der Host stellt den Fader auf seinen Bereich, bevor ein Tick rechnet ([[SRC-10]]). Damit gilt [[PURE-58]], und was in den Grenzen liest, Zustand hat oder wirkt, ist `E-FREI-01`.

Eine Grenze liest einen Port:

```fuga finding=E-FREI-01@2
(defisland a :tick 60 :out [(n Float :init 0.0)] (send 1.0 -> n))
(Control hell :default 0.5 :range [0 (port a n)])
(control hell)
```

Eine Grenze, die nur rechnet:

```fuga clean value=0.5,0.5,0.5
(Control hell :default 0.5 :range [0 (* 2.0 0.5)])
(control hell)
```

## Modell

```python
@rule('PORT-38')
def range_by_host(facts):
    for node in facts.notes.get('controls', []):
        bounds = option(read_parts(node, 1)[1], ':range')
        if bounds is not None and host_not_free(bounds, facts):
            yield Finding('E-FREI-01', node.line, f'die Grenzen des Control in Zeile {node.line} sind nicht umgebungsfrei')
```
