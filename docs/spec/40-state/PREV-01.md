---
type: rule
id: PREV-01
title: "Voriger Wert"
status: decided
source: "kern 4.1 Nr. 1 (E1, E5)"
diagnostic: E-ZUSTAND-02
decisions:
  - "[[ADR-0080]]"
---
# PREV-01 Voriger Wert

> `(prev e start)` ist der Wert von `e` bei der vorigen Aktivierung des Kontexts, in dem `e` berechnet wird; beim ersten Mal und nach einem Reset ist es `start`.

Der zweite Satz von kern 4.1 Nr. 1, wörtlich; so hat es [[ADR-0080]] (Karte 1) entschieden. Davor stand hier dazu der erste Satz „`prev` ist die einzige Zustandsform.“, die Überschrift von E1 in `korpus/befunde.md` (30.11.2026): „**E1. `prev` ist die einzige Zustandsform.** `(prev x init)` liefert den Wert von `x` bei der vorigen Aktivierung, beim ersten Mal `init`. Die Form `state` entfällt; sie kann bei Bedarf als Umschreibung zurückkommen.“ Gemeint war, dass es neben `prev` keine eigene Form `state` gibt; wörtlich gelesen widersprach der Satz aber [[GPU-54]] („`readback` ist Zustand …“) und [[PURE-01]], die weitere Formen mit Zustand nennen. Was Zustand hat, sagen [[PURE-01]], [[PURE-03]] und [[GPU-54]]. Eine Form `state` kennt das Modell nicht; `(let [x (state 0)] x)` hält wie jeder Kopf, den es nicht kennt, am Kasten `library` an.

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

Der fehlende Startwert ist ein Fehler, worauf `prev` auch zurückblickt, selbst über einem Loch `_` ([[HOLE-04]]):

```fuga finding=E-ZUSTAND-02@1 unfinished=1
(prev _)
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

Eine Meldung, die von einem Rückblick über einem Ausdruck ohne Namen spricht, nennt die Form, die dasteht: `prev` oder `readback` ([[GPU-54]], [[ADR-0080]]):

```pycon
>>> [unnamed(p) for p in gather(read('(prev (+ 1 2) 0)\n(readback (+ 1 2) 0.0)')).notes['prevs']]
['prev über einem Ausdruck ohne Namen', 'readback']
```

Ein `prev` ohne Startwert bleibt Zustand. Dass ein `fn` keinen eigenen haben darf ([[FN-12]]), ist ein zweiter Fehler und bleibt nach der Reparatur des ersten:

```fuga finding=E-ZUSTAND-02@1,E-REIN-01@1
(let [f (fn [x] (prev x))]
  (f 1))
```

War der Wert davor keine endliche Zahl, liest `prev` den, den die Zelle zuletzt angenommen hat ([[FINITE-05]]). `x` ist hier 1.0, NaN, 3.0, 4.0:

```fuga clean value=0.0,1.0,1.0,3.0
(let [t (+ (prev t 0) 1)
      x (if (= t 2) (/ 0.0 0.0) (float t))]
  (prev x 0.0))
```

## Modell

Der Prüfer schreibt zu jedem `prev` auf, worauf es zurückblickt, mit welchem Startwert und wo es steht. Ebenso schreibt er ein `readback` auf, mit seinem Kopf ([[GPU-54]]); ohne Startwert ist es nicht `E-ZUSTAND-02`, sondern `E-GPU-13` ([[GPU-49]]).

```python
@dataclass(eq=False)
class PrevNote:
    line: int
    place: tuple
    of: object            # the expression prev looks back at
    target: object        # the Use if prev looks back at a name, else None
    start: object         # the start expression as written, or None
    unclear: bool         # at _ or a field path with no name before its first point: whether that is a name is open
    head: str = 'prev'    # the form: a readback is noted as a prev over an expression without a name (GPU-54)


@scanner('prev')
def scan_prev(node, scope, owner, facts):
    items = node.items
    if len(items) < 2:
        facts.malformed.append((node.line, 'prev ohne Ausdruck'))
        return apart(node, (), scope, owner, facts)
    wrong = len(items) != 3 and reset_reader(node) is None                            # a :reset written right the reader writes out (PREV-15)
    if wrong and len(items) > 3:
        facts.malformed.append((node.line, 'hinter dem Startwert eines prev steht nur :reset mit einer Bedingung oder :resize'))      # PREV-16
    target, unclear = None, False
    if is_name(items[1]) or begins_with_name(items[1]):  # as a bare name or a field path (LET-03, LET-07)
        target = resolve(items[1], scope, owner, True)
        facts.uses.append(target)
    else:
        scan(items[1], scope, owner, facts)
        unclear = is_blank(items[1]) or is_field_path(items[1])
    facts.note('prevs', PrevNote(node.line, node.path, items[1], target, items[2] if len(items) > 2 else None, unclear))
    for item in items[2:]:
        scan(item, scope, owner, facts)
    if wrong:                                            # E-ZUSTAND-02 (PREV-01) or PREV-16; it is like a hole (FIND-12), but what stands in it is read
        facts.notes.setdefault('apart', {})[node.path] = items[1:]


def unnamed(p):
    """How a message names the look back of a prev over an expression without a name: by the form that stands there."""
    return 'readback' if p.head == 'readback' else 'prev über einem Ausdruck ohne Namen'


@rule('PREV-01')
def prev_without_start(facts):
    for p in facts.notes.get('prevs', []):
        if p.start is None and p.head == 'prev':
            yield Finding('E-ZUSTAND-02', p.line, 'prev ohne Startwert')
```
