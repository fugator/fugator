---
type: rule
id: GPU-41
title: "Strings, Maps und Listen wechselnder Länge im GPU-Körper"
status: decided
diagnostic: E-GPU-04
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
---
# GPU-41 Strings, Maps und Listen wechselnder Länge im GPU-Körper

> Strings, Maps und Listen wechselnder Länge im GPU-Körper sind ein Fehler.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Strings, Maps, Listen wechselnder Länge im GPU-Körper“, mit der Quelle kern 9.2. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Zeile 16 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-GPU-04`; der Ausweg ist die CPU (F77, F79, F80). F79, die Liste `quellen` in `generate`; mit `(bounded quellen 8)` geht es ([[GPU-42]]):

```fuga finding=E-GPU-04@2 size=2x1
(let [quellen (filter [0.5 0.25 1.0] (fn [x] (< 0.0 x)))]
  (generate (rel 1.0) (fn [p] (fold 0.0 quellen (fn [a q] (+ a q))))))
```

```fuga clean value=2x1[1.75;1.75] size=2x1
(let [quellen (filter [0.5 0.25 1.0] (fn [x] (< 0.0 x)))]
  (generate (rel 1.0) (fn [p] (fold 0.0 (bounded quellen 8) (fn [a q] (+ a q))))))
```

Eine Liste mit fester Länge ist keine Liste wechselnder Länge und direkt lesbar, auch nach einem `for-each` ([[COLL-66]], [[COLL-67]]); nach einem `append` steht die Länge nicht fest ([[COLL-68]]):

```fuga clean value=2x1[1.75;1.75] size=2x1
(let [quellen [0.5 0.25 1.0]]
  (generate (rel 1.0) (fn [p] (fold 0.0 quellen (fn [a q] (+ a q))))))
```

```fuga clean value=2x1[3.5;3.5] size=2x1
(let [quellen (for-each [q [0.5 0.25 1.0]] (* q 2.0))]
  (generate (rel 1.0) (fn [p] (sum quellen))))
```

```fuga finding=E-GPU-04@2 size=2x1
(let [quellen (append [0.5] [0.25 1.0])]
  (generate (rel 1.0) (fn [p] (sum quellen))))
```

Ein String ist ein Wert ([[TYPE-19]]). Im GPU-Körper ist er `E-GPU-04`, ob er dort steht oder von außen kommt:

```fuga finding=E-GPU-04@1 size=2x1
(generate (rel 1.0) (fn [p] (if (= "a" "a") 1.0 2.0)))
```

```fuga finding=E-GPU-04@2 size=2x1
(let [s "a"]
  (generate (rel 1.0) (fn [p] (if (= s "a") 1.0 2.0))))
```

Außerhalb des GPU-Körpers ist er erlaubt:

```fuga clean value=2x1[1.0;1.0] size=2x1
(let [s "a"
      r (generate (rel 1.0) (fn [p] 1.0))]
  (if (= s "a") r r))
```

Maps kennt das Modell nicht (Kasten `values` in [[20-expressions]]).

Eine Liste, die der Text nicht als Liste zeigt, etwa der Payload eines Enums, den ein Muster im GPU-Körper bindet, hat keine feste Länge ([[COLL-68]]). Über `bounded` geht es ([[GPU-42]]):

```fuga finding=E-GPU-04@4 size=2x1
(defenum V (Viele (List Float)) (Keins))
(let [v (Viele [1.0 2.0])]
  (generate (rel 1.0)
            (fn [p] (match v ((Viele xs) (sum xs)) ((Keins) 0.0)))))
```

```fuga clean value=2x1[3.0;3.0] size=2x1
(defenum V (Viele (List Float)) (Keins))
(let [v (Viele [1.0 2.0])]
  (generate (rel 1.0) (fn [p] (match v ((Viele xs) (sum (bounded xs 4))) ((Keins) 0.0)))))
```

Ebenso der Parameter eines Operators, den der GPU-Körper aufruft; der Fehler steht am Aufruf. Kommt dort eine `Seq` an, ist sie begrenzt, und der Körper darf sie lesen ([[COLL-69]]):

```fuga finding=E-GPU-04@3 size=2x1
(defop summe [(xs (List Float))] -> Float (sum xs))
(let [quellen [0.5 0.25 1.0]]
  (generate (rel 1.0) (fn [p] (summe quellen))))
```

```fuga clean value=2x1[1.75;1.75] size=2x1
(defop summe [(xs (List Float))] -> Float (sum xs))
(let [quellen [0.5 0.25 1.0]]
  (generate (rel 1.0) (fn [p] (summe (bounded quellen 3)))))
```

Steht der GPU-Körper selbst in einer Funktion mit Parameter, zählt, was deren Aufrufe übergeben:

```fuga clean value=2x1[0.75;0.75] size=2x1
(let [flaeche (fn [xs] (generate (rel 1.0) (fn [p] (sum xs))))]
  (flaeche (bounded [0.5 0.25] 2)))
```

```fuga finding=E-GPU-04@1 size=2x1
(let [flaeche (fn [xs] (generate (rel 1.0) (fn [p] (sum xs))))]
  (+ (flaeche (bounded [0.5 0.25] 2)) (flaeche [0.5 0.25])))
```

## Modell

```python
def only_seqs(node, line, facts):
    """Does nothing but a Seq arrive at this expression (COLL-69): in a GPU body itself, or on each way through a call in this line?"""
    ways = following(facts).at[node.path]

    def seq(way):                                        # what the way does not tell, each longer one tells
        longer = [w for w in ways if len(w) == len(way) + 1 and w[1:] == way]
        return ways[way].kinds == {True} or longer != [] and all(seq(w) for w in longer)
    return all(seq(way) for way in ways if (way == () if line is None else any(node_at(facts, call).line == line for call in way)))


@rule('GPU-41')
def list_on_the_gpu(facts):
    """A list whose length is not fixed (COLL-66 to COLL-68), read in a GPU body through a name other than through bounded:
    one the text shows, from outside the body, or one only its type shows."""
    bodies, t = gpu_bodies(facts), typing(facts)
    bounded = {n.items[1].path for n in facts.notes.get('operations', []) if n.items[0].text == 'bounded' if len(n.items) == 3}
    lines = set()
    for use in facts.uses:
        atom = node_at(facts, use.path) if use.binding is not None and use.path not in bounded else None
        reached = [(place, line) for place, line in bodies if lies_in(use.path, place)]
        if atom is None or not reached or not is_name(atom) or fixed_length(atom, facts) is not None:
            continue
        typ, shown = seen(t.types.get(use.path, ANY), t), collection_kind(atom, facts) == 'list'
        for place, line in reached:
            if (not lies_in(use.binding.place, place) if shown
                    else isinstance(typ, Con) and typ.name == 'List' and not only_seqs(atom, line, facts)):
                lines.add(use.line if line is None else line)
    for line in sorted(lines):
        yield Finding('E-GPU-04', line, 'eine Liste wechselnder Länge im GPU-Körper; (bounded liste n)')
    strings = set()
    for path, typ in typing(facts).types.items():
        for place, line in bodies:
            if lies_in(path, place) and resolved(typ) == STRING:
                strings.add(node_at(facts, path).line if line is None else line)
    for line in sorted(strings):
        yield Finding('E-GPU-04', line, 'ein String im GPU-Körper')
```
