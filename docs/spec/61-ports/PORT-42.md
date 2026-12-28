---
type: rule
id: PORT-42
title: "Ein Eingang nennt den Typ seines Ports"
status: proposed
decisions:
  - "[[ADR-0121]]"
diagnostic: E-TYP-09
implementation: "`type_of_source` hier, mit `fits` aus [[54-types]]"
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

So auch, wo der Port eine Sammlung hält und der Eingang ein Element nennt oder umgekehrt; `E-TYP-06` und `E-TYP-07` gelten für einen Wert an seiner Stelle, hier stehen zwei Typen da:

```fuga finding=E-TYP-09@2
(defisland a :tick 60 :out [(xs (List Int) :init [])] (send [1] -> xs))
(defisland b :tick 60 :in [(xs Int :from a)]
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

Ebenso in einer Liste, und von `[]` und `[1.5]` zusammen ist der Typ `(List Float)`:

```fuga finding=E-TYP-09@1
(defisland a :tick 60 :in [(q (List Float) :from main :init [])]
  (nothing))
(send [1] -> q)
```

```fuga finding=E-TYP-09@1
(defisland a :tick 60 :in [(q (List Int) :from main :init [])]
  (nothing))
(let [k (+ (prev k 0) 1)]
  (send [] -> q)
  (send [1.5] -> q))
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

Auch sein `:init` sagt dann nichts mehr. Von `main` kennt der Prüfer den Typ erst, wenn er alles gelesen hat; dort gilt für das `:init` der Typ, den der Eintrag nennt, und beide Befunde stehen da:

```fuga finding=E-TYP-09@4
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (send 1.5 -> n))
(defisland b :tick 60
  :in [(n Int :from a
          :init 0.5)]
  (nothing))
```

```fuga finding=E-TYP-09@2,E-TYP-09@3
(defisland b :tick 60
  :in [(n Int :from main
          :init 0.5)]
  (nothing))
(send 1.5 -> n)
```

Nennt der Kopf der Quelle zwei Ausgänge gleich, ist das der Befund ([[PORT-02]]), und der Eingang bekommt keinen:

```fuga finding=E-NAME-02@1
(defisland a :tick 60 :out [(n Float :init 0.0) (n Int :init 0)]
  (nothing))
(defisland b :tick 60 :in [(n Int :from a)]
  (nothing))
```

Was ein Gerät liefert, sagt seine Art ([[86-devices]]), hier `held` von `Gpio` einen `Bool`:

```fuga finding=E-TYP-09@2
(Gpio knopf :pin 1)
(defisland a :tick 60 :in [(held Int :from knopf)]
  (nothing))
```

Nur `PenEvent`, was `Pen` liefert, kennt der Prüfer nicht ([[72-sources]]). Nennt der Eingang ihn, wie das Gerät ihn nennt, liest er Events; nennt er einen anderen Typ, ist das der Befund, auch einen des Programms, der nur so heißt:

```fuga finding=E-TYP-06@3
(Pen stift)
(defisland a :tick 60 :in [(pen (Events PenEvent) :from stift)] :out [(m Bool :init false)]
  (send (not pen) -> m))
```

```fuga finding=E-TYP-09@2
(Pen stift)
(defisland a :tick 60 :in [(pen (Events Int) :from stift)]
  (nothing))
```

```fuga finding=E-TYP-09@3
(defrecord PenEvent (x Int))
(Pen stift)
(defisland a :tick 60 :in [(pen (Events PenEvent) :from stift)]
  (nothing))
```

Von einer Island ist es der des Programms; was sie sendet, kommt über zwei Ports und damit zwei Ticks später an:

```fuga clean value=0,0,1,1
(defrecord PenEvent (x Int))
(defisland b :tick 60 :out [(e (Events PenEvent))]
  (send (PenEvent :x 1) -> e))
(defisland a :tick 60 :in [(e (Events PenEvent) :from b)] :out [(n Int :init 0)]
  (send (count e) -> n))
(port a n)
```

```python
def type_of_source(source, e, t):
    """An input names the type of the port it reads (PORT-42); False where it is seen here that it names another. Of
    main the type is what its sends give, known once all of it is (PORT-34); two outputs of one name say nothing
    (E-NAME-02)."""
    sender, port, entry = source

    def names(typ):
        named = port_type(e, t)
        met = t.trail.met
        fit = unify(typ, named, t.trail) and t.trail.met is met       # a T and a (GpuValue T) are two types here (GPU-79)
        if not fit:
            t.report('E-TYP-09', e.node.line, f'der Typ des Eingangs {e.name.text}: erwartet {show_type(typ)}, ist {show_type(named)}')
        return fit

    if sender == 'main':
        sent = lambda: t.facts.notes.get('main-port-types', {}).get(port)
        t.soon(lambda: names(sent()), lambda: sent() is not None and not open_vars(sent()))
        if port in t.facts.notes.get('open-outputs', ()):    # what no send says and no reader, an input does: two are the same (TYPE-35)
            t.at_end.append(lambda: names(sent()) if any(not v.number for v in open_vars(sent())) else None)
    elif entry is not None and entry is not e and (sender not in heads_of(t) or own_output(heads_of(t)[sender], port) is not None):
        return names(CONTROL_TYPES[0](port, t) if text_of(entry.type) == 'Control' else delivered(sender, entry, t))
    return True


def delivered(sender, entry, t):
    """The type an output names; one of a device that the checker does not know (UNTYPED) is none of the program."""
    name = text_of(carried(entry))
    return Con('Events', (Con(f'{name} der Bibliothek'),)) if sender in heads_of(t).devices and name in UNTYPED else type_from(entry.type, t)

```
