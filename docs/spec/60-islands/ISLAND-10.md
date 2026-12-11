---
type: rule
id: ISLAND-10
title: "Was hinter :tick steht"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: E-FORM-03
implementation: "der Scanner von `defisland` in [[60-islands]] legt mit `head_fault` ([[ISLAND-14]]) einen falsch geschriebenen Kopf zu den Formen, die [[FORM-01]] mit `E-FORM-03` meldet"
---
# ISLAND-10 Was hinter `:tick` steht

> Hinter `:tick` steht eine positive ganze Zahl, `:display` oder `(block n :of f)` mit positiven ganzen Zahlen n und f.

Aus F1 ([[ADR-0056]]), Satz N2, mit F1 Folge 1: Hinter `:tick` steht kein Ausdruck, denn kern 3 Nr. 9 sagt von dem, was beim Übersetzen feststeht: "eine Rastergröße ja, ein Typ oder ein Takt nein". Keine Kommazahl ist eine Lesart: `kern.md` 2 Nr. 8 zeigt nur ganze Zahlen. Eine Zahl ist ein Takt auf dem Raster der Show-Zeit ([[ISLAND-01]]), `:display` der Bildtakt ([[ISLAND-20]], [[ISLAND-23]]), `(block n :of f)` eine Island im Block-Takt ([[ISLAND-21]]). Was anders dahinter steht, meldet der Prüfer mit `E-FORM-03` ([[ISLAND-14]]).

```fuga finding=E-FORM-03@1
(defisland a :tick 29.97 :out [(n Int :init 0)] (send 1 -> n))
```

```fuga finding=E-FORM-03@1
(defisland a :tick (* 2 60) :out [(n Int :init 0)] (send 1 -> n))
```

```fuga finding=E-FORM-03@1
(defisland a :tick 0 :out [(n Int :init 0)] (send 1 -> n))
```

Die kleinste ist 1. Eine Periode von einer Sekunde liegt über `:max-dt`, und dazu gibt der Prüfer einen Hinweis ([[ISLAND-31]]):

```fuga finding=W-HINWEIS-09@1
(defisland a :tick 1 1)
```

Im Bildtakt rechnet eine Island im Modell wie `main` mit festem Takt 60 ([[ISLAND-23]]); `main` liest ihre Nachricht aus Tick 0 in seinem Tick 1, die aus Tick 1 in Tick 2:

```fuga clean value=0,1,1
(defisland a :tick :display :out [(n Int :init 0)] (send 1 -> n))
(port a n)
```

Im Block-Takt `(block 512 :of 48000)` liegen die Ticks 10,667 ms auseinander ([[ISLAND-21]]):

```fuga clean value=0,1,1
(defisland a :tick (block 512 :of 48000) :out [(n Int :init 0)] (send 1 -> n))
(port a n)
```

```fuga finding=E-FORM-03@1
(defisland a :tick (block 512 :of 0) :out [(n Int :init 0)] (send 1 -> n))
```

## Modell

```python
def positive(node):
    """A whole number above 0, written as a literal."""
    return is_number(node) and '.' not in node.text and integer(node.text) > 0


def clock_written(node):
    """What stands after :tick: ('raster', f), ('display',) or ('block', n, f); None if it is none of them."""
    if positive(node):
        return 'raster', integer(node.text)
    if is_keyword(node) and node.text == ':display':
        return ('display',)
    if (is_call(node) and node.items[0].text == 'block' and len(node.items) == 4 and positive(node.items[1])
            and is_keyword(node.items[2]) and node.items[2].text == ':of' and positive(node.items[3])):
        return 'block', integer(node.items[1].text), integer(node.items[3].text)
    return None
```
