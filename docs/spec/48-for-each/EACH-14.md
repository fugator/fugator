---
type: rule
id: EACH-14
title: "(entered?) im Körper eines for-each"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# EACH-14 `(entered?)` im Körper eines `for-each`

> `(entered?)` im Körper ist wahr, wenn Schlüssel oder Index neu sind, über einen Pool bei neuer Generation.

Der zweite Satz von Z6 ([[ADR-0052]]), aus kern 4.4 Nr. 2: „Im `for-each` ist ein neuer Schlüssel oder Index ein Eintritt“, und E11: „Neubeginn und `(entered?)` bei neuer Generation“. Der Element-Körper ist ein Kontext (kern 4.4 Nr. 1, [[ENTER-02]]). Im ersten Lauf ist jedes Element neu, danach keines mehr:

```fuga clean value=[true|true|true],[false|false|false],[false|false|false]
(for-each [p [1 2 3]]
  (entered?))
```

Ein Schlüssel, der dazukommt, ist neu. Hier gibt ein Element 0 in dem Lauf, in dem es eintritt, und danach seinen Zähler:

```fuga clean value=[0],[2|0],[3|2]
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (< t 1) [1] [1 2]) :key x]
    (let [n (+ (prev n 0) 1)]
      (if (entered?) 0 n))))
```

Über einen Pool ist ein Platz neu, wenn er eine neue Generation hat. Hier füllt `append` in jedem Tick einen Platz; ist der Pool voll, ersetzt das neue Element das älteste ([[COLL-26]]):

```fuga clean value=<true|_>,<false|true>,<true|false>,<false|true>
(let [ps (append (prev ps (pool Int :capacity 2 :domain :cpu :overflow :ring)) [1])]
  (for-each [p ps] (entered?)))
```

Ohne `:key` über eine Liste, deren Länge sich ändern kann, ist offen, ob das Bit Zustand im Körper ist, für den `check` warnt ([[NR-57]]); das Modell hält dort an:

```fuga clean open=NR-57
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (< t 1) [1] [1 2])]
    (entered?)))
```

## Modell

Ein Element, das läuft, schreibt sein Bit wie ein Zweig, der läuft ([[ENTER-04]]); `(entered?)` im Körper liest das Bit des nächsten Kontexts um sich ([[ENTER-02]]). Ein Element, das im vorigen Lauf nicht da war, hat kein Bit: Seine Zellen haben mit dem Ende des Elements neu begonnen ([[EACH-16]]).

```python
def entering(place, run):
    """The body of an element is a context, and it runs in this tick."""
    run.fresh[(place, ENTRY)] = True
```

Steht der `for-each` im Startwert eines `prev`, hängt an [[NR-57]], ob das Bit eines Elements eigener Zustand des Startwerts ist, den er nicht haben darf ([[PREV-06]]). In einem Zweig eines `if` im Startwert ist `(entered?)` ohnehin ein Fehler ([[ENTER-09]]). Sonst hält das Modell an, wo `(entered?)` im Startwert das Bit eines Elements liest:

```fuga clean open=NR-57
(let [a [true]]
  (prev a (for-each [x [1 2]] (entered?))))
```

```python
def innermost_context(start, node):
    """Walking from start down to node: 'branch' if the last context passed is a branch of an if, 'element' if the body of a for-each."""
    here, last = start, None
    for k in node.path[len(start.path):]:
        if is_call(here) and here.items[0].text in ('if', 'for-each') and k >= 2:
            last = 'branch' if here.items[0].text == 'if' else 'element'
        here = here.items[k]
    return last


@rule('EACH-14')
def element_bit_in_start(facts):
    for node in facts.notes.get('entered', []):
        for p in facts.notes.get('prevs', []):
            if in_start_of(node.path, p) and not branch_between(p.start, node, facts) and innermost_context(p.start, node) == 'element':
                open_question('NR-57', f'(entered?) in Zeile {node.line} liest das Bit eines Elements im Startwert')
    return []
```
