---
type: rule
id: ISLAND-11
title: ":block nur an einem Takt als Zahl"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: E-FORM-03
implementation: "der Scanner von `defisland` in [[60-islands]] legt mit `head_fault` ([[ISLAND-14]]) einen falsch geschriebenen Kopf zu den Formen, die [[FORM-01]] mit `E-FORM-03` meldet"
---
# ISLAND-11 `:block` nur an einem Takt als Zahl

> `:block n` mit einer positiven ganzen Zahl n steht nur an einer Island, hinter deren `:tick` eine Zahl steht.

Aus F1 ([[ADR-0056]]), Satz N3, mit F1 Folge 2. `kern.md` 2 Nr. 8 zeigt `:tick 48000 :block 256`, E13 sagt: "Sample-Takt wird in Blöcken ausgeführt; das Gerät zieht nur die Ausführung." Eine Island mit `:block` heißt Island im Sample-Takt; jedes Sample ist ein Tick, und die Ticks eines Blocks beginnen zusammen ([[ISLAND-22]]). Was dagegen verstößt, meldet der Prüfer mit `E-FORM-03` ([[ISLAND-14]]).

```fuga finding=E-FORM-03@1
(defisland a :tick :display :block 256 :out [(n Int :init 0)] (send 1 -> n))
```

```fuga finding=E-FORM-03@1
(defisland a :tick (block 512 :of 48000) :block 256 :out [(n Int :init 0)] (send 1 -> n))
```

```fuga finding=E-FORM-03@1
(defisland a :tick 48000 :block 0 :out [(n Int :init 0)] (send 1 -> n))
```

Mit einer Zahl hinter `:tick` ist es gültig. Die Island sendet in jedem Sample 1; `main` liest in seinem Tick 1 (16,667 ms) den Wert aus Sample 799: Jede Nachricht trägt die Zeit ihres Samples ([[ISLAND-22]]), und Sample 799 ist das letzte vor 16,667 ms ([[ISLAND-03]]):

```fuga clean value=0,1,1
(defisland klang :tick 48000 :block 256 :out [(n Int :init 0)] (send 1 -> n))
(port klang n)
```

## Modell

```python
def block_fault(head):
    """:block without a positive whole number, or at an island whose :tick is not a number."""
    block = head.get(':block')
    if block is None:
        return None
    if not positive(block) or clock_written(head.get(':tick'))[0] != 'raster':
        return f':block {text_of(block)} an der Island {head.name.text}'
    return None
```
