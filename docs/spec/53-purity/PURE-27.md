---
type: rule
id: PURE-27
title: "Rekursion mit Zustand oder Wirkung"
status: decided
diagnostic: E-REKURSION-01
decisions:
  - "[[ADR-0042]]"
  - "[[ADR-0080]]"
---
# PURE-27 Rekursion mit Zustand oder Wirkung

> Ein rekursiver Operator mit Zustand oder Wirkung, auch über einen Aufruf, ist `E-REKURSION-01`.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Mit Zustand oder Wirkung, auch über einen Aufruf, ist er E-REKURSION-01.“, aus [[ADR-0042]]. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der dritte Satz von Z12 ([[ADR-0042]]); „er“ ist ein rekursiver Operator ([[PURE-25]]). Der Code steht für Zustand in `kern.md` 9.1 (F19); F73 der Probe gibt ihn auch für eine Wirkung. Wo er steht, sagt [[PURE-24]]; über einen Aufruf steht er am Aufruf ([[PURE-10]]).

Mit Zustand verlangt der Satz E-REKURSION-01 an der Zelle in Zeile 3. Ein rekursiver Operator mit Zustand wird immer an mehr als einer Stelle aufgerufen und eine davon steht in einem Zweig, sonst endete die Rekursion nicht; dort hält das Modell an (Kasten `instances` in [[52-defop]], [[DEFOP-04]]). Die Beispiele mit Befund und Halt zugleich stehen deshalb als Python-Sitzungen:

```pycon
>>> facts = gather(read('''(defop zaehle [(n Int)] -> Int
...   (if (= n 0)
...       (prev n 0)
...       (+ 1 (zaehle (- n 1)))))
... (zaehle 3)'''))
>>> [(f.code, f.line) for f in state_in_recursion(facts)]
[('E-REKURSION-01', 3)]
```

Ein rekursiver Operator, der `(entered?)` liest, hat Zustand, sobald sein rekursiver Aufruf in einem Zweig steht (Z5, [[DEFOP-18]]); auch hier verlangt der Satz E-REKURSION-01, in Zeile 1 an diesem Aufruf, denn das Bit seines Zweigs ist die Zelle:

```pycon
>>> facts = gather(read('''(defop g [(n Int)] -> Int (+ (if (entered?) 1 0) (if (< n 1) 0 (g (- n 1)))))
... (g 2)'''))
>>> [(f.code, f.line) for f in state_in_recursion(facts)]
[('E-REKURSION-01', 1)]
```

Endet die Rekursion nie, steht der rekursive Aufruf in keinem Zweig, und das Modell hält beim Prüfen nicht an. Auch dann verlangt der Satz E-REKURSION-01 an der Zelle, hier in Zeile 2; zur Laufzeit erreicht `f` die Grenze der Tiefe ([[PURE-29]]):

```fuga finding=E-REKURSION-01@2
(defop f [(x Int)] -> Int
  (+ (prev x 0) (f x)))
(f 1)
```

Sagt ein rekursiver Operator `:pure` zu, ist sein Körper zwei Stellen zugleich, und jede bekommt ihren Befund ([[PURE-56]]): E-REIN-06 nach [[PURE-19]] und E-REKURSION-01 nach diesem Satz.

Über einen Aufruf von `zaehler`, der Zustand hat, am Aufruf in Zeile 2:

```pycon
>>> facts = gather(read('''(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
... (defop tiefer [(n Int)] -> Int (if (< n 1) (zaehler) (tiefer (- n 1))))
... (tiefer 2)'''))
>>> [(f.code, f.line) for f in state_in_recursion(facts)]
[('E-REKURSION-01', 2)]
```

Führt ein Aufruf auf mehr als einem Weg zu Zustand, steht E-REKURSION-01 dort nur einmal ([[PURE-57]]).

Ohne Zustand gibt es keinen Befund, auch wenn `hoch` einen Operator ohne Zustand aufruft:

```fuga clean value=8
(defop eins [] -> Int 1)
(defop hoch [(n Int)] -> Int (if (< n 1) (eins) (* 2 (hoch (- n 1)))))
(hoch 3)
```

Mit einer Wirkung über einen Aufruf, wie F73 mit `warne` aus [[FN-14]], am Aufruf in Zeile 3. Eine Wirkung meldet das Modell noch nicht als unrein; es hält an `Warn` an, das es nicht kennt (Kasten `library` in [[20-expressions]]), und am `emit` ([[62-effects]]):

```fuga open=library
(defop warne [(text String)] -> Unit (emit (Warn text)))
(defop zaehle [(n Int)] -> Int
  (if (= n 0) 0 (do (warne "Schritt") (+ 1 (zaehle (- n 1))))))
(zaehle 3)
```

## Modell

Der Prüfer fragt jeden rekursiven `defop` ([[PURE-25]]) nach den Stellen in seinem Körper, an denen Zustand entsteht oder ein Aufruf dorthin führt ([[PURE-10]]); an jeder steht E-REKURSION-01, und der Satz der Meldung nennt den Aufruf, der zurückführt ([[PURE-24]]). Ein Weg, der über den Operator selbst zurückführt, ist keine Stelle: Den rekursiven Aufruf meldet der Prüfer nur, wo er selbst die Zelle ist, wie bei `g`. Wirkungen meldet das Modell noch nicht als unrein; steht eine selbst im Körper eines rekursiven Operators, hält es an ihr an (Kasten `effect-purity` in [[62-effects]]).

```python
@rule('PURE-27')
def state_in_recursion(facts):
    """E-REKURSION-01 where a recursive defop has state, at the cell or at the call that leads to it."""
    for node, b in facts.notes.get('defops', []):
        back = recursive_calls(node, facts)
        if back:
            for line, what in sites_of_state(node, facts):
                yield Finding('E-REKURSION-01', line, f'{b.name} ist rekursiv über den Aufruf in Zeile {back[0].line} und hat Zustand: {what}')
```
