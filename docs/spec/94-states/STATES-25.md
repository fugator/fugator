---
type: rule
id: STATES-25
title: "Neben einem Event kein Zustand"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-REIN-01
---
# STATES-25 Neben einem Event kein Zustand

> Zustand hinter `:when` neben `:on` ist `E-REIN-01`, wie in einem `fn`.

S20 des Pakets ([[ADR-0145]], P5). Dort rechnet der Ausdruck einmal für jedes Event, das passt, also keinmal oder mehrmals im Tick:

```fuga finding=E-REIN-01@6
(defenum Z (A) (B))
(defenum T (Go))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(let [n (+ (prev n -1) 1)]
  (states (A) :events (port pult op)
    ((A) (to (B) :on (Go) :when (rising (> n 2))))))
```

„Wie in einem `fn`“ heißt auch: über einen Aufruf ([[FN-13]]), für das Bit eines eigenen Zweigs ([[FN-12]]) und für ein `prev` auf einen Namen, den die Zeile selbst bindet; ein `prev` auf einen Namen von außen ist erlaubt ([[FN-02]]):

```fuga finding=E-REIN-01@7,E-REIN-01@8,E-REIN-01@9
(defenum Z (A) (B))
(defenum T (Go Int))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(states (A) :events (port pult op)
  ((A)
    (to (B) :on (Go k) :when (> (zaehler) 2))
    (to (B) :on (Go k) :when (if (> k 1) (entered?) false))
    (to (B) :on (Go k) :when (= (prev k 0) k))))
```

```fuga clean value=1,1,1,2
(defenum Z (A) (B))
(defenum T (Go))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(let [n (+ (prev n -1) 1)]
  (match (states (A) :events (port pult op) ((A) (to (B) :on (Go) :when (> (prev n -1) 1)))) ((A) 1) ((B) 2)))
;; @ 3 pult op (Go)
;; @ 5 pult op (Go)
```

Hinter einem `back-to` mit `:on` und ohne `:when` steht nichts, was rein sein müsste; hier fragt das Programm außerdem nach `(entered?)`:

```fuga clean value=1,2,2,1,2
(defenum Z (A) (B))
(defenum T (Go))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (A) :events (port pult op)
         ((A) (to (B) :when (not (entered?))))
         ((B) (back-to (A) :on (Go))))
  ((A) 1) ((B) 2))
;; @ 5 pult op (Go)
```

Eine Wirkung ist dort `E-REIN-02`; daran hält das Modell noch an wie in jedem `fn` (Kasten `effect-purity` in [[62-effects]]):

```fuga clean open=effect-purity
(defenum Z (A) (B))
(defenum T (Go))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(states (A) :events (port pult op) ((A) (to (B) :on (Go) :when (do (send 1 -> p) true))))
```

## Modell

Die Regeln über einen `fn` fragen, was in ihm steht; hier bekommen sie an seiner Stelle, was rein sein muss.

```python
def pure_parts(facts):
    """What is pure like the body of a fn, each as the place around it and its expressions: a line with :on, and the
    start and each other target (STATES-26)."""
    out = []
    for node in facts.notes.get('states', []):
        start, events, groups = states_parts(node)
        out.append((start, [start]))
        for line in [line for group in groups for line in group.lines]:
            aim = [line.aim] if line.head == 'to' else []
            if ':on' in line.behind:
                out.append((line.node, aim + [line.behind[word] for word in line.behind if word == ':when']))
            else:
                out.append((line.aim, aim))
    return [(at, parts) for at, parts in out if parts]    # a back-to brings none itself


@rule('STATES-25')
def state_in_a_pure_part(facts):
    as_fns = [(Seq('(', (Atom('fn', at.line, at.path), Seq('[', (), at.line, at.path), *parts), at.line, at.path), None)
              for at, parts in pure_parts(facts)]
    only = replace(facts, notes={**facts.notes, 'fns': as_fns})
    for f in [*state_in_fn(only), *reading_call_in_branch_of_fn(only), *stateful_call_in_fn(only)]:
        yield replace(f, text='in einem Ziel, in start und hinter :when neben :on steht kein Zustand, wie in einem fn')


def no_effect_there(facts):
    """No effect may stand there, as in a fn (PURE-06)."""
    facts.notes.setdefault('delegates', []).extend(e.path for at, parts in pure_parts(facts) for e in parts)


AFTER.insert(AFTER.index(effect_where_no_effect), no_effect_there)    # which looks at them (62-effects)
```
