---
type: rule
id: FILE-41
title: "Was `file` liest"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-41 Was `file` liest

> `(File x :file pfad :type T :else wert)` ist eine Quelle, deren Wert der Inhalt einer Datei ist, gelesen mit `(file x)`.

Satz N41 zu W1 ([[ADR-0133]]). Der Typ von `(file x)` ist der hinter `:type`; `:else` hat ihn auch.

```fuga clean value=["Führung"]
(defrecord Termin (um TimeOfDay) (was String) (ort (Option String)))
(File termine :file "termine.csv" :type (List Termin) :else (list Termin) :watch true)
(for-each [t (file termine)] t.was)
;; @ 0 termine [(Termin :um 18:00 :was "Führung" :ort (None))]
```

```fuga clean value=0.5
(File hell :file "hell.json" :type Float :else 0.5 :watch true)
(file hell)
```

```fuga finding=E-TYP-09@2
(File hell :file "hell.json" :type Float :else 0.5 :watch true)
(chars (file hell))
```

```fuga finding=E-TYP-09@1
(File hell :file "hell.json" :type Float :else "hell" :watch true)
(file hell)
```

Hinter `:else` wird dieser Typ erwartet, wie an einem `Stored` ([[STORE-14]]); eine Zahl ohne Punkt ist dort ein `Float`, wo er einer ist ([[NUM-08]]):

```fuga clean value=2.0
(File hell :file "hell.json" :type Float :else 1 :watch true)
(* (file hell) 2)
```

Auch eine `Map` kann es sein, und was das Drehbuch in die Datei schreibt, hat ihren Typ:

```fuga clean value=0,0,2
(File a :file "a.json" :type (Map String Int) :else {} :watch true)
(or-else (get (file a) "nacht") 0)
;; @ 2 a {"nacht" 2}
```

```fuga open=signatures
(File a :file "a.json" :type (Map String Int) :else {} :watch true)
(or-else (get (file a) "nacht") 0)
;; @ 2 a {"nacht" 2.5}
```

Der Name allein liest nichts (W2):

```fuga clean open=library
(File hell :file "hell.json" :type Float :else 0.5 :watch true)
hell
```

Mit einer Zeit dahinter kennt das Modell `file` nicht (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
(File hell :file "hell.json" :type Float :else 0.5 :watch true)
(file hell (seconds 1.0))
```

Ist der Typ noch ein Loch, sagt nichts, welchen das `:else` hat, und das ist kein Fehler ([[20-expressions]], Kasten `holes`):

```fuga open=holes unfinished=1
(File a :file "a.json" :type (List _) :else [] :watch true)
(count (file a))
```

Ohne `:type` prüft der Prüfer das `:else` trotzdem:

```fuga finding=E-FORM-03@1,E-TYP-09@2,W-HINWEIS-25@1
(File a :file "a.json" :else
  (+ 1 true))
1
```

Heißen zwei gleich, gilt an jedem `:else` der Typ seines eigenen `File`; der eine Fehler ist der Name:

```fuga finding=E-NAME-02@2
(File a :file "a.json" :type Int :else 1 :watch true)
(File a :file "b.json" :type String :else "b" :watch true)
```

## Modell

```python
def content_entry(name, facts):
    return typed_as_a_file(heads_in(facts).outside.get((name, CONTENT)), facts)


def typed_as_a_file(entry, facts):
    """The entry of what a File gives; None where its :type or its :else is missing or no file gives the type."""
    return None if entry is None or in_a_file(entry.type, defined_in(facts)) is False and not with_hole(entry.type) else entry


def type_file(node, t):
    entry = content_entry(node.items[1].text, t.facts)
    return ANY if entry is None else port_type(entry, t)


def types_of_files(t):
    """The :else of a File has the type behind its :type."""
    for tree in declared(t.facts, 'File'):
        entry, otherwise = typed_as_a_file(content_of_a_file(tree).get(CONTENT), t.facts), option(read_parts(tree, 1)[1], ':else')
        if entry is not None:
            init_type(port_type(entry, t), otherwise, f':else von {given_name(tree)}', t)
        elif otherwise is not None:
            type_of(otherwise, t)


DEFINE.append(types_of_files)
TYPERS['file'] = typed_read(type_file)


@form('file')
def eval_file(node, env, run):
    return last_read(run.island, node.items[1].text)
```
