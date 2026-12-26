---
type: rule
id: PORT-07
title: "Ohne Startwert: E-PORT-02"
status: decided
decisions:
  - "[[ADR-0056]]"
  - "[[ADR-0107]]"
diagnostic: E-PORT-02
---
# PORT-07 Ohne Startwert: E-PORT-02

> Liest ein Programm einen Wert-Port einer Island mit `:latest`, und steht weder am Leser noch am Port ein `:init`, meldet der Prüfer `E-PORT-02`, ebenso an einem Eingang im Kopf, wenn weder er noch der Port seiner Quelle ein `:init` trägt.

Aus F5, Antwort A ([[ADR-0056]]), als Satz N11. `:all` braucht kein `:init`: Vor der ersten Nachricht liest es keine Events. Die Beispiele sind die Fälle F40 und F70 der Probe ohne `module`, `use`, `output` und `fill`, an denen das Modell am Kasten `library` hielte.

F40: `main` liest `(port welt zahl)`, und `zahl` hat kein `:init`:

```fuga finding=E-PORT-02@4
(defisland welt :tick 120
  :out [(zahl Float)]
  (send 1.0 -> zahl))
(port welt zahl)
```

Mit `:read :all` ist dasselbe Programm gültig und zählt in Tick 0 keine Events:

```fuga clean value=0,2,2
(defisland welt :tick 120
  :out [(zahl Float)]
  (send 1.0 -> zahl))
(count (port welt zahl :read :all))
```

F70: Der Eingang `zahl` von `leser` hat kein `:init`, der Port `zahl` von `welt` auch nicht:

```fuga finding=E-PORT-02@5
(defisland welt :tick 120
  :out [(zahl Float)]
  (send 1.0 -> zahl))
(defisland leser :tick 60
  :in  [(zahl Float :from welt)]
  :out [(doppelt Float :init 0.0)]
  (send (* zahl 2.0) -> doppelt))
(port leser doppelt)
```

Trägt der Port der Quelle ein `:init`, ist der Eingang gültig. `leser` sendet in Tick 0 das Doppelte des Startwerts, 0.0, und in Tick 1 das Doppelte von 1.0:

```fuga clean value=0.0,0.0,2.0
(defisland welt :tick 120
  :out [(zahl Float :init 0.0)]
  (send 1.0 -> zahl))
(defisland leser :tick 60
  :in  [(zahl Float :from welt)]
  :out [(doppelt Float :init 0.0)]
  (send (* zahl 2.0) -> doppelt))
(port leser doppelt)
```

Ein Eingang ohne `:from` bekommt nur, was Aktionen der Show an ihn senden (F1 Folge 3); einen Port einer Quelle, der ein `:init` tragen könnte, hat er nicht. Ein Wert-Eingang ohne `:from` braucht deshalb ein `:init` am Eingang (F5 Folge 3). Was die Show an ihn sendet, schreibt im Modell das Drehbuch eines Beispiels ([[SRC-08]]); den Befund in Zeile 1 meldet der Prüfer, und das Modell hält nirgends an:

```pycon
>>> text = '(defisland a :tick 60 :in [(x Int)] :out [(n Int :init 0)] (send x -> n))\n(port a n)'
>>> [(f.code, f.line) for f in no_start_value(gather(read(text)))]
[('E-PORT-02', 1)]
>>> [q.split(':')[0] for q in gather(read(text)).undetermined]
[]
```

Mit einem `:init` am Eingang ist er gültig, und ein Eingang mit Events braucht keines (F5 Folge 1). Ohne Drehbuch schickt die Show nichts ([[SRC-08]]):

```fuga clean value=0,0,0
(defisland a :tick 60 :in [(x Int :init 0)] :out [(n Int :init 0)] (send x -> n))
(port a n)
```

```fuga clean value=0,0,0
(defisland a :tick 60 :in [(e (Events Int))] :out [(n Int :init 0)] (send (count e) -> n))
(port a n)
```

Im Korpus trägt kein Wert-Port und kein Leser ein `:init`; `brainstorming/formal.md` zählt 14 Stellen (Zeile 200), dazu kommen Stellen in [[SZ-02]], [[SZ-05]] und [[SZ-07]] (F5).

## Modell

```python
def starts_empty(entry, pairs):
    """Has a read with these words nothing before the first message? A hole behind :read may still be :all, and one for the
    type of the port one with Events (FIND-17)."""
    unneeded = is_events(entry) or is_blank(entry.type) or is_blank(option(pairs, ':read')) or all_read(pairs)
    return not unneeded and None is option(pairs, ':init') is entry.get(':init')


def unstarted(facts):
    """(the entry of the port, the line, what reads it) for each read of a value port for which neither side has an :init."""
    heads = island_heads(facts.top)
    for node in facts.notes.get('port-reads', []):
        (q, n), pairs = read_parts(node, 2)
        entry = output_there(heads, q.text, n.text, facts)
        if entry is not None and starts_empty(entry, pairs):
            yield entry, node.line, f'(port {q.text} {n.text})'
    for b, e in facts.notes.get('inputs', []):
        sender, port, entry = input_source(heads, None, e)
        if entry is not None and (sender != 'main' or output_there(heads, sender, port, facts)) and starts_empty(entry, e.options):
            yield entry, e.node.line, f'der Eingang {e.name.text}'


@rule('PORT-07')
def no_start_value(facts):
    for entry, line, reads in unstarted(facts):
        yield Finding('E-PORT-02', line, f'{reads} hat vor der ersten Nachricht keinen Startwert')
```
