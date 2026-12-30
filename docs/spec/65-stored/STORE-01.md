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

Als Wirkung macht `Save` einen Körper unrein: Ändert ein Swap den Körper eines `every-when`, der speichert, läuft er nicht einmal sofort, sondern wartet auf seine Bedingung ([[EVERY-16]]):

```fuga clean value=10,10,10,10,51,51
(Stored n :type Int :else 0)
(let [t (+ (prev t 0) 1)
      x (* 10 t)
      h (every-when (= t 5) (let [y x] (Save n y) y))]
  h)
;; === swap 2
(Stored n :type Int :else 0)
(let [t (+ (prev t 0) 1)
      x (* 10 t)
      h (every-when (= t 5) (let [y (+ x 1)] (Save n y) y))]
  h)
```

Wo keine Wirkung stehen darf, im Körper eines `fn` etwa, hält das Modell an einem `Save` an wie an einem `send` (Kasten `effect-purity` in [[62-effects]]):

```fuga clean open=effect-purity
(Stored n :type Int :else 0)
(let [f (fn [x] (Save n x))]
  (f 1))
```

Anders geschrieben kennt das Modell `stored` und `Save` nicht (Kasten `signatures` in [[54-types]]). Ein `Save` auf oberster Ebene hat einen großgeschriebenen Kopf und ist nach kern 1.4 eine Deklaration, die nicht zu `main` gehört ([[TICK-05]]); was sie bedeutet, sagt kein Satz (Kasten `library` in [[20-expressions]]):

```fuga clean open=signatures
(Stored n :type Int :else 0)
(stored n 1)
```

```fuga clean open=signatures
(Stored n :type Int :else 0)
(stored)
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

`saved` legt jedes `Save` eines Ticks in den Lauf ab, wie eine Nachricht aus diesem Tick, numeriert in der Folge seiner Wirkungen ([[STORE-04]], [[STORE-05]]), den Wert mit dem Typ, den sein `Stored` dabei hat ([[STORE-14]]); `TOLD` in [[61-ports]] ruft es nach jedem Tick jeder Island.

```python
@dataclass(frozen=True)
class Store:
    """The target of a Save: the Stored of this name. An example shows it by its name, like the target of a send."""
    name: str

    def __str__(self):
        return self.name


def stored_name(node):
    """The name that a Stored, a (stored x) or a Save names."""
    return node.items[1].text


@scanner('stored')
def scan_stored(node, scope, owner, facts):
    if len(node.items) != 2:
        return unread(node, scope, facts, 'signatures', f'stored in Zeile {node.line} ist nicht (stored x)')
    facts.note('stored-reads', node)


@scanner('Save')
def scan_save(node, scope, owner, facts):
    if len(node.items) != 3:
        return unread(node, scope, facts, 'signatures', f'Save in Zeile {node.line} ist nicht (Save x wert)')
    if len(node.path) == 1:
        leave_open(facts, 'library', f'Save auf oberster Ebene in Zeile {node.line}')    # a declaration there (TICK-05)
        return
    scan(node.items[2], scope, owner, facts)
    facts.note('saves', node)
    facts.note('effects', node)


@form('stored')
def eval_stored(node, env, run):
    return content(run.island, stored_name(node))


@form('Save')
def eval_save(node, env, run):
    value = evaluate(node.items[2], env, run)
    if GUARD['finite'](value):                            # STORE-32
        run.effects.append((Store(stored_name(node)), value, node.line))
    return UNIT


def saved(islands, name, k, effects):
    """Each Save of a tick goes into the run like a message from the tick, in the order of its effects, its value with
    the type of the Stored (STORE-14)."""
    clock = islands.clock(name)
    for n, (target, value, line) in enumerate(effects):
        if isinstance(target, Store):
            held = (saved_type(islands.trees, target.name), value)
            islands.saves.append(Letter(Message(name, k, n, clock.sends(k)), target.name, held, clock.leaves(k)))


TOLD.append(saved)
```
