---
type: rule
id: TIME-19
title: "cycle über einer Duration"
status: decided
decisions:
  - "[[ADR-0099]]"
implementation: "`cycle_type` in [[TIME-12]] nimmt als Zeit eine `ShowTime` oder eine `Duration`, und `eval_cycle` rechnet mit beiden gleich"
---
# TIME-19 `cycle` über einer `Duration`

> In `(cycle t d)` darf `t` auch eine `Duration` sein.

Aus F1, Teil 3, Antwort (b) ([[ADR-0099]], ohne Karte): Eine Phase über einer Spanne, etwa über der Zeit seit einem Cue, braucht die Bühne. [[TIME-12]] nennt den Typ von `t` nicht; der Anteil ist derselbe wie über einer `ShowTime`, auch bei einer negativen Spanne.

```fuga clean value=0.008333333767950535,0.008333333767950535
(cycle tick-dt (seconds 2.0))
```

```fuga clean value=0.9916666746139526,0.9916666746139526
(cycle (- tick-dt) (seconds 2.0))
```

Die Periode bleibt eine `Duration`:

```fuga finding=E-TYP-09@1
(cycle tick-dt 2.0)
```
