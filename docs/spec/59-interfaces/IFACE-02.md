---
type: rule
id: IFACE-02
title: "Ein Enum vergleicht Fall und Payload"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell kennt weder Enums noch `derive` (Kasten `interfaces` in [[59-interfaces]])"
---
# IFACE-02 Ein Enum vergleicht Fall und Payload

> Ein Enum vergleicht Fall und Payload, wenn jeder Payload `=` hat.

Aus F3, Antwort A ([[ADR-0036]]). Zwei Werte eines Enums sind gleich, wenn sie derselbe Fall sind und ihre Payloads gleich sind. `(Kreis 1.0)` und `(Kreis 2.0)` sind verschieden, der Wert ist `false`:

```fuga clean open=library
(defenum Form (Kreis (r Float)) (Punkt))
(= (Kreis 1.0) (Kreis 2.0))
```

Zwei verschiedene Fälle sind verschieden, auch wenn einer keinen Payload hat; der Wert ist `false`:

```fuga clean open=library
(defenum Form (Kreis (r Float)) (Punkt))
(= (Kreis 1.0) (Punkt))
```

Hier ist der Payload der Record `Dot`. Mit `(derive Eq Dot)` hat jeder Payload `=` ([[IFACE-01]]), und der Wert ist `true`:

```fuga clean open=library
(defrecord Dot (id Int))
(derive Eq Dot)
(defenum Spur (Bei Dot) (Nirgends))
(= (Bei (Dot :id 1)) (Bei (Dot :id 1)))
```

Was gilt, wenn ein Payload kein `=` hat, wie `Dot` ohne `(derive Eq Dot)`, sagt der Satz nicht; das fragt [[NR-44]].
