---
type: rule
id: PURE-16
title: "Wo :pure steht"
status: proposed
decisions:
  - "[[ADR-0042]]"
---
# PURE-16 Wo `:pure` steht

> `:pure` steht ohne Wert zwischen Ergebnistyp und Körper, wie `:where`.

Der erste Satz von Z10 ([[ADR-0042]]), als Lesart vorgelegt und so bestätigt: `kern.md` 2 Nr. 2 schreibt die Angaben ohne Wert („Angaben: `:where [(Lerp t)]`, `:pure`, `:gpu`“), `23-auswege` dagegen an einem `defnative` `:pure true`. Was `:pure` zusagt, sagen [[PURE-17]] bis [[PURE-20]].

```fuga clean value=1
(defop f [(x Int)] -> Int :pure x)
(f 1)
```

Der Körper beginnt nach `:pure`. Hat er mehr als einen Ausdruck, steht vor dem letzten nur, was den Typ `Unit` hat ([[LET-12]]); `:pure` gehört nicht dazu:

```fuga clean value=1
(defop f [(x Int)] -> Int :pure (nothing) x)
(f 1)
```

So steht es im Korpus, in F56 der Probe: `:pure` in einer eigenen Zeile vor dem Körper. Der Prüfer liest es als Angabe und den `let` danach als Körper. Weil der Körper Zustand hat, meldet er E-REIN-06 ([[PURE-19]]), und an `fill` hält er an (Kasten `library` in [[20-expressions]]), an `output` (Kasten `outputs` in [[62-effects]]) und daran, dass er keinen Aufruf von `traege` findet, denn den in `fill` liest er nicht (Kasten `signatures`, [[DEFOP-02]]); ein Beispiel mit Befund und Halt zugleich steht als Python-Sitzung:

```pycon
>>> traege = read('''(defop traege [(x Float)] -> Float
...   :pure
...   (let [y (+ (* (prev y 0.0) 0.9) (* x 0.1))]
...     y))
...
... (output main (fill (rel 1.0) (traege 1.0)))''')[0]
>>> options_of(traege)
[':pure']
```

Anders geschrieben ist es ein Fehler ([[FORM-01]]), mit E-FORM-03 wie jede andere Schreibweise eines `defop`, die [[DEFOP-01]] nicht nennt. Steht `:pure` vor den Parametern, meldet das Modell es schon in Zeile 1:

```fuga finding=E-FORM-03@1
(defop f :pure [(x Int)] -> Int x)
1
```

Ebenso, wenn `:pure` vor dem Pfeil steht:

```fuga finding=E-FORM-03@1
(defop f [(x Int)] :pure -> Int x)
1
```

## Modell

Der Prüfer nimmt `:pure` als Angabe, wo es ohne Wert vor dem Körper steht, und liest den Körper danach ([[52-defop]]).

```python
OPTIONS.append(':pure')
```
