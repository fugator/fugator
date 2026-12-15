---
type: rule
id: COLL-13
title: ":key über einer Seq ist ein Fehler"
status: decided
diagnostic: E-SAMMLUNG-06
decisions:
  - "[[ADR-0052]]"
---
# COLL-13 `:key` über einer `Seq` ist ein Fehler

> Ein `:key` an einem `for-each` über eine `Seq` ist `E-SAMMLUNG-06`.

N26 ([[ADR-0052]], Karte zu P13). Über einer `Seq` hängt der Zustand am Index ([[COLL-07]]). Der Vorschlag ist, über die Liste zu laufen, aus der die Folge kommt:

```fuga finding=E-SAMMLUNG-06@1
(for-each [i (range 3) :key i] (prev i 0))
```

Das Dokument schrieb `(for-each [b (bounded bodies 8) :key b.id] b)`; ohne Records heißt es hier:

```fuga finding=E-SAMMLUNG-06@1
(for-each [b (bounded [5 6 7] 2) :key b] (prev b 0))
```

Eine Folge bleibt eine Folge, auch wenn ein `let` sie zurückgibt:

```fuga finding=E-SAMMLUNG-06@1
(for-each [i (let [n 3] (range n)) :key i] (prev i 0))
```

Über eine Liste ist `:key` erlaubt, und `bounded` darf das Ergebnis danach abschneiden:

```fuga clean value=[0|0],[5|6]
(bounded (for-each [x [5 6 7] :key x] (prev x 0)) 2)
```

Steht die Folge nicht als erste Sammlung, ist offen, ob der Satz gilt ([[NR-62]]).

## Modell

```python
@rule('COLL-13')
def key_at_seq(facts):
    for node in facts.notes.get('for-eachs', []):
        if ':key' not in each_parts(node)[1]:
            continue
        kinds = known(node, kinds_in(node, facts), facts)
        if kinds[0] == 'seq':
            yield Finding('E-SAMMLUNG-06', node.line, ':key an einem for-each über eine Seq; über die Liste laufen, aus der sie kommt')
        elif 'seq' in kinds:
            open_question('NR-62', f'eine Seq steht nicht als erste Sammlung im for-each mit :key in Zeile {node.line}')
```
