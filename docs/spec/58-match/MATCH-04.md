---
type: rule
id: MATCH-04
title: "Ein Fall gehört zum Typ des Werts"
status: proposed
decisions:
  - "[[ADR-0036]]"
diagnostic: E-MUSTER-02
---
# MATCH-04 Ein Fall gehört zum Typ des Werts

> Ein Fall im Muster gehört zum Typ des Werts, und sein Payload ist vollständig; sonst ist es ein Fehler.

Eine Folge von F4 A, bestätigt als Z14 ([[ADR-0036]]); K1 Regel 7 sagt vom Payload: "positionell, im Muster ebenso". `Rot` ist ein Fall von `Farbe`, der Wert ein `Modus`, und das ist ein Fehler:

```fuga finding=E-MUSTER-02@4
(defenum Modus (Ruhe) (Wild))
(defenum Farbe (Rot) (Blau))
(match (Ruhe)
  ((Rot) 0)
  (_ 1))
```

`Rechteck` hat zwei Felder, das Muster nennt eines; das ist ein Fehler:

```fuga finding=E-MUSTER-02@3
(defenum Form (Rechteck (a Float) (b Float)) (Punkt))
(match (Punkt)
  ((Rechteck a) a)
  (_ 0.0))
```

Mit einem Muster für jedes Feld ist es gültig, und der Wert ist 0.0:

```fuga clean value=0.0
(defenum Form (Rechteck (a Float) (b Float)) (Punkt))
(match (Punkt)
  ((Rechteck a _) a)
  (_ 0.0))
```

## Modell

Den Befund findet der Prüfer der Typen ([[54-types]], `pattern_type` in [[58-match]]); die Regel gibt ihn.

```python
@rule('MATCH-04')
def case_of_the_type(facts):
    return typed_findings(facts, 'E-MUSTER-02')
```
