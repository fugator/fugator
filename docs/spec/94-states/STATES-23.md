---
type: rule
id: STATES-23
title: "Ein Zustand ohne Weg"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: W-HINWEIS-29
---
# STATES-23 Ein Zustand ohne Weg

> Führt zu einem Fall des Enums weder `start` noch eine Zeile `(to …)`, gibt `check` den Hinweis `W-HINWEIS-29`; ein Ziel, das erst beim Rechnen feststeht, führt zu jedem Fall.

S18 des Pakets ([[ADR-0145]], P8). Der Hinweis steht am Fall:

```fuga finding=W-HINWEIS-29@4 value=1,2
(defenum Z
  (A)
  (B)
  (C))
(match (states (A) ((A) (to (B) :when true))) ((A) 1) ((B) 2) ((C) 3))
```

```fuga finding=W-HINWEIS-29@2 value=1,2
(defenum Z
  (C)
  (A)
  (B))
(match (states (A) ((A) (to (B) :when true))) ((A) 1) ((B) 2) ((C) 3))
```

Hier wählt erst das Event das Ziel, und dort erst die Bedingung:

```fuga clean value=1,1
(defenum Z (A) (B) (C))
(defenum T (Zeige Z))
(defisland pult :tick 60 :out [(op (Events T))] (send (Zeige (A)) -> op))
(match (states (A) :events (port pult op) (_ (to x :on (Zeige x)))) ((A) 1) ((B) 2) ((C) 3))
```

```fuga clean value=1,2
(defenum Z (A) (B) (C))
(match (states (A) (_ (to (if true (B) (C)) :when true))) ((A) 1) ((B) 2) ((C) 3))
```

Verdeckt eine Bindung den Namen eines Falls ([[LET-04]]), ist `(B)` ein Aufruf, und was er gibt, steht erst beim Rechnen fest:

```fuga clean value=1,1,3
(defenum Z (A) (B) (C))
(let [n (+ (prev n -1) 1)
      B (fn [] (if (> n 1) (C) (A)))]
  (match (states (A) ((A) (to (B) :when true))) ((A) 1) ((B) 2) ((C) 3)))
```

`back-to` führt nur zu einem Zustand, der schon galt. Ein Payload zählt nicht, nur der Fall:

```fuga finding=W-HINWEIS-29@2 value=1,1
(defenum Akt (Intro) (Malen))
(defenum Z (Aus) (Show Akt) (Pause))
(match (states (Aus)
         ((Aus) (to (Show (Intro)) :after 1.0))
         ((Show _) (back-to (Pause) :when true)))
  ((Aus) 1) ((Show a) 2) ((Pause) 3))
```

Steht das Enum nicht im Programm, steht der Hinweis am `states`:

```fuga finding=W-HINWEIS-29@1 value=false,false
(defop nie [] -> (Option Int) (states (None) ((None) (to (None) :when false))))
(is (nie) Some)
```

Wo kein `states` stehen darf, sucht das Modell seine Fälle nicht ([[PURE-58]]):

```fuga finding=E-FREI-01@2 open=library
(defenum Z (A) (B))
(Control c :default 1.0 :range (states (A) ((A) (to (B) :after 0.05))))
(control c)
```

Haben zwei Enums diesen Fall, steht der Hinweis an dem des Enums, über das der `states` geht; welches das ist, sagt hier `(A)`:

```fuga finding=E-NAME-02@2,W-HINWEIS-29@2
(defenum Q (C))
(defenum Z (A) (B) (C Int))
(states (A) ((A) (to (B) :after 0.02)))
```

## Modell

```python
def written_case(aim, cases, facts):
    """The case an expression builds, where the text says it; None where a binding of its name hides the case (LET-04)."""
    if not (is_call(aim) and aim.items[0].text in cases):
        return None
    b = next((u.binding for u in facts.uses if u.path == aim.items[0].path), None)
    return aim.items[0].text if b is None or names_definition(b, facts) else None


def states_built(node):
    """The start and each target of a states: the expressions that build its states."""
    start, events, groups = states_parts(node)
    return [start] + [line.aim for group in groups for line in group.lines if line.head == 'to']


@rule('STATES-23')
def states_without_a_way(facts):
    for node in facts.notes.get('states', []):
        t = typing(facts)
        whole = seen(t.types.get(node.path, ANY), t)
        cases, tree = cases_of(whole, t) or {}, defined_in(facts).enums[whole.name][0] if is_enum(whole, t) else None
        led_to = [written_case(aim, cases, facts) for aim in states_built(node)]
        if None not in led_to:
            for case in [case for case in cases if case not in led_to]:
                at = next((c for d in facts.top if d is tree for c in d.items[2:] if c.items[0].text == case), node)
                yield Finding('W-HINWEIS-29', at.line, f'zu ({case}) führt im states in Zeile {node.line} kein Weg')
```
