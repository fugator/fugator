---
type: rule
id: PURE-19
title: "Der Code unter :pure"
status: decided
diagnostic: E-REIN-06
decisions:
  - "[[ADR-0042]]"
  - "[[ADR-0080]]"
---
# PURE-19 Der Code unter `:pure`

> Was im Körper eines `defop` mit `:pure` nicht rein ist, ist `E-REIN-06`.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Körper eines `defop` mit `:pure`: E-REIN-06 (F56, F69, F74).“, aus [[ADR-0042]]. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der zweite Punkt der Liste zu P1 ([[ADR-0042]]): ein Code für die Stelle, gleich ob dort Zustand entsteht (F56), eine Wirkung steht (F69) oder ein Operator aufgerufen wird, der eine hat (F74). F69 und F74 senden an `pult`, ohne es zu deklarieren; ihr Fall steht hier mit `warne` aus [[FN-14]].

F56 aus der Probe ohne seine Kopfzeilen: Der Satz verlangt E-REIN-06 in Zeile 3. Das Modell meldet ihn und hält an `fill` an (Kasten `library` in [[20-expressions]]) und an `output` (Kasten `outputs` in [[62-effects]]); ein Beispiel mit Befund und Halt zugleich steht als Python-Sitzung:

```pycon
>>> facts = gather(read('''(defop traege [(x Float)] -> Float
...   :pure
...   (let [y (+ (* (prev y 0.0) 0.9) (* x 0.1))]
...     y))
...
... (output main (fill (rel 1.0) (traege 1.0)))'''))
>>> [(f.code, f.line) for f in state_under_pure(facts)]
[('E-REIN-06', 3)]
```

Mit dem Aufruf auf oberster Ebene statt in `output` ist es ein Urteil:

```fuga finding=E-REIN-06@3
(defop traege [(x Float)] -> Float
  :pure
  (let [y (+ (* (prev y 0.0) 0.9) (* x 0.1))]
    y))

(traege 1.0)
```

Liest der Körper nur, hat er keinen Zustand, und es gibt keinen Befund ([[PURE-18]]):

```fuga clean value=true,false,false,false
(defop frisch [] -> Bool :pure (entered?))
(frisch)
```

Wie F74: Der Satz verlangt E-REIN-06 am Aufruf `(warne …)` in Zeile 4. Eine Wirkung meldet das Modell noch nicht als unrein; es hält an `Warn` an, das es nicht kennt (Kasten `library` in [[20-expressions]]). Steht eine Wirkung selbst im Körper unter `:pure`, hält es an ihr an (Kasten `effect-purity` in [[62-effects]]):

```fuga open=library
(defop warne [(text String)] -> Unit (emit (Warn text)))
(defop pruefe [(x Int)] -> Int
  :pure
  (do (warne "geprueft") x))
(pruefe 1)
```

## Modell

Der Prüfer fragt jeden `defop`, der `:pure` zusagt, nach den Stellen in seinem Körper, an denen Zustand entsteht oder ein Aufruf dorthin führt ([[PURE-10]]); an jeder steht E-REIN-06. Wirkungen meldet das Modell noch nicht als unrein: An einer Wirkung im Körper hält es an (Kasten `effect-purity` in [[62-effects]]), über einen Aufruf an ihrem Ziel.

```python
@rule('PURE-19')
def state_under_pure(facts):
    """E-REIN-06 where the body of a defop with :pure has state, at the cell or at the call that leads to it."""
    for node, b in facts.notes.get('defops', []):
        if ':pure' in options_of(node):
            for line, what in sites_of_state(node, facts):
                yield Finding('E-REIN-06', line, f'{b.name} sagt :pure zu und hat Zustand: {what}')
```
