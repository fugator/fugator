---
type: rule
id: STORE-07
title: "Was ein Stored hält"
status: decided
decisions:
  - "[[ADR-0074]]"
diagnostic: "E-SPEICHER-01"
---
# STORE-07 Was ein Stored hält

> Ein `Stored` hält jeden Wert, der auf der CPU liegt, außer `Events`; jeden anderen Typ hinter `:type` meldet der Prüfer mit `E-SPEICHER-01`.

Aus F2, Antwort A ([[ADR-0074]], Satz N7). Was den Neustart übersteht, ist, was nach B1 Regel 1 fest ist: Werte auf der CPU. `Events` leben einen Tick (F2 im Dokument des Pakets):

```fuga finding=E-SPEICHER-01@1
(Stored klicks :type (Events Unit) :else [])
0
```

```fuga finding=E-SPEICHER-01@1
(Stored klicks :type (List (Events Unit)) :else [])
0
```

Records und Listen liegen auf der CPU:

```fuga clean value=0
(defrecord Strich (x Float) (y Float))
(Stored striche :type (List Strich) :else [])
(count (stored striche))
```

Was auf der GPU liegt, hält ein `Stored` nicht, auch nicht in einer Liste oder in einem Feld; ebenso `Events` in einem Feld:

```fuga finding=E-SPEICHER-01@1
(Stored bild :type (Texture Color) :else 0)
0
```

```fuga finding=E-SPEICHER-01@1
(Stored formen :type (List (List (Volume Float))) :else [])
0
```

```fuga finding=E-SPEICHER-01@2
(defrecord Takt (klick (Events Unit)))
(Stored takt :type (Option Takt) :else (None))
0
```

Eine Funktion hält keinen Wert der Typen, die sie nimmt und gibt; sie selbst ist dort der Fehler ([[FN-27]]):

```fuga finding=E-FUNKTION-02@2
(defrecord Filter (f (Fn [(Texture Float)] Int)))
(Stored filter :type Filter :else (Filter :f (fn [t] 1)))
0
```

Einen Record, der sich in einer Liste selbst hält, sieht der Prüfer einmal an ([[TYPE-11]]):

```fuga clean value=0
(defrecord Ast (dicke Float) (zweige (List Ast)))
(Stored baum :type (List Ast) :else [])
(count (stored baum))
```

Eine Textur ohne den Typ ihrer Texel und einen Pool kennt `type_from` ([[54-types]]) hinter `:type` nicht; dort hält das Modell an, bevor es `E-SPEICHER-01` melden könnte (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(Stored bild :type Texture :else 0)
0
```

## Modell

Den Befund meldet `declare_stored` ([[STORE-14]]), wo es den Typ liest; diese Regel gibt ihn weiter.

```python
def not_stored(typ, t):
    """What a value of this type holds that no Stored holds: events, or what lies on the GPU; None if there is none."""
    return next((inner for inner in types_held(typ, t) if inner.name == 'Events' or shape(inner)), None)


@rule('STORE-07')
def stored_types(facts):
    return typed_findings(facts, 'E-SPEICHER-01')
```
