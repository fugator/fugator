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

## Modell

`declare_stored` liest vor dem Rest des Programms den Typ jedes `Stored` aus seinem `:type`; einen Funktionstyp meldet es nach [[STORE-08]], `Events` nach [[STORE-07]], und an beiden Stellen gilt danach jeder Typ, damit kein zweiter Befund folgt.

```python
def declare_stored(t):
    """The type of each Stored is what its :type says; its :else has that type."""
    kinds = t.facts.notes.setdefault('stored-types', {})
    for node in t.facts.notes.get('stored-written', []):
        if node.path in t.facts.notes.get('apart', {}):
            kinds[stored_name(node)] = ANY               # whatever its name means is like a hole (FIND-12)
    for node in t.facts.notes.get('stored', []):
        pairs, name = read_parts(node, 1)[1], node.items[1].text
        written = option(pairs, ':type')
        typ = ANY if written is None else type_from(written, t)
        if has_function(typ):
            t.report('E-FUNKTION-02', node.line, f'der Typ des Stored {name} ist ein Funktionstyp')
            typ = ANY
        elif has_events(typ):
            t.report('E-SPEICHER-01', node.line, f'ein Stored hält keine Events: {text_of(written)}')
            typ = ANY
        kinds.setdefault(name, typ)
        otherwise = option(pairs, ':else')
        if otherwise is not None:
            t.expect(typ, type_of(otherwise, t), otherwise, f':else des Stored {name}')


DEFINE.append(declare_stored)


@typer('stored')
def type_stored(node, t):
    return t.facts.notes.get('stored-types', {}).get(text_of(node.items[1]), ANY)
```

Zur Laufzeit hat ein Inhalt den Typ, den sein `Stored` hatte, als er gespeichert wurde (`saved` in [[STORE-01]]). Hat das `Stored` jetzt einen anderen, nach einem Neustart oder Swap oder über `:was` ([[STORE-18]]), sagt E17, was gilt, und das Modell hält an (Kasten `shapes` in [[69-swap]]):

```python
def type_text(trees, name):
    """The type of a Stored as its :type writes it."""
    return text_of(option(read_parts(declarations(trees)[name], 1)[1], ':type'))


def typed(trees, name, held):
    """A content (type, value) as the Stored gives it now; where it was saved under another type, E17 decides."""
    if held[0] != type_text(trees, name):
        raise Unspecified('shapes', f'im Stored {name} liegt ein Wert, der nicht unter dem Typ {type_text(trees, name)} gespeichert wurde')
    return held[1]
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
