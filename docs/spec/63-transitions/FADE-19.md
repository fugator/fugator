---
type: rule
id: FADE-19
title: "Die Bibliothek hat `Lerp` für `Float`"
status: decided
decisions:
  - "[[ADR-0070]]"
---
# FADE-19 Die Bibliothek hat `Lerp` für `Float`

> Die Bibliothek hat das Interface `Lerp` aus kern 2 Nr. 6 mit einer Instanz für `Float`.

Die Antwort A auf Karte 2 ([[ADR-0070]], F2). kern 2 Nr. 6 schreibt die Instanz hin, ohne ihren Körper: „`(instance Lerp Float (lerp [a b w] …))`“; den Körper sagt [[FADE-18]]. Für `Float` gibt es also ein Mittel:

```fuga clean value=1.0,1.0,2.0,2.0
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (xfade l ((Hell) 1.0) ((Dunkel) 2.0)))
```

Für `Int` hat die Bibliothek keine Instanz, und der Aufruf von `lerp` ist `E-TYP-12` ([[IFACE-03]]):

```fuga finding=E-TYP-12@1
(lerp 1 2 0.5)
```

Ein Typparameter eines `defop` braucht dafür `(Lerp t)` in `:where` ([[IFACE-03]]):

```fuga clean value=1.5
(defop mische [(a t) (b t) (w Float)] -> t :where [(Lerp t)] (lerp a b w))
(mische 1.0 2.0 0.5)
```

```fuga finding=E-TYP-13@1
(defop mische [(a t) (b t) (w Float)] -> t (lerp a b w))
(mische 1.0 2.0 0.5)
```

Instanzen für Vektoren und `Color` bringt [[LIB-40]], für Records und `derive Lerp` die Bibliothek (NM); eine Instanz, die ein Programm selbst für `Lerp` schreibt, kennt das Modell nicht (Kasten `library`), und dort hält es an:

```fuga clean open=library
(defrecord Punkt (x Float))
(instance Lerp Punkt (lerp [a b w] a))
(lerp (Punkt :x 1.0) (Punkt :x 2.0) 0.5)
```

## Modell

```python
LIBRARY_INSTANCES.append(('Lerp', 'Float'))
```
