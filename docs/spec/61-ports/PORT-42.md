---
type: rule
id: PORT-42
title: "Ein Eingang nennt den Typ seines Ports"
status: proposed
decisions:
  - "[[ADR-0121]]"
diagnostic: E-TYP-09
implementation: "`type_of_source` hier, mit `expect` aus [[54-types]]"
---
# PORT-42 Ein Eingang nennt den Typ seines Ports

> Nennt ein Eingang mit `:from` einen anderen Typ als der Port, den er liest, meldet der Prüfer `E-TYP-09` in der Zeile des Eingangs.

Die Antwort auf [[NR-135]] ([[ADR-0121]]). Der Name des Eingangs steht im Körper für das, was er liest ([[PORT-20]]); wer den Kopf liest, kann sich so auf den Typ darin verlassen. Der Ausgang `n` von `a` ist ein `Float`, der Eingang nennt `Int`:

```fuga finding=E-TYP-09@3
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (send 1.5 -> n))
(defisland b :tick 60 :in [(n Int :from a)] :out [(m Int :init 0)]
  (send n -> m))
(port b m)
```

Nennt er den Typ seines Ausgangs, ist das Programm bestimmt; `b` gibt weiter, was es liest, und `main` liest es einen Tick später:

```fuga clean value=0.0,0.0,1.5,1.5
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (send 1.5 -> n))
(defisland b :tick 60 :in [(n Float :from a)] :out [(m Float :init 0.0)]
  (send n -> m))
(port b m)
```

Ein Event-Port hat den Typ `(Events T)`, und ein Eingang, der ihn liest, nennt ihn so; an einem Wert-Port nennt er den Typ eines Werts, auch wenn er mit `:read :all` Events davon liest ([[PORT-20]]):

```fuga finding=E-TYP-09@2
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(defisland b :tick 60 :in [(e Int :from takt)]
  (nothing))
```

```fuga finding=E-TYP-09@3
(defisland a :tick 60 :out [(n Int :init 0)]
  (send 1 -> n))
(defisland b :tick 60 :in [(n (Events Int) :from a)]
  (nothing))
```

Der Satz gilt an jeder Quelle, nicht nur an einer Island, die das Programm schreibt. Ein Control hat den Typ seines `:default` ([[SRC-25]]), ein Trigger sendet Events vom Typ `Unit` ([[SRC-19]]):

```fuga finding=E-TYP-09@2
(Control bpm :default 120.0)
(defisland a :tick 60 :in [(bpm Int :from show)]
  (nothing))
```

```fuga finding=E-TYP-09@2
(Trigger los)
(defisland a :tick 60 :in [(los (Events Int) :from los)]
  (nothing))
```

Ein Ausgang von `main` hat den Typ, den die `send` an ihn liefern ([[PORT-34]]). An ihm erwartet nichts einen `Float`; eine `1` bleibt dort ein `Int`, außer ein anderes `send` oder ein anderer Gebrauch macht sie zu einem ([[TYPE-01]]):

```fuga finding=E-TYP-09@1
(defisland a :tick 60 :in [(n Float :from main :init 0.5)]
  (nothing))
(send 1 -> n)
```

```fuga finding=E-TYP-09@1
(defisland a :tick 60 :in [(n Int :from main :init 0)]
  (nothing))
(let [x 1.5]
  (send x -> n))
```

```fuga clean value=1.5 effects=1.0->n ticks=1
(defisland a :tick 60 :in [(n Float :from main :init 0.5)]
  (nothing))
(let [x 1]
  (send x -> n)
  (+ x 0.5))
```

Weil der Typ im Eintrag der des Ports ist, hat ihn im Körper auch der Name, wo der Prüfer den Port sonst nicht kennt. Hier ist die `2` ein `Float`, denn `n` ist einer ([[NUM-07]]):

```fuga clean value=0.0,1.0,3.0,3.0
(defisland a :tick 60 :in [(n Float :from main :init 0.5)] :out [(m Float :init 0.0)]
  (send (* n 2) -> m))
(send 1.5 -> n)
(port a m)
```

## Modell

Nach dem Befund sagt der Name nichts mehr, und aus ihm folgt kein zweiter in einer anderen Zeile, wie nach jedem Typfehler ([[54-types]]):

```fuga finding=E-TYP-09@4
(defrecord Punkt (x Float))
(defisland a :tick 60 :out [(p Punkt :init (Punkt :x 0.0))]
  (send (Punkt :x 1.0) -> p))
(defisland b :tick 60 :in [(p Float :from a)] :out [(m Float :init 0.0)]
  (send p.x -> m))
```

Was ein Gerät liefert, ist von einem Typ der Bibliothek, den der Prüfer nicht kennt (`PenEvent`, [[72-sources]]). Nennt der Eingang ihn, wie das Gerät ihn nennt, liest er Events; nennt er einen anderen, ist das der Befund, und an `PenEvent` hält das Modell dazu an (Kasten `library` in [[20-expressions]]):

```fuga finding=E-TYP-09@3
(Pen stift)
(defisland a :tick 60 :in [(pen (Events PenEvent) :from stift)] :out [(m Bool :init false)]
  (send (not pen) -> m))
```

```pycon
>>> facts = gather(read('(Pen stift)\n(defisland a :tick 60 :in [(pen Int :from stift)] (nothing))'))
>>> list(typing(facts).found), facts.undetermined
([('E-TYP-09', 2)], ['library: Typ PenEvent in Zeile 1'])
```

```python
def type_of_source(source, e, t):
    """An input names the type of the port it reads (PORT-42); False where it is seen here that it names another. Of
    main the type is what its sends give, known once they are typed (PORT-34)."""
    sender, port, entry = source

    def names(typ):
        return t.expect(typ, port_type(e, t), e.node.line, f'der Typ des Eingangs {e.name.text}')

    if sender == 'main':
        sent = lambda: t.facts.notes.get('main-port-types', {}).get(port)
        t.soon(lambda: names(seen(sent(), t)), lambda: sent() is not None and not isinstance(seen(sent(), t), Var))
    elif entry is not None and entry is not e:
        return names(CONTROL_TYPES[0](port, t) if text_of(entry.type) == 'Control' else type_from(entry.type, t))
    return True

```
