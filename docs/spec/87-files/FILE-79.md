---
type: rule
id: FILE-79
title: "Eine zweite Spalte `time`"
status: decided
decisions:
  - "[[ADR-0133]]"
diagnostic: E-DATEI-01
---
# FILE-79 Eine zweite Spalte `time`

> Heißt ein Feld von `R` `time` und ist es kein `WallTime`, ist das an einem `CsvLog` ohne `:time false` `E-DATEI-01`.

Satz N79 zu F7 ([[ADR-0133]]). Zwei Spalten hießen gleich:

```fuga finding=E-DATEI-01@2
(defrecord Lauf (time Float))
(CsvLog log :file "lauf.csv" :type Lauf)
(send (Lauf :time 1.5) -> log)
```

```fuga clean value=true
(defrecord Lauf (time Float))
(CsvLog log :file "lauf.csv" :type Lauf :time false)
(ok? log)
```

Beim Lesen zählt nicht, ob ein Name groß oder klein geschrieben ist ([[FILE-55]]), also auch hier nicht:

```fuga finding=E-DATEI-01@2
(defrecord Lauf (Time Float))
(CsvLog log :file "lauf.csv" :type Lauf)
(send (Lauf :Time 1.5) -> log)
```

Ein `WallTime` darf so heißen, und jedes andere Feld heißt anders:

```fuga clean value=true
(defrecord Lauf (time WallTime) (zeit Float))
(CsvLog log :file "lauf.csv" :type Lauf)
(ok? log)
```

Steht hinter `:time` noch ein Loch, ist offen, ob es die Spalte gibt ([[20-expressions]], Kasten `holes`):

```fuga open=holes unfinished=2
(defrecord Lauf (time Float))
(CsvLog log :file "lauf.csv" :type Lauf :time _)
(ok? log)
```

## Modell

```python
@rule('FILE-79')
def second_time(facts):
    for tree in declared(facts, 'CsvLog'):
        for name in type_of_log(tree):
            fields = defined_in(facts).records.get(name, (None, []))[1]
            if any(f.text.lower() == 'time' and text_of(typ) != 'WallTime' for f, typ, options in fields) and not any(says(tree, ':time', v) for v in ('false', '_')):
                yield Finding('E-DATEI-01', tree.line, f'{given_name(tree)} schreibt selbst eine Spalte time, und {name} hat ein Feld time; :time false lässt die Spalte weg')
```
