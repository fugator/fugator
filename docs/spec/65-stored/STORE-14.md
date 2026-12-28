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

Ebenso im Körper eines Operators, der ihn liest oder schreibt:

```fuga finding=E-TYP-09@2
(Stored n :type Float :else 0.5)
(defop leise [] -> Bool (stored n))
1
```

```fuga finding=E-TYP-09@2
(Stored n :type Float :else 0.5)
(defop leise [] -> Bool (not (stored n)))
1
```

```fuga finding=E-TYP-09@2
(Stored n :type Float :else 0.5)
(defop merken [] -> Unit (Save n true))
1
```

Eine Zahl ohne Punkt ist auch dort ein `Float`, wo `T` einer ist ([[NUM-08]]):

```fuga clean value=0.5,1.0,1.0 effects=1.0->n,1.0->n,1.0->n
(Stored n :type Float :else 0.5)
(defop merken [] -> Unit (Save n 1))
(let [v (stored n)] (merken) v)
```

Ist eine von zwei Deklarationen eines Namens falsch geschrieben, gilt der Name wie ein Loch ([[FIND-12]]), und sein Typ ist kein dritter Fehler:

```fuga finding=E-FORM-03@1,E-NAME-02@2
(Stored n)
(Stored n :type Int :else 0)
(not (stored n))
```

Ebenso, wo zwei gut geschriebene denselben Namen haben ([[STORE-12]], [[TYPE-36]]): Welcher Typ gemeint ist, zeigt erst die Reparatur.

```fuga finding=E-NAME-02@2
(Stored n :type Int :else 0)
(Stored n :type Float :else 0.5)
(+ (stored n) 1.5)
```

```fuga finding=E-NAME-02@2
(Stored n :type Int :else 0)
(Stored n :type Float :else 0.5)
(defop merken [] -> Unit (Save n 1.5))
1
```

Das `:else` steht an seiner eigenen Deklaration und hat deren Typ:

```fuga finding=E-NAME-02@2,E-TYP-09@2
(Stored n :type Int :else 0)
(Stored n :type Float :else true)
(stored n)
```

Der Typ steht auch dort für ein Loch ([[HOLE-02]]) und für die Fälle eines `match` fest ([[MATCH-06]]):

```fuga clean value=1 unfinished=2
(Stored a :type (Option Int) :else (None))
(defop b [] -> Int (match (stored a) ((Some k) k)))
1
```

## Modell

`declare_stored` liest vor dem Rest des Programms den Typ jedes `Stored` aus seinem `:type`; einen Funktionstyp meldet es nach [[STORE-08]], `Events`, was auf der GPU liegt und was ohne eine Datei nichts wert ist nach [[STORE-07]], und an beiden Stellen gilt danach jeder Typ, damit kein zweiter Befund folgt.

```python
def declare_stored(t):
    """The type of each Stored is what its :type says, also for the bodies of the operators."""
    kinds, before = t.facts.notes.setdefault('stored-types', {}), set()
    for node in t.facts.notes.get('stored-written', []):
        if node.path in t.facts.notes.get('apart', {}) or stored_name(node) in before:
            kinds[stored_name(node)] = ANY               # whatever its name means is like a hole (FIND-12, TYPE-36)
        before.add(stored_name(node))
    for node in t.facts.notes.get('stored', []):
        pairs, name = read_parts(node, 1)[1], node.items[1].text
        written = option(pairs, ':type')
        typ = ANY if written is None else type_from(written, t)
        if has_function(typ):
            t.report('E-FUNKTION-02', node.line, f'der Typ des Stored {name} ist ein Funktionstyp')
            typ = ANY
        elif not_stored(typ, t):
            t.report('E-SPEICHER-01', node.line, f'{show_type(not_stored(typ, t))} hält ein Stored nicht: nur Werte auf der CPU, keine Events und nichts, was ohne eine Datei nichts wert ist')
            typ = ANY
        kinds.setdefault(name, typ)
        kinds[node.path] = typ                            # its own, also where another has its name (STORE-12)


def type_otherwise(t):
    """The :else of each Stored has its type."""
    for node in t.facts.notes.get('stored', []):
        otherwise = option(read_parts(node, 1)[1], ':else')
        if otherwise is not None:
            t.expect(t.facts.notes['stored-types'][node.path], type_of(otherwise, t), otherwise, f':else des Stored {stored_name(node)}')


DECLARE.append(declare_stored)
DEFINE.append(type_otherwise)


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
