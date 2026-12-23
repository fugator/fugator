---
type: chapter
title: "Bibliothek, Teil 2: Paare, Maps und Listen"
status: draft
date: 2026-12-22
needs:
  - "[[59-interfaces]]"
  - "[[70-modules]]"
  - "[[71-incremental]]"
  - "[[73-library]]"
  - "[[75-identity]]"
  - "[[76-camera]]"
  - "[[77-draw]]"
  - "[[82-text]]"
---
# Bibliothek, Teil 2: Paare, Maps und Listen

Das Kapitel bringt aus dem Paket „Text und Daten“ ([[ADR-0112]]) die Paare, die Maps, die übrigen Operatoren an Listen und die beiden Namen, die eine Kurve lesen. Text steht in [[82-text]]; was `derive`, `Eq`, `Ord`, `Hash` und `Lerp` angeht, in [[59-interfaces]]. Was für alle Operatoren des Pakets gilt, in welchem Modul sie liegen, dass sie umgebungsfrei und deterministisch sind und welche in einem GPU-Körper gehen, sagen [[TEXT-01]] bis [[TEXT-05]].

Ein Name dieses Kapitels ist ein Name wie die aus [[73-library]]: Bindet ein `let` oder ein Parameter ihn, ist der Aufruf der Aufruf ihres Werts ([[LET-08]]); nimmt er eine andere Zahl von Argumenten, als seine Regel sagt, ist es `E-AUFRUF-01` ([[DEFOP-34]]). Wo eine Liste erwartet wird und etwas anderes steht, ist es `E-TYP-07` ([[COLL-61]]). Was über eine Liste, eine Map oder eine Kurve läuft oder eine Liste baut, ist nicht klein ([[INCR-17]]), und was eine Liste baut, legt in einem GPU-Körper etwas an ([[GPU-29]]). `at`, `get`, `pair` und `is-none` nehmen nur, was schon da ist.

```pycon
>>> report('(let [xs (range 3)] (count (reverse xs)))')
L S S S  (range 3)
L S S S  (count (reverse xs))
L S S S  (reverse xs)
>>> report('(let [xs (range 3)] (at xs 1))')
L S S S  (range 3)
```

```python
OVER = ('entries', 'keys', 'values', 'put', 'remove', 'from-entries', 'group-by', 'sort-by', 'sort', 'reverse', 'drop', 'set-at',
        'contains?', 'distinct', 'points', 'length-of')
LOOPS.extend(OVER)
OVER_COLLECTION.extend(OVER)
GIVEN.update({'group-by': ((0,),), 'sort-by': ((0,),)})     # the key of each comes from an element of the list (INCR-28)
MADE.extend(('entries', 'keys', 'values', 'put', 'remove', 'from-entries', 'group-by', 'sort-by', 'sort', 'reverse', 'drop', 'set-at',
             'distinct', 'split', 'chars'))

A_T, B_T, K_T, V_T = Con('a'), Con('b'), Con('k'), Con('v')    # type variables of the signatures below, beside T


def data_signature(name, params, result, where=()):
    """The signature of a name of this package with the type variables its parameters name; where: the interfaces they
    need, as :where writes them (IFACE-03). A call is typed like one of list_signature (73-library)."""
    LIST_CALLS[name] = Signature(name, params, {}, result, {v.name: v for p in params for v in type_variables(p)}, list(where))
    library_calls(name)
    TYPERS[name] = typed_data_call


def typed_data_call(node, t):
    """Where an argument is missing, nothing fixes what stands in the result for it: that is no second finding."""
    result = typed_list_call(node, t)
    if len(node.items) <= len(LIST_CALLS[node.items[0].text].positional):
        t.give_up(result)
    return result


def type_variables(typ):
    return [typ] if is_variable(typ) else [v for a in typ.args for v in type_variables(a)]


HOLDS.update({'Map': lambda v: isinstance(v, MapValue), 'Pair': lambda v: isinstance(v, PairValue), CURVE: lambda v: isinstance(v, Curve)})


def data_values(head, node, env, run):
    """The arguments of a call of a name of this package: none of them is Events, for no sentence says what it does with them."""
    return [no_events(v, f'{head} in Zeile {node.line}') for v in library_values(head, node, env, run)]


def as_key(k, keys, node):
    """The key k beside these keys of a map, once it can be one and is of their kind: a value from a port may be
    neither, and the checker does not see it (box signatures in 20-expressions)."""
    if kind(k) in ('Float', 'Bool', 'Unit', 'Events') or keys and kind(k) != kind(keys[0]):
        not_modelled('signatures', f'der Schlüssel {show_value(k)} in Zeile {node.line}')
    return k


def map_value(pairs, node):
    """The map of these pairs (key, value): a dict keeps the first place and the last value of a key (DATA-11)."""
    keys = [k for k, v in pairs]
    return MapValue(tuple({as_key(k, keys, node): v for k, v in pairs}.items()))


def pair_of(a, b):
    return Con('Pair', (a, b))


def map_of(k, v):
    return Con('Map', (k, v))
```

## Paare

![[DATA-01]]

![[DATA-02]]

![[DATA-03]]

## Ein Paar zerlegen

![[DATA-04]]

![[DATA-05]]

![[DATA-06]]

![[NR-120]]

## Was ein Paar kann

![[DATA-07]]

## Maps

![[DATA-08]]

![[DATA-09]]

![[DATA-10]]

![[DATA-11]]

![[DATA-12]]

![[DATA-13]]

![[DATA-14]]

![[DATA-17]]

![[DATA-18]]

![[DATA-41]]

![[DATA-42]]

![[DATA-43]]

![[DATA-44]]

![[DATA-15]]

![[DATA-16]]

![[DATA-19]]

## Listen ordnen

![[DATA-20]]

![[DATA-21]]

![[DATA-22]]

![[DATA-23]]

![[DATA-24]]

![[DATA-25]]

## Der Platz in einer Liste

![[DATA-26]]

![[DATA-27]]

![[DATA-28]]

![[DATA-29]]

![[DATA-30]]

![[DATA-31]]

![[DATA-32]]

## In einer Liste suchen

![[DATA-33]]

![[DATA-34]]

![[DATA-35]]

![[DATA-36]]

## Gleiche Listen

![[DATA-37]]

![[DATA-38]]

## Kurven lesen

![[DATA-39]]

![[DATA-40]]

## Was durch einen Port kommt

Was für Texte gilt, gilt auch hier ([[82-text]]): Hat ein Wert aus einem `port` nicht den Typ, den der Operator nimmt, hält das Modell am Kasten `signatures` in [[20-expressions]] an.

```fuga clean value=20,30
(defisland a :tick 120 :out [(n Int :init 1)] (send 2 -> n))
(or-else (at [10 20 30] (port a n)) 0)
```

```fuga clean open=signatures
(defisland a :tick 120 :out [(n Float :init 1.0)] (send 2.0 -> n))
(at [10 20 30] (port a n) :edge :wrap)
```

```fuga clean open=signatures
(defisland a :tick 120 :out [(n Int :init 1)] (send 2 -> n))
(entries (port a n))
```

```fuga clean open=signatures
(defisland a :tick 120 :out [(n Int :init 1)] (send 2 -> n))
(is-none (port a n))
```

```fuga clean open=signatures
(defisland a :tick 120 :out [(n Int :init 1)] (send 2 -> n))
(points (port a n))
```

```fuga clean open=signatures
(defisland a :tick 120 :out [(n Int :init 1)] (send 2 -> n))
(from-entries [(port a n)])
```

Ein Schlüssel ist er nur, wenn er einer sein kann ([[DATA-08]]) und zu den anderen der Map passt:

```fuga clean value="eins","zwei"
(defisland a :tick 120 :out [(n Int :init 1)] (send 2 -> n))
(or-else (get {1 "eins" 2 "zwei"} (port a n)) "")
```

```fuga clean open=signatures
(defisland a :tick 120 :out [(n Float :init 1.0)] (send 2.0 -> n))
{(port a n) 1}
```

```fuga clean open=signatures
(defisland a :tick 120 :out [(n Float :init 1.0)] (send 2.0 -> n))
(get {1 "eins" 2 "zwei"} (port a n))
```

```fuga clean open=signatures
(defisland a :tick 120 :out [(n String :init "x")] (send "y" -> n))
(remove {1 "eins"} (port a n))
```

```fuga clean open=signatures
(defisland a :tick 120 :out [(n String :init "x")] (send "y" -> n))
(put {1 "eins"} (port a n) "zwei")
```

```fuga clean open=signatures
(defisland a :tick 120 :out [(n Bool :init false)] (send true -> n))
(group-by [1 2] (fn [x] (port a n)))
```

Eine Liste sind Events nicht, auch wenn ein `for-each` über sie geht:

```fuga clean open=signatures
(defisland a :tick 120 :out [(n (Events Int))] (send 2 -> n))
(reverse (port a n))
```

```fuga clean open=signatures
(defisland a :tick 120 :out [(n (Events Int))] (send 2 -> n))
(at (port a n) 0)
```

```fuga clean open=signatures
(defisland a :tick 120 :out [(n (Events Int))] (send 2 -> n))
(pair (port a n) 1)
```

## Kleine Programme

Die kleinen Programme des Treibers bekommen aus diesem Kapitel keinen Baustein: Ihre Ausdrücke sind `Int` und `Bool`, und wie eine Liste an `:key`, `prev` und `for-each` steht, führen sie schon mit den Sammlungen vor ([[64-collections]]).
