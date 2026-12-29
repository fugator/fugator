---
type: rule
id: PORT-23
title: "Wo :offset steht"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: E-FORM-03
---
# PORT-23 Wo :offset steht

> `:offset` steht nur an Events in eine Island im Sample-Takt, mit einer ganzen Zahl von mindestens 0; anderswo, auch an einer Island im Block-Takt, meldet der Prüfer `E-FORM-03`.

Aus F8, Antwort A ([[ADR-0056]]), als Satz N20. Eine Island im Block-Takt (`:tick (block n :of f)`) ist keine Klang-Island im Sinn von E13. Was `:offset` bewirkt, sagt [[ISLAND-33]].

An einem Wert-Port (das Beispiel des Dokuments):

```fuga finding=E-FORM-03@2
(defisland a :tick 120 :out [(pegel Float :init 0.0)] (send 1.0 -> pegel))
(defisland klang :tick 48000 :block 256 :out [(m Float :init 0.0)] (send (port a pegel :offset 256) -> m))
```

In `main`, das im Bildtakt rechnet:

```fuga finding=E-FORM-03@2
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(count (port takt e :offset 0))
```

In einer Island im Block-Takt:

```fuga finding=E-FORM-03@2
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defisland fx :tick (block 512 :of 48000) :out [(m Int :init 0)] (send (count (port takt e :offset 0)) -> m))
```

An einem Eingang im Kopf einer Island auf dem Raster:

```fuga finding=E-FORM-03@2
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defisland fx :tick 120 :in [(e (Events Int) :from takt :offset 0)] :out [(m Int :init 0)] (send (count e) -> m))
```

Eine negative Zahl:

```fuga finding=E-FORM-03@2
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defisland klang :tick 48000 :block 256 :out [(m Int :init 0)] (send (count (port takt e :offset -1)) -> m))
```

Gültig: `klang` zählt die Events, die bei ihm ankommen. Mit `:offset 0` kommen sie bei den Samples 256, 512, 1024 und 1280 an; `main` liest in Tick 1 den Stand von Sample 799, in Tick 2 den von Sample 1599:

```fuga clean value=0,2,4
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defisland klang :tick 48000 :block 256 :out [(m Int :init 0)]
  (let [s (+ (prev s 0) (count (port takt e :offset 0)))] (send s -> m)))
(port klang m)
```

Es zählt die Island, in der das Lesen steht, auch wenn eine zweite im Sample-Takt denselben Namen hat ([[ISLAND-16]]):

```fuga finding=E-NAME-02@3,E-FORM-03@3
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defisland a :tick 48000 :block 256 :out [(m Int :init 0)] (send 1 -> m))
(defisland a :tick 120 :out [(m Int :init 0)] (send (count (port takt e :offset 0)) -> m))
```

## Modell

Welche Island einen Leser rechnet, sagt der Ort, an dem er steht, auch in einem Operator oder einer Funktion, die sie aufruft (`island_bodies` in [[ISLAND-34]]). Ein `:offset`, das keine Zahl ist, hält am Kasten `signatures` (`reading_stops` in [[61-ports]]).

```python
def offset_fault(offset, entry, receivers):
    """What is wrong with an :offset: at a port without events, at an island not on the sample clock, or not a whole number of at least 0."""
    if not is_number(offset) or entry is None:
        return None
    if not is_events(entry):
        return f':offset an {entry.name.text}, einem Wert-Port'
    if any(head is None or head.get(':block') is None for head in receivers):
        return f':offset an {entry.name.text}, gelesen in einer Island, die nicht im Sample-Takt rechnet'
    if '.' in offset.text or integer(offset.text) < 0:
        return f':offset {offset.text} ist keine ganze Zahl von mindestens 0'
    return None


def offsets_in_head(head, heads):
    """(line, text) of each :offset at an input of an island, where it does not belong."""
    found = []
    for e in entries(head, ':in'):
        source = text_of(e.get(':from')) if e.get(':from') is not None else None
        fault = e.get(':offset') and offset_fault(e.get(':offset'), output_of(heads, source, e.name.text), [head])
        if fault:
            found.append((e.node.line, fault))
    return found


HEAD_FAULTS.append(offsets_in_head)


@rule('PORT-23')
def offset_elsewhere(facts):
    heads, bodies = island_heads(facts.top), island_bodies(facts.top, facts)
    for node in facts.notes.get('port-reads', []):
        (q, n), pairs = read_parts(node, 2)
        receivers = [head for head, paths in bodies if any(lies_in(node.path, p) for p in reached(paths, facts))]
        fault = option(pairs, ':offset') and offset_fault(option(pairs, ':offset'), output_of(heads, q.text, n.text), receivers)
        if fault:
            yield Finding('E-FORM-03', node.line, fault)
    for node, head in facts.notes.get('faulty-heads', []):
        for line, fault in offsets_in_head(head, read_heads(facts.top)):
            yield Finding('E-FORM-03', line, fault)
```
