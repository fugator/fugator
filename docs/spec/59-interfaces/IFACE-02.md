---
type: rule
id: IFACE-02
title: "Ein Enum vergleicht Fall und Payload"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "`enum_equality` in [[56-records]]; den Befund gibt [[IFACE-01]]"
---
# IFACE-02 Ein Enum vergleicht Fall und Payload

> Ein Enum vergleicht Fall und Payload, wenn jeder Payload `=` hat.

Aus F3, Antwort A ([[ADR-0036]]). Zwei Werte eines Enums sind gleich, wenn sie derselbe Fall sind und ihre Payloads gleich sind. `(Kreis 1.0)` und `(Kreis 2.0)` sind verschieden, der Wert ist `false`:

```fuga clean value=false
(defenum Form (Kreis (r Float)) (Punkt))
(= (Kreis 1.0) (Kreis 2.0))
```

Zwei verschiedene Fälle sind verschieden, auch wenn einer keinen Payload hat; der Wert ist `false`:

```fuga clean value=false
(defenum Form (Kreis (r Float)) (Punkt))
(= (Kreis 1.0) (Punkt))
```

Hier ist der Payload der Record `Dot`. Mit `(derive Eq Dot)` hat jeder Payload `=` ([[IFACE-01]]), und der Wert ist `true`:

```fuga clean value=true
(defrecord Dot (id Int))
(derive Eq Dot)
(defenum Spur (Bei Dot) (Nirgends))
(= (Bei (Dot :id 1)) (Bei (Dot :id 1)))
```

Hat ein Payload kein `=`, wie `Dot` ohne `(derive Eq Dot)`, hat das Enum kein `=` ([[IFACE-08]]); so beantwortet [[ADR-0063]] die Frage [[NR-44]].
