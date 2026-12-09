---
type: rule
id: PREV-01
title: "Voriger Wert"
status: decided
source: "kern 4.1 Nr. 1 (E1, E5)"
diagnostic: E-ZUSTAND-02
---
# PREV-01 Voriger Wert

> `prev` ist die einzige Zustandsform. `(prev e start)` ist der Wert von `e` bei der vorigen Aktivierung des Kontexts, in dem `e` berechnet wird; beim ersten Mal und nach einem Reset ist es `start`.

```fuga finding=E-ZUSTAND-02@2
(let [a 1]
  (prev a))
```

```fuga finding=E-FORM-03@2
(let [a 1]
  (prev))
```

```fuga clean value=0,1,1
(let [a 1]
  (prev a 0))
```

Der Prüfer liest auch, was in einem `prev` steht. Nur der bloße Name darf nach vorn zeigen; in einem Ausdruck und im Startwert gilt LET-03:

```fuga finding=E-NAME-01@1,W-ZUSTAND-03@1
(let [a (prev (+ b 1) 0)
      b 2]
  a)
```

```fuga finding=E-NAME-01@1
(let [a (prev b c)
      b 2
      c 3]
  a)
```

## Modell

Der Prüfer schreibt zu jedem `prev` auf, worauf es zurückblickt, mit welchem Startwert und wo es steht.

```python
@dataclass(eq=False)
class PrevNote:
    line: int
    place: tuple
    target: object        # the Use if prev looks back at a name, else None
    start: object         # the start expression as written, or None


@scanner('prev')
def scan_prev(node, scope, owner, facts):
    items = node.items
    if len(items) < 2:
        facts.malformed.append((node.line, 'prev ohne Ausdruck'))
        return
    if len(items) > 3:
        leave_open(facts, 'rewrites', f'prev mit Optionen in Zeile {node.line}')
        return
    target = None
    if is_name(items[1]) or is_field_path(items[1]):     # as a bare name or a field path (LET-03)
        target = resolve(items[1], scope, owner, True)
        facts.uses.append(target)
    else:
        scan(items[1], scope, owner, facts)
    facts.note('prevs', PrevNote(node.line, node.path, target, items[2] if len(items) == 3 else None))
    for start in items[2:]:
        scan(start, scope, owner, facts)


@rule('PREV-01')
def prev_without_start(facts):
    for p in facts.notes.get('prevs', []):
        if p.start is None:
            yield Finding('E-ZUSTAND-02', p.line, 'prev ohne Startwert')
```
