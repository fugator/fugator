---
type: rule
id: PORT-46
title: "Zwei Islands an einem Ausgang"
status: decided
decisions:
  - "[[ADR-0124]]"
diagnostic: E-PORT-01
---
# PORT-46 Zwei Islands an einem Ausgang

> Geben zwei Islands an denselben Ausgang aus, meldet der Prüfer `E-PORT-01`.

Satz N75 zu F5, W4 ([[ADR-0124]]). Wie an einem Wert-Port ([[PORT-11]]): Der Prüfer nennt den zweiten Schreiber. Es zählt auch, was über einen Operator und was über `:to` geschieht.

```fuga finding=E-PORT-01@5
(AudioOut boxen :channels 1)
(defisland klang :tick 48000 :block 256 :out [(ton Float :to boxen)]
  (send 0.0 -> ton))
(defisland gong :tick 48000 :block 256
  (output boxen 0.5))
```
```fuga finding=E-PORT-01@4
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(defop hell [] -> Unit (output licht.front 0.5))
(defisland a :tick 60 (hell))
(output licht.front 1.0)
```

Zwei Lampen eines Geräts sind zwei Ausgänge, und eine Island darf mehrmals an denselben ausgeben:

```fuga clean value=() effects=0.5->licht.front;1.0->licht.front
(DmxOut licht :universe 1 :in [(front Float :at 1) (wand Float :at 2)])
(defisland a :tick 60 (output licht.wand 0.5))
(do (output licht.front 0.5) (output licht.front 1.0))
```

Zwei Islands desselben Namens ([[ISLAND-16]]) haben ihren Befund schon, und fällt eine weg, gibt nur noch die andere:

```fuga finding=E-NAME-02@3
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(defisland a :tick 60 (output licht.front 0.5))
(defisland a :tick 60 (output licht.front 1.0))
```

```fuga finding=E-NAME-02@4
(AudioOut boxen :channels 1)
(defisland klang :tick 48000 :block 256 :out [(ton Float :to boxen)]
  (send 0.0 -> ton))
(defisland klang :tick 48000 :block 256 :out [(ton Float :to boxen)]
  (send 0.5 -> ton))
```

Eine dritte neben ihnen gibt an denselben Ausgang wie jede der beiden:

```fuga finding=E-NAME-02@3,E-PORT-01@4
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(defisland a :tick 60 (output licht.front 0.5))
(defisland a :tick 60 (output licht.front 1.0))
(defisland b :tick 60 (output licht.front 0.0))
```

Gibt nur eine der beiden dorthin, sagt erst die Reparatur, ob es zwei bleiben:

```fuga finding=E-NAME-02@3
(DmxOut licht :universe 1 :in [(front Float :at 1) (hinten Float :at 2)])
(defisland a :tick 60 (output licht.front 0.5))
(defisland a :tick 60 (output licht.hinten 1.0))
(defisland b :tick 60 (output licht.front 0.0))
```

Gibt schon eine Island davor dorthin, bleibt der Befund an der ersten `a`, wie auch immer die Reparatur ausfällt, die sie behält:

```fuga finding=E-PORT-01@3,E-NAME-02@4
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(defisland b :tick 60 (output licht.front 0.0))
(defisland a :tick 60 (output licht.front 0.5))
(defisland a :tick 60 1)
```

Steht `b` zwischen ihnen, ist die zweite `a` nach jeder Reparatur, die sie behält, eine zu viel, und `b` nur, wenn die erste bleibt:

```fuga finding=E-NAME-02@4,E-PORT-01@4
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(defisland a :tick 60 (output licht.front 0.5))
(defisland b :tick 60 (output licht.front 0.0))
(defisland a :tick 60 (output licht.front 1.0))
```

## Modell

```python
def gives_there(head, places, node, how):
    """Does the island with this head, whose ticks reach these places, give to a target named there: itself, in an operator it calls or with :to?"""
    return head is not None and node.path[:1] == head.name.path[:1] if how == ':to' else any(lies_in(node.path, p) for p in places)


def writers(facts):
    """target -> [(the head of the island, line)] for each output for a picture, sound or light: where a tick of the island
    gives to it; main has no head, and stands where its first expression does."""
    out = {}
    for head, bodies in island_bodies(facts.top, facts):
        places = reached(bodies, facts)
        for node, target, how in named_targets(facts):
            if how != 'send' and gives_there(head, places, node, how) and shows(target, facts):
                out.setdefault(target, []).append((head, node.line))
    return out


@rule('PORT-46')
def two_writers(facts):
    for target, given in writers(facts).items():
        first, _ = min(given, key=lambda w: w[1])
        for head, line in given:
            if head is not first:
                yield Finding('E-PORT-01', line, f'{name_of(first)} gibt schon an {target} aus')
```
