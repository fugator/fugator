---
type: rule
id: PURE-16
title: "Wo :pure steht"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Das Modell hält an jedem `defop` mit einer Angabe an (Kasten `options` in [[52-defop]])"
---
# PURE-16 Wo `:pure` steht

> `:pure` steht ohne Wert zwischen Ergebnistyp und Körper, wie `:where`.

Der erste Satz von Z10 ([[ADR-0042]]), als Lesart vorgelegt und so bestätigt: `kern.md` 2 Nr. 2 schreibt die Angaben ohne Wert („Angaben: `:where [(Lerp t)]`, `:pure`, `:gpu`“), `23-auswege` dagegen an einem `defnative` `:pure true`. Was `:pure` zusagt, sagen [[PURE-17]] bis [[PURE-20]].

```fuga clean open=options
(defop f [(x Int)] -> Int :pure x)
(f 1)
```

So steht es im Korpus, in F56 der Probe:

```fuga open=options
(defop traege [(x Float)] -> Float
  :pure
  (let [y (+ (* (prev y 0.0) 0.9) (* x 0.1))]
    y))

(output main (fill (rel 1.0) (traege 1.0)))
```
