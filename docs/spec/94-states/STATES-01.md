---
type: rule
id: STATES-01
title: "Eine Kernform"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-FORM-03
implementation: "`scan_states`; ihren Befund meldet [[FORM-01]]"
---
# STATES-01 Eine Kernform

> `states` ist eine Kernform, `(states start :events e gruppe …)`, mit mindestens einer Gruppe; `:events e` darf fehlen.

S1 des Pakets ([[ADR-0145]], R1). Nach `sequence` ([[STEP-01]]) ist es die neunzehnte; die Liste führt das Modell in `CORE_FORMS` ([[20-expressions]]). Der kleinste Automat hat einen Zustand und eine Zeile, die nie zutrifft:

```fuga clean value=1,1,1
(defenum Z (A))
(match (states (A) ((A) (to (A) :when false))) ((A) 1))
```

```fuga finding=E-FORM-03@2
(defenum Z (A))
(states (A))
```

```fuga finding=E-FORM-03@1
(states)
```

Hinter `:events` steht ein Ausdruck, und dann kommen die Gruppen:

```fuga finding=E-FORM-03@2
(defenum Z (A))
(states (A) :events ((A) (to (A) :when false)))
```

Den Namen kann ein Programm nicht binden ([[LET-10]]):

```fuga finding=E-NAME-04@1
(let [states 1] states)
```

## Modell

```python
@scanner('states')
def scan_states(node, scope, owner, facts):
    wrong = miswritten(node)
    if wrong:
        facts.malformed.extend((n.line, text) for n, text in wrong)
        return apart(node, (), scope, owner, facts)
    facts.note('states', node)
    start, events, groups = states_parts(node)
    for e in (start, events):
        if e is not None:
            scan(e, scope, owner, facts)
    for group in groups:
        around = scope + (pattern_frame(group.node.path, group.pattern, facts),)
        for line in group.lines:
            inner = around + (pattern_frame(line.node.path, line.behind[':on'], facts),) if ':on' in line.behind else around
            if line.head == 'back-to':
                pattern_frame(line.aim.path, line.aim, facts)
            else:
                scan(line.aim, inner, owner, facts)
            for word in (':after', ':when'):
                if word in line.behind:
                    scan(line.behind[word], inner, owner, facts)
```
