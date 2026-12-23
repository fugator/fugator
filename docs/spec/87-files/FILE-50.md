---
type: rule
id: FILE-50
title: "Die Endung"
status: decided
decisions:
  - "[[ADR-0133]]"
diagnostic: E-DATEI-01
---
# FILE-50 Die Endung

> Sonst liest der Host eine Datei mit der Endung `.json` als JSON und eine mit `.csv` als Tabelle; eine andere Endung ist `E-DATEI-01`.

Satz N50 zu P13 ([[ADR-0133]]). Zu P13.

```fuga finding=E-DATEI-01@1
(File a :file "a.xml" :type (List Int) :else (list Int) :watch true)
(file a)
```

```fuga clean value=1
(File a :file "a.json" :type Int :else 1 :watch true)
(file a)
```

Eine Endung zählt, wie sie dasteht ([[FILE-75]]), und ein `String` braucht keine:

```fuga finding=E-DATEI-01@1
(File a :file "a.JSON" :type Int :else 1 :watch true)
(file a)
```

```fuga clean value=""
(File a :file "LIESMICH" :type String :else "" :watch true)
(file a)
```

```pycon
>>> read_file('a.json', ' 7 ', 'Int')
'7'
>>> read_file('a.csv', 'n\n7', '(List N)', '(defrecord N (n Int))')
'[(N :n 7)]'
```

## Modell

```python
@rule('FILE-50')
def ending_of_a_file(facts):
    for tree, path, typ in file_types(facts):
        if text_of(typ) != 'String' and not path.endswith(('.json', '.csv')):
            yield Finding('E-DATEI-01', tree.line, f'ein {text_of(typ)} kommt aus einer Datei mit der Endung .json oder .csv, nicht aus {path}')
```
