---
type: rule
id: PORT-09
title: "Startwert am Leser vor Startwert am Port"
status: decided
decisions:
  - "[[ADR-0056]]"
---
# PORT-09 Startwert am Leser vor Startwert am Port

> Steht am Leser und am Port ein `:init`, gilt das am Leser.

Aus F5, Folge 4 ([[ADR-0056]]), als Satz N13. Im Dokument liest `(port welt name :init "neu")` in G04 in Tick 0 "neu", nicht "leer":

```fuga clean value="neu"
(defisland welt :tick 120 :out [(zahl Float) (name String :init "leer")] (send 1.0 -> zahl))
(port welt name :init "neu")
```

Mit Zahlen:

```fuga clean value=7,1,3
(defisland a :tick 120 :out [(n Int :init -1)]
  (let [k (+ (prev k -1) 1)] (send k -> n)))
(port a n :init 7)
```

Ein Eingang im Kopf liest wie `port` ([[PORT-20]]); auch dort gilt sein eigenes `:init`. `b` sendet in Tick 0 den Wert 7:

```fuga clean value=0,7,1
(defisland a :tick 120 :out [(n Int :init -1)]
  (let [k (+ (prev k -1) 1)] (send k -> n)))
(defisland b :tick 60 :in [(n Int :from a :init 7)] :out [(m Int :init 0)] (send n -> m))
(port b m)
```

Mit dem Startwert am Port allein sendet `b` in Tick 0 den Wert −1:

```fuga clean value=0,-1,1
(defisland a :tick 120 :out [(n Int :init -1)]
  (let [k (+ (prev k -1) 1)] (send k -> n)))
(defisland b :tick 60 :in [(n Int :from a)] :out [(m Int :init 0)] (send n -> m))
(port b m)
```

## Modell

```python
def defined_env(trees):
    """The names the definitions on the top level give, and no other name."""
    env = Env({}, {})
    for define in DEFINED:
        define(trees, env)
    return env


def start_value(reader, port, env, run):
    """What a reader reads before the first message: the :init at the reader, else the one at the port; the one at
    the port does not depend on where it is read (PORT-22), but it may call an operator."""
    if reader is not None:
        return as_start(evaluate(reader, env, run))
    assert port is not None, 'a read without a start value; the checker must reject this'
    return init_of(port, run.island, run.types)


def init_of(port, turn, types):
    """What the :init of a port gives, with the definitions of the program alone, in the island whose head holds it (FILE-21)."""
    head = next((h for h in turn.islands.heads.values() if lies_in(port.path, h.name.path[:1])), None)
    return as_start(evaluate(port, defined_env(turn.islands.trees), Run({}, {}, types=types, island=replace(turn, head=head))))
```
