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

Ob eine Liste, deren Länge der Text zeigt, lesbar ist, fragt [[NR-54]]; dort hält das Modell an:

```fuga clean open=NR-54 size=2x1
(let [quellen [0.5 0.25 1.0]]
  (generate (rel 1.0) (fn [p] (fold 0.0 quellen (fn [a q] (+ a q))))))
```

Ein String ist ein Wert ([[TYPE-19]]). Im GPU-Körper ist er `E-GPU-04`, ob er dort steht oder von außen kommt:

```fuga finding=E-GPU-04@1 size=2x1
(generate (rel 1.0) (fn [p] (if (= "a" "a") 1.0 2.0)))
```

```fuga finding=E-GPU-04@2 size=2x1
(let [s "a"]
  (generate (rel 1.0) (fn [p] (if (= s "a") 1.0 2.0))))
```

Ebenso das Feld eines Records:

```fuga finding=E-GPU-04@3 size=2x1
(defrecord Marke (name String) (hoehe Float))
(let [m (Marke :name "a" :hoehe 0.5)]
  (generate (rel 1.0) (fn [p] (let [n m.name] m.hoehe))))
```

```fuga clean value=2x1[0.5;0.5] size=2x1
(defrecord Marke (name String) (hoehe Float))
(let [m (Marke :name "a" :hoehe 0.5)]
  (generate (rel 1.0) (fn [p] m.hoehe)))
```

Außerhalb des GPU-Körpers ist er erlaubt:

```fuga clean value=2x1[1.0;1.0] size=2x1
(let [s "a"
      r (generate (rel 1.0) (fn [p] 1.0))]
  (if (= s "a") r r))
```

Ebenso eine Map ([[DATA-08]]); was aus ihr gerechnet wird, bevor der GPU-Körper beginnt, ist dort erlaubt:

```fuga finding=E-GPU-04@2 size=2x1
(let [m {1 0.5}]
  (generate (rel 1.0) (fn [p] (or-else (get m 1) 0.0))))
```

```fuga clean value=2x1[0.5;0.5] size=2x1
(let [m {1 0.5}
      x (or-else (get m 1) 0.0)]
  (generate (rel 1.0) (fn [p] x)))
```

Eine Liste, die der Text nicht als Liste zeigt, etwa der Payload eines Enums, den ein Muster im GPU-Körper bindet, hat dort eine Länge, die der Text nicht zeigt; ob ihre Länge beim Übersetzen feststeht, fragt [[NR-54]], und dort hält das Modell an. Über `bounded` geht es ([[GPU-42]]):

```fuga clean open=NR-54 size=2x1
(defenum V (Viele (List Float)) (Keins))
(let [v (Viele [1.0 2.0])]
  (generate (rel 1.0) (fn [p] (match v ((Viele xs) (sum xs)) ((Keins) 0.0)))))
```

```fuga clean value=2x1[3.0;3.0] size=2x1
(defenum V (Viele (List Float)) (Keins))
(let [v (Viele [1.0 2.0])]
  (generate (rel 1.0) (fn [p] (match v ((Viele xs) (sum (bounded xs 4))) ((Keins) 0.0)))))
```

## Modell

```python
@rule('GPU-41')
def list_on_the_gpu(facts):
    """A list that a GPU body reads from outside, other than through bounded."""
    bodies = gpu_bodies(facts)
    bounded = {n.items[1].path for n in facts.notes.get('operations', []) if n.items[0].text == 'bounded' if len(n.items) == 3}
    lines = set()
    t = typing(facts)
    for use in facts.uses:
        atom = node_at(facts, use.path) if use.binding is not None and use.path not in bounded else None
        if atom is None or not is_name(atom):
            continue
        if collection_kind(atom, facts) != 'list':
            typ = seen(t.types.get(use.path, ANY), t)
            if isinstance(typ, Con) and typ.name == 'List' and any(lies_in(use.path, place) for place, _ in bodies):
                open_question('NR-54', f'eine Liste im GPU-Körper in Zeile {use.line}, deren Länge der Text nicht zeigt')
            continue
        for place, line in bodies:
            if lies_in(use.path, place) and not lies_in(use.binding.place, place):
                if fixed_length(atom, facts) is not None:
                    open_question('NR-54', f'eine Liste fester Länge im GPU-Körper in Zeile {use.line}')
                lines.add(use.line if line is None else line)
    for line in sorted(lines):
        yield Finding('E-GPU-04', line, 'eine Liste wechselnder Länge im GPU-Körper; (bounded liste n)')
    strings = set()
    for path, typ in typing(facts).types.items():
        for place, line in bodies:
            if lies_in(path, place) and isinstance(resolved(typ), Con) and resolved(typ).name in ('String', 'Map') and not (
                    resolved(typ).name == 'Map' and is_field_path(node_at(facts, path))):     # a field with a map: GPU-28
                strings.add(node_at(facts, path).line if line is None else line)
    for line in sorted(strings):
        yield Finding('E-GPU-04', line, 'ein String oder eine Map im GPU-Körper')
```
