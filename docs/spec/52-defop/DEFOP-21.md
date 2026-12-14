---
type: rule
id: DEFOP-21
title: "Jedes Keyword vor dem Körper ist eine Angabe"
status: proposed
decisions:
  - "[[ADR-0068]]"
diagnostic: E-FORM-03
implementation: "in `scan_defop` ([[52-defop]]) mit `options_fault`; den Befund meldet [[FORM-01]] (`malformed_form`), und den Körper liest der Prüfer dann nicht"
---
# DEFOP-21 Jedes Keyword vor dem Körper ist eine Angabe

> Unbekannte, doppelte Angaben und Angaben ohne Körper sind E-FORM-03; ein Körper beginnt nie mit einem Keyword.

Die Antwort auf [[NR-70]] ([[ADR-0068]]). Angaben stehen zwischen dem Typ des Ergebnisses und dem Körper eines `defop`; kern 2 Nr. 2 nennt `:where [(Lerp t)]`, `:pure` und `:gpu` ([[DEFOP-01]]). Jedes Keyword an dieser Stelle ist eine Angabe, keines beginnt den Körper. Ist es keine dieser drei, steht eine zweimal oder folgt den Angaben kein Körper, ist der `defop` nicht so geschrieben, wie sein Kapitel es nennt ([[FORM-01]]).

Ein vertipptes `:pure`:

```fuga finding=E-FORM-03@1
(defop f [(x Int)] -> Int :pur (* x 2))
(f 3)
```

Der Befund steht dort, wo die Angabe steht:

```fuga finding=E-FORM-03@2
(defop f [(x Int)] -> Int
  :pur
  (* x 2))
(f 3)
```

Das gilt auch, wo das Modell die Parameter noch nicht liest (Kasten `parameters` in [[52-defop]]):

```fuga finding=E-FORM-03@1
(defop f [(x Int 1)] -> Int :pur x)
(f 2)
```

Eine Angabe zweimal; der Befund steht an der zweiten:

```fuga finding=E-FORM-03@1
(defop f [(x Int)] -> Int :pure :pure x)
(f 1)
```

```fuga finding=E-FORM-03@3
(defop f [(x Int)] -> Int
  :pure
  :pure x)
(f 1)
```

Angaben ohne Körper danach; `:pure` ist nicht der Körper:

```fuga finding=E-FORM-03@1
(defop f [(x Int)] -> Int :pure)
(f 1)
```

Ein Körper, der ein Keyword ergeben soll, beginnt nicht mit ihm. Der Prüfer liest `:aces` als Angabe ohne Körper:

```fuga finding=E-FORM-03@1
(defop modus [] -> Keyword :aces)
(modus)
```

Wer ein Keyword zurückgibt, schreibt es in einen Ausdruck, etwa in einen `let`; dann ist der `defop` so geschrieben. Keywords als Werte kennt das Modell noch nicht (Kasten `values` in [[20-expressions]]):

```fuga clean open=values
(defop modus [] -> Keyword (let [m :aces] m))
(modus)
```

Steht vor dem Körper nur `:pure`, einmal, ist der `defop` so geschrieben, und das Modell rechnet:

```fuga clean value=6
(defop f [(x Int)] -> Int :pure (* x 2))
(f 3)
```

Ein Keyword weiter hinten im Körper ist ein Wert und keine Angabe. Hier gehört `:fertig` zum Körper aus `(* x 2)`, `:fertig` und `x`; die beiden ersten stehen vor dem letzten Ausdruck und haben nicht den Typ `Unit` ([[LET-12]]):

```fuga finding=E-TYP-08@1,E-TYP-08@1
(defop f [(x Int)] -> Int :pure (* x 2) :fertig x)
(f 3)
```

An `:where` und `:gpu` hält der Prüfer an, denn diese Angaben kennt das Modell nicht (Kasten `options` in [[52-defop]]). Wo davor oder daneben eine unbekannte Angabe steht, eine Angabe zweimal steht oder kein Ausdruck folgt, ist der `defop` schon falsch geschrieben, gleich was `:where` und `:gpu` bedeuten:

```fuga finding=E-FORM-03@1
(defop f [(x Int)] -> Int :gpu :gpu x)
(f 1)
```

```fuga clean open=options
(defop f [(x Int)] -> Int :gpu x)
(f 1)
```

Nach dem Wert von `:where` liest der Prüfer nicht weiter; dort hält er am Kasten `options` an, auch wo eine unbekannte Angabe folgt. Der Satz verlangt dort E-FORM-03; das Modell gibt ihn noch nicht:

```fuga open=options
(defop f [(x Int)] -> Int :where [(Lerp t)] :pur x)
(f 1)
```

## Modell

Der Prüfer nimmt die Keywords vor dem ersten Ausdruck, der keines ist (`leading_keywords` in [[52-defop]]). Nach dem Wert von `:where` liest er nicht weiter; die Keywords dort prüft er nicht. Den Befund gibt er in der Zeile der Angabe, die die Schreibweise verletzt: einer unbekannten, der zweiten von zwei gleichen, oder der letzten, wenn kein Körper folgt. Das prüft er vor den Kästen `parameters` und `options`, denn falsch geschrieben ist der `defop` dann, gleich was dort steht.

```python
def options_fault(body):
    """Where and why the options in front of the body of a defop break its notation, as (line, text): an option kern 2 Nr. 2
    does not name, an option twice (at its second place), or no body after them (at the last option); None if nothing does."""
    options = leading_keywords(body)
    words = [o.text for o in options]
    for o in options:
        if o.text not in LISTED:
            return o.line, f'{o.text} ist keine der Angaben aus kern 2 Nr. 2'
    for k, o in enumerate(options):
        if o.text in words[:k]:
            return o.line, f'die Angabe {o.text} steht zweimal'
    if len(options) == len(body):
        return options[-1].line, 'nach den Angaben steht kein Körper'
    return None
```

```pycon
>>> [options_fault(read(t)[0].items[5:]) for t in ['(defop f [] -> Int :pur 1)', '(defop f [] -> Int\n  :pure\n  :pure 1)', '(defop f [] -> Int\n  :gpu\n  :pure)', '(defop f [] -> Int :pure 1)']]
[(1, ':pur ist keine der Angaben aus kern 2 Nr. 2'), (3, 'die Angabe :pure steht zweimal'), (3, 'nach den Angaben steht kein Körper'), None]
```
