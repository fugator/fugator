---
type: rule
id: PURE-27
title: "Rekursion mit Zustand oder Wirkung"
status: proposed
diagnostic: E-REKURSION-01
decisions:
  - "[[ADR-0042]]"
---
# PURE-27 Rekursion mit Zustand oder Wirkung

> Mit Zustand oder Wirkung, auch über einen Aufruf, ist er E-REKURSION-01.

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

Sagt ein rekursiver Operator `:pure` zu, ist sein Körper zwei Stellen zugleich: einer unter `:pure` ([[PURE-19]]) und der eines rekursiven Operators. Jede Stelle hat ihren Code ([[PURE-35]]), und jede der beiden Regeln meldet für sich, E-REIN-06 und E-REKURSION-01, beide an der Zelle in Zeile 2. Dass zwei Stellen am selben Körper beide melden, sagt kein Satz eigens; [[PURE-09]] sagt es für eine Stelle, die in einer anderen liegt:

```fuga finding=E-REIN-06@2,E-REKURSION-01@2
(defop f [(x Int)] -> Int :pure
  (+ (prev x 0) (f x)))
(f 1)
```

Über einen Aufruf von `zaehler`, der Zustand hat, am Aufruf in Zeile 2:

```pycon
>>> facts = gather(read('''(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
... (defop tiefer [(n Int)] -> Int (if (< n 1) (zaehler) (tiefer (- n 1))))
... (tiefer 2)'''))
>>> [(f.code, f.line) for f in state_in_recursion(facts)]
[('E-REKURSION-01', 2)]
```

Führt der Aufruf auf zwei Wegen zu Zustand, weil `fz` eine Zelle hat und an seinem Aufruf `(entered?)` liest und der Aufruf in einem eigenen Zweig steht, steht E-REKURSION-01 trotzdem nur einmal am Aufruf, in Zeile 2 ([[PURE-10]]):

```pycon
>>> facts = gather(read('''(defop fz [(x Int)] -> Bool (< (prev x 0) (if (entered?) 1 0)))
... (defop g [(c Bool)] -> Bool (if c (fz 1) (g c)))
... (g true)'''))
>>> [(f.code, f.line) for f in state_in_recursion(facts)]
[('E-REKURSION-01', 2)]
```

Ohne Zustand gibt es keinen Befund, auch wenn `hoch` einen Operator ohne Zustand aufruft:

```fuga clean value=8
(defop eins [] -> Int 1)
(defop hoch [(n Int)] -> Int (if (< n 1) (eins) (* 2 (hoch (- n 1)))))
(hoch 3)
```

Mit einer Wirkung über einen Aufruf, wie F73 mit `warne` aus [[FN-14]], am Aufruf in Zeile 3. Das Modell kennt `emit` noch nicht (Kasten `library` in [[20-expressions]]):

```fuga open=library
(defop warne [(text String)] -> Unit (emit (Warn text)))
(defop zaehle [(n Int)] -> Int
  (if (= n 0) 0 (do (warne "Schritt") (+ 1 (zaehle (- n 1))))))
(zaehle 3)
```

## Modell

Der Prüfer fragt jeden rekursiven `defop` ([[PURE-25]]) nach den Stellen in seinem Körper, an denen Zustand entsteht oder ein Aufruf dorthin führt ([[PURE-10]]); an jeder steht E-REKURSION-01, und der Satz der Meldung nennt den Aufruf, der zurückführt ([[PURE-24]]). Ein Weg, der über den Operator selbst zurückführt, ist keine Stelle: Den rekursiven Aufruf meldet der Prüfer nur, wo er selbst die Zelle ist, wie bei `g`. Wirkungen kennt das Modell noch nicht.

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
