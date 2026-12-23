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

Das gilt auch, wo der Name selbst der Texel ist, und wo ein anderer Typ stehen müsste; dort kommt `E-TYP-09` dazu:

```fuga finding=E-GPU-04@2 size=2x1
(let [s "a"]
  (generate (rel 1.0) (fn [p] s)))
```

```fuga finding=E-GPU-04@2,E-TYP-09@2 size=2x1
(let [s "a"]
  (generate (rel 1.0) (fn [p] (if s 1.0 2.0))))
```

Was ein Name von außerhalb bei sich rechnet, rechnet dort und nicht im GPU-Körper; der Vergleich zweier Strings hier läuft auf der CPU, und `n` ist 1:

```fuga clean value=2x1[1;1] size=2x1
(let [n (count (filter [0.5] (fn [x] (= "a" "a"))))]
  (generate (rel 1.0) (fn [p] n)))
```

Auch in einem Operator, dessen bloßer Name im GPU-Körper steht: Der Name steht für den `fn`, der den Operator dort aufruft ([[FN-05]]), und der Befund steht am Namen, hier in einem `let` und als Argument; am `let` dazu am Aufruf `(g …)`, der zu ihm führt, wie bei einem `fn` dort:

```fuga finding=E-GPU-04@3,E-GPU-04@4 size=2x1
(defop pruef [(x Float)] -> Float (if (= "a" "a") x 1.0))
(generate (rel 1.0) (fn [p]
  (let [g pruef]
    (g p.uv.x))))
```

```fuga finding=E-GPU-04@4 size=2x1
(defop pruef [(x Float)] -> Float (if (= "a" "a") x 1.0))
(defop wende [(g (Fn [Float] Float)) (x Float)] -> Float (g x))
(generate (rel 1.0) (fn [p]
  (wende pruef p.uv.x)))
```

Bindet ein `let` außerhalb des GPU-Körpers den Namen, steht der Befund allein am Aufruf im GPU-Körper, auch über einen zweiten Namen und ebenso bei einem `fn`:

```fuga finding=E-GPU-04@4 size=2x1
(defop pruef [(x Float)] -> Float (if (= "a" "a") x 1.0))
(let [g pruef
      h g]
  (generate (rel 1.0) (fn [p] (h p.uv.x))))
```

```fuga finding=E-GPU-04@3 size=2x1
(let [g (fn [x] (if (= "a" "a") x 1.0))
      h g]
  (generate (rel 1.0) (fn [p] (h p.uv.x))))
```

Außerhalb des GPU-Körpers ist er erlaubt:

```fuga clean value=2x1[1.0;1.0] size=2x1
(let [s "a"
      r (generate (rel 1.0) (fn [p] 1.0))]
  (if (= s "a") r r))
```

Maps kennt das Modell nicht (Kasten `values` in [[20-expressions]]).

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

Eine Animation gilt im GPU-Körper wie eine Liste wechselnder Länge ([[ANIM-24]], [[ADR-0105]]).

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
                leave_open(facts, 'NR-54', f'eine Liste im GPU-Körper in Zeile {use.line}, deren Länge der Text nicht zeigt')
            continue
        for place, line in bodies:
            if lies_in(use.path, place) and not lies_in(use.binding.place, place):
                if fixed_length(atom, facts) is not None:
                    leave_open(facts, 'NR-54', f'eine Liste fester Länge im GPU-Körper in Zeile {use.line}')
                    continue
                lines.add(use.line if line is None else line)
    for line in sorted(lines):
        yield Finding('E-GPU-04', line, 'eine Liste wechselnder Länge im GPU-Körper; (bounded liste n)')
    strings = set()
    for path in t.types:
        for place, line in bodies:
            if lies_in(path, place) and final_type(node_at(facts, path), t) == STRING:
                strings.add(node_at(facts, path).line if line is None else line)
    for line in sorted(strings):
        yield Finding('E-GPU-04', line, 'ein String im GPU-Körper')
```
