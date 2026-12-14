---
type: rule
id: IFACE-01
title: "Wer `=` von selbst hat"
status: proposed
diagnostic: E-TYP-12
decisions:
  - "[[ADR-0036]]"
---
# IFACE-01 Wer `=` von selbst hat

> Zahlen, `Bool`, `String`, `Keyword`, `Id` und Enums vergleichen von selbst; ein Record erst nach `(derive Eq …)`.

Aus F3, Antwort A ([[ADR-0036]]). `=` zwischen zwei Werten eines Typs ohne `=` ist `E-TYP-12` ([[ADR-0063]]). Zwei Zahlen vergleichen von selbst:

```fuga clean value=true
(= 1 1)
```

Zwei `Bool` ebenso, und der Wert ist `false`:

```fuga clean value=false
(= true false)
```

Strings und Keywords ebenso; beide Werte sind `true`:

```fuga clean value=true
(= "a" "a")
```

```fuga clean value=true
(= :a :a)
```

Eine `Id` hat kein Literal; sie kommt etwa aus `id-of`, ist nach `kern.md` 4.6 Nr. 1 "vergleichbar, als Schlüssel erlaubt" und hängt nur an den Argumenten (Nr. 2). Der Wert ist `true`; `id-of` gehört der Bibliothek, und dort hält das Modell an:

```fuga clean open=library
(= (id-of 1) (id-of 1))
```

Ein Enum vergleicht von selbst, wenn jeder Payload `=` hat ([[IFACE-08]]); der Wert ist `true`:

```fuga clean value=true
(defenum Modus (Ruhe) (Wild))
(= (Ruhe) (Ruhe))
```

Zwei Records vergleicht `=` erst nach `(derive Eq Dot)`; ohne ist es ein Fehler:

```fuga finding=E-TYP-12@2
(defrecord Dot (id Int) (x Float))
(= (Dot :id 1 :x 0.5) (Dot :id 1 :x 0.5))
```

Mit `derive` ist der Wert `true` ([[IFACE-14]]):

```fuga clean value=true
(defrecord Dot (id Int) (x Float))
(derive Eq Dot)
(= (Dot :id 1 :x 0.5) (Dot :id 1 :x 0.5))
```

Funktionen lassen sich nicht vergleichen; das ist `E-FUNKTION-04` ([[FN-27]]).

## Modell

Ob ein Typ `=` hat, sagt `has_equality` in [[54-types]], für Enums `enum_equality` in [[56-records]] und für Records `record_equality` in [[59-interfaces]]. Der Prüfer der Typen findet den Fehler an `=`, an einem `derive` ([[IFACE-14]]) und an einem Aufruf ohne Instanz ([[IFACE-11]]); die Regel gibt alle Befunde mit diesem Code.

```python
@rule('IFACE-01')
def without_equality(facts):
    return typed_findings(facts, 'E-TYP-12')
```
