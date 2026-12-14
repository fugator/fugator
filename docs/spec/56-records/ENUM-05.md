---
type: rule
id: ENUM-05
title: "Der Payload ist positionell"
status: decided
source: "kern 10.2 Nr. 7 (K1)"
diagnostic: E-AUFRUF-02
decisions:
  - "[[ADR-0063]]"
---
# ENUM-05 Der Payload ist positionell

> Der Payload eines Enum-Falls ist positionell, im Muster ebenso (W10).

Z1.24 ([[ADR-0063]]), der dritte Satz von K1 Regel 7. Ein Fall nach Namen ist `E-AUFRUF-02`, wie in der Probe (F43):

```fuga finding=E-AUFRUF-02@2
(defenum Tree (Leaf) (Branch (len Float) (turn Float)))
(let [t (Branch :len 1.0 :turn 0.2)]
  1)
```

Nach Position ist der Wert 1:

```fuga clean value=1
(defenum Tree (Leaf) (Branch (len Float) (turn Float)))
(let [t (Branch 1.0 0.2)]
  1)
```

Fehlt ein Teil, ist es ebenso `E-AUFRUF-02`, mit der Bedeutung, die der Code in der Probe hat ([[ADR-0063]]). Was der eine Teil ist, fragt der Prüfer dann nicht weiter, und `[]`, dessen Element nichts festlegt, bekommt keinen zweiten Befund:

```fuga finding=E-AUFRUF-02@2
(defenum Tree (Leaf) (Branch (len Float) (turn Float)))
(let [t (Branch [])]
  1)
```

Im Muster ebenso: `Kreis` hat einen Teil im Payload, das Muster zwei, und das ist `E-MUSTER-02` ([[MATCH-04]]):

```fuga finding=E-MUSTER-02@3
(defenum Form (Kreis (r Float)) (Punkt))
(match (Kreis 2.0)
  ((Kreis r s) r)
  (_ 0.0))
```

Denselben Code `E-AUFRUF-02` gibt ein Fall ohne Klammern, wo ein Wert steht ([[ENUM-02]]).

## Modell

```python
@rule('ENUM-05')
def payload_by_position(facts):
    """The payload of a case is positional (ENUM-05); a case without brackets is no value (ENUM-02)."""
    return typed_findings(facts, 'E-AUFRUF-02')
```
