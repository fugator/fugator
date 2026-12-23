---
type: rule
id: FADE-42
title: "Was `retain` liefert"
status: decided
decisions:
  - "[[ADR-0070]]"
---
# FADE-42 Was `retain` liefert

> `(retain xs :key f :for t)` liefert eine Liste, deren Elemente die Felder `value` und `alive` haben.

Aus F3, Karte 4 ([[ADR-0070]]), in der Form des Korpus: `03-foyer` schreibt dazu „Es liefert (List (Retained Body)) mit .value und .alive.“ Unter Karte 4 B hat jedes Element dazu das Feld `weight` ([[FADE-44]]). Der Typ eines Elements heißt im Modell `(Retained a)`, mit `a` dem Typ der Elemente von `xs`; so schreibt ihn `03-foyer`. Im ersten Tick ist jedes Element da:

```pycon
>>> show_value(run_ticks(read('(retain [1] :key (fn [x] x) :for 1.0)'), 1)[0][0])
'[(Retained :value 1 :alive true :weight 1.0)]'
```

Ein Programm liest die Felder wie die eines Records:

```fuga clean value=[2|4]
(for-each [r (retain [1 2] :key (fn [x] x) :for 1.0)]
  (if r.alive (* 2 r.value) 0))
```

Ein Feld, das ein Element nicht hat, ist `E-TYP-11` ([[REC-04]]):

```fuga finding=E-TYP-11@2
(for-each [r (retain [1 2] :key (fn [x] x) :for 1.0)]
  r.farbe)
```

`retain` hat Zustand wie ein Operator der Bibliothek mit Zustand (P10): In einem `fn` ist es `E-REIN-01` ([[FN-02]]).

```fuga finding=E-REIN-01@1
(let [f (fn [xs] (retain xs :key (fn [x] x) :for 1.0))]
  (f [1 2]))
```

## Modell

`retain` ist ein Operator der Bibliothek: Er nimmt eine Liste und die benannten Parameter `:key` und `:for`, ohne Vorgabe ([[FADE-46]]); was `:key` gibt, ist ein Schlüssel ([[FADE-48]]).

```python
RETAIN = Signature('retain', [list_type(Con('a'))], {':key': (fn_type([Con('a')], Con('k')), None), ':for': (FLOAT, None)},
                   list_type(Con('Retained', (Con('a'),))), {'a': Con('a'), 'k': Con('k')})


@scanner('retain')
def scan_retain(node, scope, owner, facts):
    facts.note('retains', node)
    for item in node.items[1:]:
        scan(item, scope, owner, facts)


@typer('retain')
def type_retain(node, t):
    result = call_with(RETAIN, node, t)
    key(t.facts.notes['instantiated'][node.path]['k'], node, t)
    return result


def retained_field(whole, name, node, t):
    """The fields of an element of retain: value, alive and weight."""
    if isinstance(whole, Con) and whole.name == 'Retained':
        return {'value': whole.args[0], 'alive': BOOL, 'weight': FLOAT}.get(name)
    return None


FIELD_TYPES.append(retained_field)
CELLS.append(lambda facts: [(n, 'retain hält die fehlenden Elemente') for n in facts.notes.get('retains', [])])
AT_TICK_DT.append(lambda facts: facts.notes.get('retains', []))                 # FADE-43, FADE-44
```
