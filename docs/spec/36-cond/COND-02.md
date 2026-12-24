---
type: rule
id: COND-02
title: "Der letzte Fall steht immer da"
status: decided
decisions:
  - "[[ADR-0135]]"
implementation: "`scan_cond` in [[36-cond]]; den Befund gibt [[FORM-01]]"
---
# COND-02 Der letzte Fall steht immer da

> Der letzte Fall eines `cond` steht immer da.

S2 des Pakets ([[ADR-0135]], Karte 2), dieselbe Regel wie bei `if` ([[IF-01]]). Fehlt er, ist es `E-FORM-03` in der Zeile des `cond` ([[COND-05]]):

```fuga finding=E-FORM-03@2
(let [t (+ (prev t 0) 1)]
  (cond ((= t 1) 1.0)
        ((= t 2) 0.5)))
```

Auch wo eine Bedingung immer wahr ist; `(true 2)` ist ein Fall und nicht der letzte:

```fuga finding=E-FORM-03@1
(cond (false 1)
      (true  2))
```

Auch wo die Fälle nur senden. Wer dort nichts tun will, schreibt `:else (nothing)`:

```fuga finding=E-FORM-03@2
(let [t (+ (prev t 0) 1)]
  (cond ((= t 1) (send 1.0 -> a))))
```

```fuga clean value=(),() effects=1.0->a,-
(let [t (+ (prev t 0) 1)]
  (cond ((= t 1) (send 1.0 -> a)) :else (nothing)))
```

Wer den letzten Fall offen lassen will, schreibt ein Loch, wie in `(if true 1 _)`:

```fuga clean value=1 unfinished=1
(cond (true 1) :else _)
```
