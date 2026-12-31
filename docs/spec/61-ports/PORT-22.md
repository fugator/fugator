---
type: rule
id: PORT-22
title: ":init im Kopf ist umgebungsfrei"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: E-FREI-01
---
# PORT-22 :init im Kopf ist umgebungsfrei

> Ein `:init` im Kopf einer Island ist umgebungsfrei; was dort liest, Zustand hat oder wirkt, meldet der Prüfer mit `E-FREI-01`.

Aus P4 ([[ADR-0056]]), als Satz N30. Der Kopf gehört zu keinem Tick, und ein `:init` dort gilt, bevor ein Leser rechnet. [[ADR-0042]] verlangt Umgebungsfreiheit an Stellen dieser Art („Wo umgebungsfrei verlangt ist, in Methoden, `Migrate`, `:else` an Feldern und an `Stored` und in Delegates von `Test … :expect`: E-FREI-01“); der Kopf einer Island steht dort nicht, das ist die Lesart. Ein `:init` am Leser gilt dagegen wie der Startwert eines `prev`, mit dessen Code `E-REIN-05` ([[PORT-31]]).

Das Beispiel des Dokuments: Das `:init` liest ein Control.

```fuga finding=E-FREI-01@2
(Control start :default 0.5)
(defisland a :tick 120 :out [(n Float :init (control start))] (send 1.0 -> n))
(port a n)
```

Zustand:

```fuga finding=E-FREI-01@1
(defisland a :tick 120 :out [(n Float :init (let [x (+ (prev x 0.0) 1.0)] x))] (send 1.0 -> n))
```

Auch `tick-rate` liest, an jedem Ort ([[ISLAND-30]]):

```fuga finding=E-FREI-01@1
(defisland a :tick 120 :out [(n Float :init tick-rate)] (send 1.0 -> n))
```

Rechnen ist erlaubt:

```fuga clean value=1.5,1.0,1.0
(defisland a :tick 120 :out [(n Float :init (+ 1.0 0.5))] (send 1.0 -> n))
(port a n)
```

Auch ein Operator, der nur rechnet, ist umgebungsfrei, und das `:init` darf ihn aufrufen. `b` sendet in Tick 0 den Wert 7, und `main` liest davor den Startwert 2:

```fuga clean value=2,7,7
(defop g [(x Int)] -> Int (+ x 1))
(defisland b :tick 60 :out [(m Int :init (g 1))] (send 7 -> m))
(port b m)
```

Ebenso eine Methode eines Interface, denn sie ist umgebungsfrei ([[PURE-22]]):

```fuga clean value=2,7,7
(definterface Pruef [t] (pruef [(x t)] -> t))
(instance Pruef Int (pruef [x] (+ x 1)))
(defisland b :tick 60 :out [(m Int :init (pruef 1))] (send 7 -> m))
(port b m)
```

Liest der Operator, liest das `:init`, das ihn aufruft:

```fuga finding=E-FREI-01@2
(defop r [] -> Float tick-rate)
(defisland b :tick 60 :out [(m Float :init (r))] (send 7.0 -> m))
(port b m)
```

Der bloße Name von `r` steht für den `fn`, der `r` dort aufruft ([[FN-05]]), und liest, wo er steht ([[FN-16]]); ebenso liest `s`, das den Namen in seinem Körper weitergibt:

```fuga finding=E-FREI-01@2
(defop r [(x Float)] -> Float (* x tick-rate))
(defisland b :tick 60 :out [(m Float :init (let [g (fn [h] (h 1.0))] (g r)))] (send 7.0 -> m))
(port b m)
```

```fuga finding=E-FREI-01@3
(defop r [(x Float)] -> Float (* x tick-rate))
(defop s [] -> Float (let [g (fn [h] (h 1.0))] (g r)))
(defisland b :tick 60 :out [(m Float :init (s))] (send 7.0 -> m))
(port b m)
```

Ein Operator mit Zustand ([[DEFOP-19]]): Der Satz verlangt `E-FREI-01` in Zeile 2:

```fuga finding=E-FREI-01@2
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(defisland a :tick 60 :out [(n Int :init (zaehler))] (send 1 -> n))
(port a n)
```

`(entered?)` liest den Kontext des Aufrufs (kern 3 Nr. 8: „am Kontext des Aufrufs `tick-dt`, `tick-rate`, `(entered?)`“); ein Operator, der es liest, liest auch im `:init`, ob er Zustand hat oder nicht:

```fuga finding=E-FREI-01@2
(defop frisch [] -> Bool (entered?))
(defisland a :tick 60 :out [(n Bool :init (frisch))] (send true -> n))
(port a n)
```

Liest der Operator mit Zustand auch, ist das `:init` ebenso nicht umgebungsfrei:

```fuga finding=E-FREI-01@2
(defop zaehler [] -> Float (let [n (+ (prev n 0.0) tick-rate)] n))
(defisland a :tick 60 :out [(n Float :init (zaehler))] (send 1.0 -> n))
(port a n)
```

Am Leser darf ein `:init` lesen; `main` liest in Tick 0 das Control `start` (P4):

```fuga clean value=0.5,1.0,1.0
(Control start :default 0.5)
(defisland a :tick 120 :out [(n Float)] (send 1.0 -> n))
(port a n :init (control start))
```

Ein `:init`, das ein `Stored` liest, liest ([[65-stored]]):

```fuga finding=E-FREI-01@2
(Stored n :type Int :else 0)
(defisland a :tick 120 :out [(o Int :init (stored n))] (send 1 -> o))
(port a o)
```

Ein Name, den das Programm bindet, meint die Bindung ([[LET-08]]). Heißt eine eigene Funktion `random`, liest ihr Aufruf nichts, und ein Parameter, der `port` oder `send` heißt, liest und wirkt nicht:

```fuga clean value=2,1,1
(defisland a :tick 60 :out [(n Int :init (let [random (fn [x] (+ x 1))] (random 1)))] (send 1 -> n))
(port a n)
```

```fuga clean value=3,1,1
(defop f [(port Int) (send Int)] -> Int (+ port send))
(defisland a :tick 60 :out [(n Int :init (f 1 2))] (send 1 -> n))
(port a n)
```

## Modell

Was liest oder wirkt, sucht der Prüfer im `:init` selbst und in den Operatoren, die es aufruft oder als Funktionswert nennt (`in_body` in [[52-defop]]): `port`, `control`, `stored`, `ok?`, `ready?`, `age` ([[DEVICE-50]]), `send`, `emit`, `output`, `Save` ([[65-stored]]), die Namen `tick-rate`, `tick-dt` und `now` und `(entered?)`. Zustand sucht er im `:init` selbst an den Orten, an denen eine Zelle entsteht, und an jedem Aufruf eines Operators, der nach [[DEFOP-19]] Zustand hat (`DERIVED` in [[20-expressions]]). Was außer `(entered?)` liest, gibt er mit Zeile und Namen auch an die Methoden weiter (`READERS` in [[52-defop]], [[PURE-22]]).

```python
def forms_of(facts, *heads):
    """The forms with one of these heads that the checker read as such: not a name the program binds or declares (LET-08)."""
    return [n for n in facts.notes.get('forms', []) if n.items[0].text in heads]


def effect_places(facts):
    """Where the program acts: send, emit, output and Save (65-stored)."""
    return [n.path for n in forms_of(facts, 'send', 'emit', 'output', 'Save')]


def reads_by_name(facts):
    """Where the program reads ports, controls, Stored (65-stored), triggers (SRC-20), the status of a device
    (DEVICE-50) and the time, also through random and new-id (RAND-07): (line, path, what)."""
    forms = forms_of(facts, 'port', 'control', 'stored', 'fired?', 'ok?', 'ready?', 'age', 'position', 'random', 'random2', 'random3', 'new-id')
    return [(n.line, n.path, text_of(n)) for n in forms] + [(u.line, u.path, u.name) for u in facts.uses if u.binding is None and u.name in ('tick-rate',) + TIME]


READERS.append(reads_by_name)


def read_places(facts):
    """Where the program reads (kern 3 Nr. 8), the context of the call through (entered?) included."""
    return [path for line, path, what in readings(facts)] + [n.path for n in facts.notes.get('entered', [])]


def environment_places(facts):
    """Where the program reads, has state or acts (kern 3 Nr. 8)."""
    return read_places(facts) + state_places(facts) + effect_places(facts)


def found_in(node, places, facts):
    """Does one of the places lie in the node or in the body of an operator it calls or names as a value (in_body in 52-defop)?"""
    return any(lies_in(p, node.path) for p in places) or any(
        lies_in(use.path, node.path) and in_body(defop, places, facts) for use, defop in operator_names(facts))


@rule('PORT-22')
def init_not_free(facts):
    sure, cells = read_places(facts) + effect_places(facts), state_places(facts)
    stateful = [call.path for call, cell, read in derived(facts) if cell is not None]
    for node in facts.notes.get('islands', []):
        head = island_head(node)
        for e in entries(head, ':in') + entries(head, ':out'):
            init = e.get(':init')
            if init is None:
                continue
            if found_in(init, sure, facts) or any(lies_in(p, init.path) for p in cells + stateful):
                yield Finding('E-FREI-01', e.node.line, f'das :init von {e.name.text} der Island {head.name.text} ist nicht umgebungsfrei')
```
