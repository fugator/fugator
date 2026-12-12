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

Liest der Operator, liest das `:init`, das ihn aufruft:

```fuga finding=E-FREI-01@2
(defop r [] -> Float tick-rate)
(defisland b :tick 60 :out [(m Float :init (r))] (send 7.0 -> m))
(port b m)
```

Ein Operator mit Zustand: Der Satz verlangt `E-FREI-01` in Zeile 2. Ob ein Operator Zustand hat, leitet das Modell nicht ab; es hält an (Kasten `derived` in [[52-defop]]), wie am `:init` eines Lesers ([[PORT-31]]):

```fuga clean open=derived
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

## Modell

Was liest, Zustand hat oder wirkt, sucht der Prüfer im `:init` selbst und in den Operatoren, die es aufruft (`in_body` in [[52-defop]]): `port`, `control`, `send`, `emit`, die Namen `tick-rate`, `tick-dt` und `now` und die Orte, an denen eine Zelle entsteht oder der Kontext gelesen wird. Ob ein Operator Zustand hat, leitet das Modell nicht ab: Wo eine Zelle nur im Körper eines aufgerufenen Operators entstehen kann und das `:init` sonst nichts liest und nicht wirkt, hält es an (Kasten `derived` in [[52-defop]]).

```python
def effect_places(facts):
    """Where the program acts: send and emit."""
    return [n.path for t in facts.top for n in inside(t) if is_call(n) and n.items[0].text in ('send', 'emit')]


def read_places(facts):
    """Where the program reads (kern 3 Nr. 8): ports, controls, the time and the context of the call."""
    reads = [n.path for t in facts.top for n in inside(t) if is_call(n) and n.items[0].text in ('port', 'control')]
    context = [n.path for n in facts.notes.get('entered', [])]
    return reads + context + [u.path for u in facts.uses if u.binding is None and u.name in ('tick-rate',) + TIME]


def environment_places(facts):
    """Where the program reads, has state or acts (kern 3 Nr. 8)."""
    return read_places(facts) + state_places(facts) + effect_places(facts)


def found_in(node, places, facts):
    """Does one of the places lie in the node or in the body of an operator it calls (in_body in 52-defop)?"""
    return any(lies_in(p, node.path) for p in places) or any(
        lies_in(call.path, node.path) and in_body(defop, places, facts) for call, defop in operator_calls(facts))


@rule('PORT-22')
def init_not_free(facts):
    sure, cells = read_places(facts) + effect_places(facts), state_places(facts)
    for node in facts.notes.get('islands', []):
        head = island_head(node)
        for e in entries(head, ':in') + entries(head, ':out'):
            init = e.get(':init')
            if init is None:
                continue
            if found_in(init, sure, facts) or any(lies_in(p, init.path) for p in cells):
                yield Finding('E-FREI-01', e.node.line, f'das :init von {e.name.text} der Island {head.name.text} ist nicht umgebungsfrei')
            elif found_in(init, cells, facts):
                not_modelled('derived', f'das :init von {e.name.text} der Island {head.name.text} ruft einen Operator auf, der Zustand haben kann')
```
