---
type: rule
id: REC-07
title: "Records nach Feldnamen, vollständig"
status: decided
source: "kern 10.2 Nr. 7 (K1)"
diagnostic: E-TYP-04
decisions:
  - "[[ADR-0063]]"
---
# REC-07 Records nach Feldnamen, vollständig

> Records werden nach Feldnamen gebaut, vollständig (E17).

Z1.23 ([[ADR-0063]]), der zweite Satz von K1 Regel 7. Ein Konstruktor, der ein Feld nicht nennt, ist `E-TYP-04`, wie in der Probe (F44):

```fuga finding=E-TYP-04@2
(defrecord Dot (id Int) (x Float))
(let [d (Dot :id 1)]
  d.x)
```

Ebenso ein Konstruktor nach Position: Ein Record des Programms wird nach Feldnamen gebaut. Ob ein Record führende positionelle Felder erklären darf, wie es die Deklarationen der Bibliothek tun, entscheidet nach dem fünften Satz von K1 Regel 7 NK:

```fuga finding=E-TYP-04@2
(defrecord Dot (id Int) (x Float))
(let [d (Dot 1 0.5)]
  d.x)
```

Steht ein Wert vor dem ersten Feldnamen, gehört er zu keinem Feld; was in ihm offen ist, fragt der Prüfer dann nicht weiter, und `[]`, dessen Element nichts festlegt, bekommt keinen zweiten Befund:

```fuga finding=E-TYP-04@2
(defrecord Dot (id Int) (x Float))
(let [d (Dot [] :id 1 :x 0.5)]
  d.x)
```

Einen Fehler in einem solchen Wert findet er trotzdem ([[FIND-09]]):

```fuga finding=E-TYP-04@2,E-TYP-09@2
(defrecord Dot (id Int) (x Float))
(let [d (Dot (= 1 true) :id 1 :x 0.5)]
  d.x)
```

Vollständig, in beliebiger Reihenfolge, ist der Wert 0.5:

```fuga clean value=0.5
(defrecord Dot (id Int) (x Float))
(let [d (Dot :x 0.5 :id 1)]
  d.x)
```

Was ein Record sonst falsch nennt, meldet der Prüfer mit demselben Code: ein Feld, das er nicht hat, ein Feld zweimal ([[REC-01]]), ein Feld mit `:else`, das fehlt ([[REC-02]]), und dasselbe an `with` ([[REC-10]]).

## Modell

```python
@rule('REC-07')
def built_by_field_names(facts):
    """A record is built by field names, every field once (REC-01, REC-02, REC-07, REC-10)."""
    return typed_findings(facts, 'E-TYP-04')
```
