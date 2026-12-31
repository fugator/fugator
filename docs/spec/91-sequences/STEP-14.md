---
type: rule
id: STEP-14
title: "Die Antwort"
status: decided
decisions:
  - "[[ADR-0134]]"
---
# STEP-14 Die Antwort

> Als Ausdruck hat ein Warteschritt den Typ `Unit`, mit `:timeout` den Typ `Bool`, wahr, wenn er mit `c` endete; ist `c` vom Typ `(Option T)`, ist er vom Typ T mit dem Wert x, mit `:timeout` vom Typ `(Option T)`.

S14 des Pakets ([[ADR-0134]], Karte 5). Ohne Frist gibt eine `Option` ihren Inhalt:

```fuga clean effects=-,-,-,7->p,-
(let [n (+ (prev n -1) 1)]
  (sequence
    (let [x (wait-for (if (= n 3) (Some 7) (None)))]
      (send x -> p))))
```

Mit Frist bleibt sie eine `Option`:

```fuga clean effects=-,-,7->p,-
(let [n (+ (prev n -1) 1)]
  (sequence
    (match (wait-for (if (= n 2) (Some 7) (None)) :timeout 0.05)
      ((Some x) (send x -> p))
      ((None) (send 0 -> p)))))
```

```fuga clean effects=-,-,-,0->p,-
(let [n (+ (prev n -1) 1)]
  (sequence
    (match (wait-for (if (= n 9) (Some 7) (None)) :timeout 0.05)
      ((Some x) (send x -> p))
      ((None) (send 0 -> p)))))
```

Wer eine Frist setzt und die Antwort nicht nimmt, lässt einen `Bool` übrig ([[STEP-40]]); das ist gewollt, denn sonst ginge es nach der Frist still weiter:

```fuga finding=E-TYP-08@2
(let [n (+ (prev n -1) 1)]
  (sequence (wait-for (= n 6) :timeout 0.1) (send 1 -> p)))
```

Ohne Frist gibt es nichts zu fragen:

```fuga finding=E-TYP-09@2
(let [n (+ (prev n -1) 1)]
  (sequence (if (wait-for (= n 6)) (send 1 -> p) (send 0 -> p))))
```

Auch wo erst der Gebrauch einer Funktion sagt, was `c` ist:

```fuga finding=E-TYP-09@4
(let [n (+ (prev n -1) 1)
      q (fn [w] w)]
  (sequence
    (if (wait-for (q (= n 2))) (send 1 -> p) (send 0 -> p))))
```

Ist schon `c` falsch, ist die Antwort kein zweiter Befund ([[TYPE-20]]):

```fuga finding=E-TYP-09@2
(sequence
  (match (wait-for 1) ((Some x) (send x -> p)) ((None) (send 0 -> p))))
```

```fuga clean effects=-,-,4->p,-
(let [n (+ (prev n -1) 1)
      q (fn [w] w)]
  (sequence
    (let [x (wait-for (q (if (= n 2) (Some 3) (None))))]
      (send (+ x 1) -> p))))
```

Wo `c` ein Loch ist oder der Prüfer es nicht kennt, kann `x` von jedem Typ sein ([[FIND-03]]):

```fuga clean value=() effects=- unfinished=1
(sequence (let [x (wait-for _)] (send (+ x 1) -> p)))
```

## Modell

```python
def answer_type(until, waited, options, t):
    """The type of the answer of a waiting step with a c, once the type of c is known."""
    out, step = t.var(until.line), until.path[:-1]

    def used():                                          # what uses the answer may say which of the two it is, also beside a hole
        if not isinstance(resolved(out), Var):
            return
        start = len(t.trail)
        for node, own, cell, written in t.cells:         # a cell that begins with the answer, too (PREV-07)
            unify(own, cell, t.trail)
        if ':timeout' in options:
            unify(out, waited, t.trail)
        whole = resolved(out)
        if isinstance(whole, Con):
            t.types[step] = Con(whole.name, (ANY,) * len(whole.args))
        elif whole.texel:
            t.types[step] = resolved(whole.texel)
        elif any(whole is resolved(typ) for typ in t.facts.notes.get('taken-apart', [])):
            t.types[step] = Con(OPTION, (ANY,))            # an Option or a Result, and a Result it is never
        elif ':timeout' in options:
            t.types[step] = BOOL                          # as long as nothing says that it is an Option
        undo(t.trail, start)

    def check():
        whole = seen(waited, t)
        some = isinstance(whole, Con) and whole.name == OPTION
        if not some and not t.expect(BOOL, waited, until, 'worauf ein Schritt wartet') or whole == ANY:
            given = ANY                                   # the answer to what is wrong is not wrong again (TYPE-20)
        else:
            given = waited if ':timeout' in options else whole.args[0] if some else UNIT_TYPE
        t.becomes(UNIT_TYPE if ':for' in options else given, out, until)      # STEP-39
    t.known(waited, check)
    t.at_end.append(used)
    return out


def answer(v, options):
    """The answer of a waiting step that ends in this tick, where c is v; without a c, v is False."""
    if ':timeout' in options:
        return v
    return v.payload[0] if isinstance(v, Case) and ':for' not in options else UNIT


def came(v):
    """Does c with this value end the waiting: is it true, or a (Some x)?"""
    return v.name == 'Some' if isinstance(v, Case) else v
```
