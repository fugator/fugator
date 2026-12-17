---
type: rule
id: TYPE-13
title: "Nichts legt den Typ fest"
status: decided
diagnostic: E-TYP-01
decisions:
  - "[[ADR-0063]]"
---
# TYPE-13 Nichts legt den Typ fest

> Legt nichts fest, welchen Typ ein Wert hat, ist das `E-TYP-01`, außer bei einem Loch und bei einem `fn`, den niemand benutzt.

N1 zu F1, Antwort A ([[ADR-0063]]); sie beantwortet [[NR-39]]. Eine leere Liste ohne Typ hat keinen Elementtyp, und nichts legt ihn hier fest:

```fuga finding=E-TYP-01@1
(count (list))
```

Auch ein Name, den niemand benutzt, braucht einen Typ für seinen Wert:

```fuga finding=E-TYP-01@1
(let [xs (list)]
  2)
```

Legt der Gebrauch eines `fn` einen Parameter nicht fest, legt auch nichts den Typ des Arguments fest, und der Satz trifft das Argument:

```fuga finding=E-TYP-01@2
(let [f (fn [x] 1)]
  (f (list)))
```

Ein `fn`, den niemand benutzt, ist kein Fehler, auch wenn nichts seine Parameter festlegt ([[FN-08]]):

```fuga clean value=2
(let [f (fn [x] x)]
  2)
```

Mit dem Typ ist die Liste bestimmt:

```fuga clean value=0
(count (list Int))
```

## Modell

```python
@rule('TYPE-13')
def nothing_fixes_the_type(facts):
    return typed_findings(facts, 'E-TYP-01')
```
