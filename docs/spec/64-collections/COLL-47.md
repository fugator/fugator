---
type: rule
id: COLL-47
title: "Ein Aggregat mit Delegate ist E-SAMMLUNG-07"
status: decided
diagnostic: E-SAMMLUNG-07
decisions:
  - "[[ADR-0052]]"
  - "[[ADR-0111]]"
implementation: "`aggregate_with_delegate` in [[COLL-46]]"
---
# COLL-47 Ein Aggregat mit Delegate ist `E-SAMMLUNG-07`

> Ein Aggregat mit Delegate ist `E-SAMMLUNG-07`.

Der vierte Satz von Z13 ([[ADR-0052]]); er gibt dem Fehler aus [[COLL-46]] seinen Code. Die Probe meldet ein Aggregat mit Delegate noch als `E-SAMMLUNG-01`; das Paket trennt die beiden Fehler, und `E-SAMMLUNG-01` heißt nur noch, dass `:else` fehlt ([[COLL-49]]):

```fuga finding=E-SAMMLUNG-07@1
(sum [1 2] (fn [x] x))
```

```fuga clean value=3
(sum [1 2])
```

`26-schwarm` schreibt in Zeile 36 und 37 `(mean nb (fn [o] o.pos) :empty b.pos)`, mit Delegate und dem alten Namen `:empty`. Z13 sagt, dass die Entscheidung dort `E-SAMMLUNG-07` und `E-SAMMLUNG-01` als erwartet führt. Das Modell liest die Datei nicht bis dahin, und ein erwarteter Befund kommt nach [[ADR-0037]] erst mit dem Pull Request, nach dem das Modell ihn meldet ([[ADR-0052]], „Folgen“).
