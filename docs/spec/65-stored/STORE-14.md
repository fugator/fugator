---
type: rule
id: STORE-14
title: "Der Typ T"
status: decided
decisions:
  - "[[ADR-0074]]"
---
# STORE-14 Der Typ T

> `(stored x)` hat den Typ T, und `wert` hat in `(Save x wert)` und hinter `:else` den Typ T.

Aus Z1 ([[ADR-0074]], Satz N14). Die Befunde gibt der Prüfer wie jeden anderen Fehler im Typ ([[54-types]]):

```fuga finding=E-TYP-09@3
(Stored n :type Int :else 0)
(let [a 1]
  (Save n 1.5)
  a)
```

```fuga finding=E-TYP-09@1
(Stored n :type Int :else 0.5)
0
```

```fuga finding=E-TYP-09@2
(Stored n :type Int :else 0)
(+ (stored n) 1.5)
```

```fuga clean value=1.5
(Stored f :type Float :else 0.5)
(+ (stored f) 1.0)
```

Das gilt auch in einem Operator, für das Ergebnis, für ein Loch ([[HOLE-02]]) und für die Fälle eines `match` ([[MATCH-06]]):

```fuga finding=E-TYP-09@2
(Stored a :type Int :else 1)
(defop b [] -> Bool (stored a))
1
```

```fuga clean value=1 unfinished=2
(Stored a :type (Option Int) :else (None))
(defop b [] -> Int (match (stored a) ((Some k) k)))
1
```

## Modell

`declare_stored` liest vor dem Rest des Programms den Typ jedes `Stored` aus seinem `:type`; einen Funktionstyp meldet es nach [[STORE-08]], `Events` und was auf der GPU liegt nach [[STORE-07]], und an beiden Stellen gilt danach jeder Typ, damit kein zweiter Befund folgt.

```python
def declare_stored(t):
    """The type of each Stored, for every body that reads it."""
    kinds = t.facts.notes.setdefault('stored-types', {})
    for node in t.facts.notes.get('stored-written', []):
        if node.path in t.facts.notes.get('apart', {}):
            kinds[stored_name(node)] = ANY               # whatever its name means is like a hole (FIND-12)
    for node in t.facts.notes.get('stored', []):
        kinds.setdefault(node.items[1].text, type_said(node, t))


def type_said(node, t):
    """The type of a Stored is what its :type says; any type where that is one no Stored has."""
    name, written = node.items[1].text, option(read_parts(node, 1)[1], ':type')
    typ = ANY if written is None else type_from(written, t)
    if has_function(typ):
        t.report('E-FUNKTION-02', node.line, f'der Typ des Stored {name} ist ein Funktionstyp')
    elif not_stored(typ, t):
        t.report('E-SPEICHER-01', node.line, f'ein Stored hält nur Werte auf der CPU und keine Events, nicht {show_type(not_stored(typ, t))}')
    else:
        return typ
    return ANY


def type_first_contents(t):
    """The :else of a Stored has its type."""
    for node in t.facts.notes.get('stored', []):
        otherwise = option(read_parts(node, 1)[1], ':else')
        if otherwise is not None:
            t.expect(type_said(node, t), type_of(otherwise, t), otherwise, f':else des Stored {node.items[1].text}')


DECLARE.append(declare_stored)
DEFINE.append(type_first_contents)


@typer('stored')
def type_stored(node, t):
    return t.facts.notes.get('stored-types', {}).get(text_of(node.items[1]), ANY)
```

Zur Laufzeit hat ein Inhalt den Typ, den sein `Stored` hatte, als er gespeichert wurde (`saved` in [[STORE-01]]). Hat das `Stored` jetzt einen anderen, nach einem Neustart oder Swap oder über `:was` ([[STORE-18]]), sagt E17, was gilt, und das Modell hält an (Kasten `shapes` in [[69-swap]]). Nennt der Typ einen Record oder ein Enum des Programms, gehört dessen Definition dazu, wie bei einer Zelle ([[SWAP-11]]):

```python
def type_text(trees, name):
    """The type of a Stored as its :type writes it."""
    return text_of(option(read_parts(declarations(trees)[name], 1)[1], ':type'))


def saved_type(trees, name):
    """What a content keeps of the type of its Stored: its text and the definitions it names (named_definitions)."""
    return type_text(trees, name), tuple(sorted(named_definitions(trees, type_text(trees, name)).items()))


def typed(trees, name, held):
    """A content (type, value) as the Stored gives it now; where it was saved under another type, E17 decides."""
    if held[0] != saved_type(trees, name):
        raise Unspecified('shapes', f'im Stored {name} liegt ein Wert, der nicht unter dem Typ {type_text(trees, name)}, wie das Programm ihn jetzt schreibt, gespeichert wurde')
    return held[1]


def named_definitions(trees, typ):
    """The text of each definition of a record or an enum of the program that a type names, also of those their fields
    and cases name."""
    defined = {text_of(t.items[1]): t for t in trees if is_call(t) and t.items[0].text in ('defrecord', 'defenum')}
    found, names = {}, words_in(typ or '')
    while names:
        name = names.pop()
        if name in defined and name not in found:
            found[name] = text_of(defined[name])
            names += words_in(found[name])
    return found


def words_in(text):
    return text.replace('(', ' ').replace(')', ' ').replace('[', ' ').replace(']', ' ').split()
```

```fuga clean open=shapes ticks=3
(Stored n :type Int :else 0)
(let [v (stored n)]
  (Save n 5)
  v)
;; === restart 1
(Stored n :type Float :else 0.0)
(stored n)
```

```fuga clean open=shapes ticks=3
(Stored a :type Int :else 0)
(let [v (stored a)]
  (Save a 7)
  v)
;; === restart 1
(Stored b :type Float :else 0.0 :was [a])
(stored b)
```

Ebenso, wo der Record, den der Typ nennt, nach dem Neustart ein Feld mehr hat:

```fuga clean open=shapes ticks=3
(defrecord Lauf (t Float))
(Stored s :type Lauf :else (Lauf :t 0.0))
(let [v (stored s)]
  (Save s (Lauf :t 5.0))
  v.t)
;; === restart 1
(defrecord Lauf (t Float) (nr Int))
(Stored s :type Lauf :else (Lauf :t 0.0 :nr 0))
(let [v (stored s)]
  v.nr)
```

Derselbe Typ, anders geschrieben, ist derselbe:

```fuga clean value=[0],[5]
(Stored n :type (List  Int) :else [0])
(let [v (stored n)]
  (Save n [5])
  v)
;; === restart 1
(Stored n :type (List Int) :else [0])
(stored n)
```
