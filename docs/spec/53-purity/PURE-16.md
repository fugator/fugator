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

Anders geschrieben ist es ein Fehler ([[FORM-01]]), mit E-FORM-03 wie jede andere Schreibweise eines `defop`, die [[DEFOP-01]] nicht nennt. Steht `:pure` vor den Parametern, meldet das Modell es schon in Zeile 1:

```fuga finding=E-FORM-03@1
(defop f :pure [(x Int)] -> Int x)
1
```

Mit einem Wert nach `:pure` verlangt der Satz mit [[FORM-01]] ebenso E-FORM-03 in Zeile 1. Das Modell hält an jedem `defop` mit einer Angabe an:

```fuga open=options
(defop f [(x Int)] -> Int :pure true x)
(f 1)
```
