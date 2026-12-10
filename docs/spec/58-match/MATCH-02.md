---
type: rule
id: MATCH-02
title: "Ein Name bindet"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell kennt `match` nicht (Kasten `patterns` in [[58-match]])"
---
# MATCH-02 Ein Name bindet

> Ein Name bindet den Wert an seiner Stelle, auch als ganzes Muster: `(anders (zeige anders))`.

Aus F4, Antwort A ([[ADR-0036]]). Im Payload bindet `r` den Radius; der Wert ist 2.0:

```fuga clean open=library
(defenum Form (Kreis (r Float)) (Punkt))
(match (Kreis 2.0)
  ((Kreis r) r)
  ((Punkt) 0.0))
```

Als ganzes Muster bindet `anders` den ganzen Wert, und der Zweig fängt jeden Fall, den kein Zweig davor fängt; der Wert ist 1.0:

```fuga clean open=library
(defenum Form (Kreis (r Float)) (Punkt))
(match (Kreis 2.0)
  ((Punkt) 0.0)
  (anders (match anders
            ((Kreis r) (/ r 2.0))
            (_ 0.0))))
```
