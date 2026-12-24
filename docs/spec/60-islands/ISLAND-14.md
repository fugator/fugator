---
type: rule
id: ISLAND-14
title: "Ein falscher Kopf"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: E-FORM-03
implementation: "der Scanner von `defisland` in [[60-islands]] legt mit `head_fault` ([[ISLAND-14]]) einen falsch geschriebenen Kopf zu den Formen, die [[FORM-01]] mit `E-FORM-03` meldet"
---
# ISLAND-14 Ein falscher Kopf

> Ein anderes Schlüsselwort, ein Schlüsselwort zum zweiten Mal und ein fehlendes `:tick` meldet der Prüfer mit `E-FORM-03`.

Aus F1 ([[ADR-0056]]), Satz N7. Der Code ist der aus [[FORM-01]]: "Jede Kernform hat genau die Schreibweise, die ihr Kapitel nennt; alles andere ist ein Fehler." Was die Schreibweise ist, sagen [[ISLAND-09]] bis [[ISLAND-13]] und [[PORT-01]].

```fuga finding=E-FORM-03@1
(defisland a :tick 120 :farbe 3 :out [(n Int :init 0)] (send 1 -> n))
```

```fuga finding=E-FORM-03@1
(defisland a :tick 120 :tick 60 :out [(n Int :init 0)] (send 1 -> n))
```

```fuga finding=E-FORM-03@1
(defisland a :out [(n Int :init 0)] (send 1 -> n))
```

Jedes Schlüsselwort einmal, `:tick` dabei, und `:replicate :exact` gehört zum Kopf ([[ISLAND-13]]):

```fuga clean value=0,1,1
(defisland a :tick 120 :replicate :exact :out [(n Int :init 0)] (send 1 -> n))
(port a n)
```

## Modell

Der Prüfer legt einen falsch geschriebenen Kopf zu den Formen, die [[FORM-01]] meldet, und liest von der Island nichts weiter.

```python
ISLAND_WORDS = (':tick', ':block', ':in', ':out', ':replicate', ':max-dt', ':on-overrun', ':max-catchup', ':nan-guard',
                ':resume', ':phase', ':size', ':runs-on', ':placement', ':reanchor')


def head_fault(head):
    """What is wrong with the head of a defisland; None if nothing is (ISLAND-09 to ISLAND-11)."""
    other = [key.text for key, value in head.pairs if key.text not in ISLAND_WORDS]
    if other:
        return f'{other[0]} gehört nicht zum Kopf einer Island'
    fault = words_fault(head)
    if fault:
        return fault
    if clock_written(head.get(':tick')) is None:
        return f'hinter :tick steht {text_of(head.get(":tick"))}'
    return limit_fault(head) or block_fault(head)        # ISLAND-41
```
