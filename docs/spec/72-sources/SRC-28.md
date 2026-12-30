---
type: rule
id: SRC-28
title: "Eine Zahl ohne Punkt am Fader"
status: proposed
decisions:
  - "[[ADR-0146]]"
implementation: "`float_at` hier, `begin_script` in [[72-sources]] fragt danach"
---
# SRC-28 Eine Zahl ohne Punkt am Fader

> Ein Zahlliteral ohne Punkt, auf das jemand den Fader eines Controls vom Typ `Float` stellt, ist ein `Float`.

Johannes' Antwort vom 23.12.2026 ([[ADR-0146]]). Der `:default` macht `bpm` zu einem `Float` ([[SRC-25]]), und wer am Pult oder im Drehbuch `90` schreibt, stellt 90.0 ein, wie `(send 1 -> n)` an einem Port vom Typ `Float` 1.0 sendet ([[PORT-43]]):

```fuga clean value=120.0,120.0,90.0,90.0
(Control bpm :default 120.0)
(control bpm)
;; @ 2 bpm 90
```

```fuga clean value=0.5,-2.0
(Control c :default 0.5)
(control c)
;; @ 1 c -2
```

Es zählt der Typ des Controls, nicht wie sein `:default` geschrieben ist; hier machen ihn die Grenzen zu einem `Float` ([[SRC-10]]), und sie gelten für die 200 wie für jeden Wert ([[SRC-11]]):

```fuga clean value=120.0,75.0,180.0
(Control bpm :default 120 :range [60.0 180.0])
(control bpm)
;; @ 1 bpm 75
;; @ 2 bpm 200
```

An einem Control vom Typ `Int` bleibt sie ein `Int`:

```fuga clean value=3,5
(Control stufe :default 3)
(control stufe)
;; @ 1 stufe 5
```

Als `Float` steht sie für ihren gerundeten Wert ([[NUM-10]]), und es gibt sie auch, wo ein `Int` zu groß wäre ([[NUM-12]]):

```fuga clean value=0.0,16777216.0,3000000000.0
(Control c :default 0.0)
(control c)
;; @ 1 c 16777217
;; @ 2 c 3000000000
```

Mit `faders=` stellt ein Beispiel den Fader wie mit einer Zeile des Drehbuchs:

```pycon
>>> island_values('(Control c :default 0.5)\n(control c)', 'main', 2, faders={'c': {1: 1}})
[0.5, 1.0]
```

Der Satz spricht von einer Zahl, die jemand hinschreibt. Was an einem Control sonst nicht zu seinem Typ passt, sagt er nicht, und dort hält das Modell weiter an: eine gerechnete Zahl und eine in einer Liste, die an einem Port `Float` wären ([[PORT-43]]), und eine mit Punkt an einem `Int`:

```fuga clean open=signatures
(Control bpm :default 120.0)
(control bpm)
;; @ 1 bpm (+ 70 5)
```

```fuga clean open=signatures
(Control stufe :default 3)
(control stufe)
;; @ 1 stufe 1.5
```

```fuga clean open=signatures
(Control farbe :default [0.5 0.5])
(sum (control farbe))
;; @ 1 farbe [1 0]
```

Ebenso ein Fall eines anderen Enums, auch in einem Programm aus mehreren Modulen ([[MOD-13]]):

```fuga clean open=signatures
(defenum A (An) (Aus))
(defenum B (Zu))
(Control k :default (An))
(control k)
;; @ 1 k (Zu)
```

```fuga clean open=signatures
(module haupt)
(use c :as x)
(defenum A (An) (Aus))
(Control k :default (An))
(control k)
;; @ 1 k (x/Zu)
;; ---
(module c)
(defenum B (Zu))
```

Ein Fall desselben Enums passt:

```fuga clean value=(An),(Aus)
(module haupt)
(use c :as x)
(Control k :default (x/An))
(control k)
;; @ 1 k (x/Aus)
;; ---
(module c)
(defenum A (An) (Aus))
```

An einem Control ohne `:default` geben ihm seine Leser den Typ ([[SRC-29]]), und dann gilt dasselbe:

```fuga clean value=120.0,90.0
(Control bpm)
(control bpm :init 120.0)
;; @ 1 bpm 90
```

```fuga clean value=3,5
(Control stufe)
(control stufe :init 3)
;; @ 1 stufe 5
```

## Modell

```python
def float_at(islands, name, written):
    """Is this a literal without a point, for the fader of a Control of type Float?"""
    typed = [option(read_parts(n, 1)[1], ':default') or n for n in islands.controls if n.items[1].text == name]
    return (is_number(written) and '.' not in written.text
            and any(types_of(islands.trees).get(n.path) == 'Float' for n in typed))
```
