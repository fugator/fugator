---
type: rule
id: STORE-01
title: "Stored, stored und Save"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "kern 4.2 Nr. 3"
---
# STORE-01 Stored, stored und Save

> `(Stored x :type T :else wert)` ist ein getypter Speicherplatz des Hosts; gelesen wird mit `(stored x)`, geschrieben mit der Wirkung `(Save x wert)`.

Aus kern 4.2 Nr. 3, Satz 1 ([[ADR-0074]], Satz N1). Eine Deklaration `Stored` steht auf oberster Ebene und gehört nicht zu `main` ([[TICK-05]]); `(stored x)` liest ihren Inhalt, und `(Save x wert)` ist eine Wirkung wie ein `send` ([[62-effects]]). Was `stored` in einem Tick gibt, sagen [[STORE-03]] und [[STORE-04]], was beim Start da ist, [[STORE-16]]. Ohne einen Lauf davor hält `n` seinen `:else`:

```fuga clean value=0,0,0
(Stored n :type Int :else 0)
(stored n)
```

Ein `Save` steht unter den Wirkungen des Ticks, mit dem Namen des `Stored` als Ziel:

```fuga clean value=7,7 effects=7->n,7->n
(Stored n :type Int :else 0)
(let [a 7]
  (Save n a)
  a)
```

Anders geschrieben kennt das Modell `stored` und `Save` nicht (Kasten `signatures` in [[54-types]]). Ein `Save` auf oberster Ebene hat einen großgeschriebenen Kopf und ist nach kern 1.4 eine Deklaration, die nicht zu `main` gehört ([[TICK-05]]); was sie bedeutet, sagt kein Satz (Kasten `library` in [[20-expressions]]):

```fuga clean open=signatures
(Stored n :type Int :else 0)
(stored n 1)
```

```fuga clean open=signatures
(Stored n :type Int :else 0)
(let [a 1]
  (Save n)
  a)
```

```fuga clean open=library
(Stored n :type Int :else 0)
(Save n 1)
(stored n)
```

## Modell

`saved` legt jedes `Save` eines Ticks in den Lauf ab, wie eine Nachricht aus diesem Tick, numeriert in der Folge seiner Wirkungen ([[STORE-04]], [[STORE-05]]); `TOLD` in [[61-ports]] ruft es nach jedem Tick jeder Island.

```python
@dataclass(frozen=True)
class Store:
    """The target of a Save: the Stored of this name. An example shows it by its name, like the target of a send."""
    name: str

    def __str__(self):
        return self.name


@scanner('stored')
def scan_stored(node, scope, owner, facts):
    if len(node.items) != 2:
        leave_open(facts, 'signatures', f'stored in Zeile {node.line} ist nicht (stored x)')
        return
    facts.note('stored-reads', node)


@scanner('Save')
def scan_save(node, scope, owner, facts):
    if len(node.items) != 3:
        leave_open(facts, 'signatures', f'Save in Zeile {node.line} ist nicht (Save x wert)')
        return
    if len(node.path) == 1:
        leave_open(facts, 'library', f'Save auf oberster Ebene in Zeile {node.line}')    # a declaration there (TICK-05)
        return
    scan(node.items[2], scope, owner, facts)
    facts.note('saves', node)
    facts.note('effects', node)


@form('stored')
def eval_stored(node, env, run):
    return content(run.island, node.items[1].text)


@form('Save')
def eval_save(node, env, run):
    run.effects.append((Store(node.items[1].text), evaluate(node.items[2], env, run), node.line))
    return UNIT


def saved(islands, name, k, effects):
    """Each Save of a tick goes into the run like a message from the tick, in the order of its effects."""
    clock = islands.clock(name)
    for n, (target, value, line) in enumerate(effects):
        if isinstance(target, Store):
            islands.saves.append(Letter(Message(name, k, n, clock.time(k)), target.name, value, clock.begins(k)))


TOLD.append(saved)
```
