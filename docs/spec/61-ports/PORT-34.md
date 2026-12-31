---
type: rule
id: PORT-34
title: "Der Typ eines Ausgangs von main"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`main_port_type` in [[PORT-35]]: Der Typ eines Ausgangs von `main` ist der des ersten `send` an ihn; `open_outputs` in [[61-ports]] nennt die, deren Typ die `send` allein offen lassen, und `type_read` gibt dort jedem Leser denselben"
---
# PORT-34 Der Typ eines Ausgangs von main

> Ein solcher Ausgang hat den Typ, den die `send` an ihn liefern.

N32 zu F9, Karte 9 ([[ADR-0073]]).

Aus [[EFFECT-13]]: In jedem Tick geht dieselbe Zahl an `p`, die das Programm ergibt; `p` hat den Typ `Int`:

```fuga clean value=1,2,3,4 effects=1->p,2->p,3->p,4->p
(let [n (+ (prev n 0) 1)]
  (send n -> p)
  n)
```

Zwei `send` mit Zahlen, die beide `Float` sein können:

```fuga clean value=(),() effects=1.0->p;1.5->p,1.0->p;1.5->p ticks=2
(send 1 -> p)
(send 1.5 -> p)
```

Liefert ein `send` an den Ausgang, was `main` selbst von ihm liest, sagt dieses `send` allein den Typ nicht; er ist dann bei jedem Leser und jedem `send` derselbe, und am `:init` eines Lesers wird er erwartet ([[PORT-43]]). Hier ist er `Int`, und ein `String` passt nicht:

```fuga finding=E-TYP-09@2
(send (port main z :init 0) -> z)
(send "a" -> z)
```

```fuga finding=E-TYP-09@2
(send (port main z :init 0) -> z)
(+ "a" (port main z :init 0))
```

```fuga finding=E-TYP-09@2
(send (port main z :init 0) -> z)
(send (port main z :init "a") -> z)
```

Nimmt der Wert das Gelesene mit einer Liste zusammen, passt schon das nicht zum `:init`:

```fuga finding=E-TYP-06@1
(send (+ (port main z :init 0) []) -> z)
```

Auch über zwei Ausgänge und durch einen Operator:

```fuga finding=E-TYP-09@2
(send (port main b :init 0) -> a)
(send (port main a :init "x") -> b)
```

```fuga finding=E-TYP-09@3
(defop f [(x t)] -> t x)
(send (f (port main p :init 0)) -> p)
(send (f "a") -> p)
```

Ein Zahlliteral ohne Punkt ist wie überall ein `Float`, wo der Typ einer ist ([[NUM-08]]), auch am `:init` des Lesers, der sendet:

```fuga clean value=1.0,1.0 effects=0.0->z,0.0->z ticks=2
(send (port main z :init 0) -> z)
(+ 1.0 (port main z :init 0))
```

```fuga clean value=0,0 effects=0->z,0->z ticks=2
(send (port main z :init 0) -> z)
(port main z :init 0)
```

Eine Zelle, deren Startwert ihn liest, bekommt seinen Typ wie den eines Namens ([[PREV-07]]):

```fuga finding=E-TYP-09@4
(let [s (port main z :init 0)
      c (prev c s)]
  (send s -> z)
  (not c))
```

```fuga clean value=0.0,1.0,1.0 effects=0.0->z;1.5->z,1.5->z;1.5->z,1.5->z;1.5->z
(let [s (port main z :init 0)
      x 1
      c (prev x s)]
  (send s -> z)
  (send 1.5 -> z)
  c)
```

```fuga finding=W-ZUSTAND-03@2 value=0.5,0.5 effects=0.0->z,0.0->z ticks=2
(send (port main z :init 0) -> z)
(let [c (prev 1 (port main z :init 0))]
  (+ 0.5 (port main z :init 0)))
```

Ist der Typ eines Ausgangs so offen, kommt er vielleicht über mehrere von einem, dessen `send` ihn sagt. Hier ist `b` ein `Float` und darum auch `d`:

```fuga clean value=0.5,0.5 effects=0.0->a;0.5->b;0.0->e,0.5->a;0.5->b;0.0->e ticks=2
(let [d (prev d (port main e :init 0))
      c (prev c (port main a :init 0))]
  (send (port main b :init 0.0) -> a)
  (send 0.5 -> b)
  (send c -> e)
  (+ 0.5 d))
```

Eine Liste aus dem, was der Ausgang liefert, ist nie vom selben Typ wie dieser:

```fuga finding=E-TYP-06@1
(send [(port main z :init 0)] -> z)
```

Fehlt dem Leser sein `:init`, ist das der eine Befund ([[PORT-07]]), auch wenn sonst nichts den Typ festlegt:

```fuga finding=E-PORT-02@1
(send (port main z) -> z)
```

Eine leere Liste sagt nur, dass es eine Liste ist. Wovon, legt dann der Leser fest; tut er es auch nicht, fehlt beiden zusammen ein Typ ([[TYPE-13]], [[TYPE-29]]):

```fuga clean open=signatures
(send [] -> p)
(port main p :init [2])
```

```fuga finding=E-TYP-01@1
(send [] -> p)
(port main p :init [])
```

Ein Eingang `:from main` hat denselben Typ:

```fuga finding=E-TYP-09@1
(defisland a :tick 60 :in [(p Int :from main :init 0)] :out [(n Int :init 0)] (send p -> n))
(send (port main p :init "a") -> p)
```

Steht im `send` ein Loch, sagt es den Typ nicht. Dass es einer ist, steht trotzdem fest, und was darum bei keinem Inhalt passt, meldet der Prüfer ([[TYPE-35]]):

```fuga finding=E-TYP-09@3 unfinished=1
(send _ -> z)
(let [a (+ 1 (port main z :init 0))]
  (not (port main z :init 0)))
```

```fuga finding=E-TYP-06@2,E-TYP-07@2 unfinished=3
(defisland a :tick 60 :out [(n Int :init 0)]
  (send (+ (count (port main p :init [2])) (port main p :init 0)) -> n))
(send _ -> p)
(port a n)
```

```fuga finding=E-TYP-07@2 unfinished=3
(defisland a :tick 60 :out [(n Int :init 0)]
  (send (+ (fold 0 (port main p :read :all) (fn [s x] (+ s (count x)))) (port main p :init 0)) -> n))
(send _ -> p)
(port a n)
```

```fuga finding=E-TYP-06@1 unfinished=2
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :init [2])) -> n))
(send (if true 1 _) -> p)
(port a n)
```

Ebenso zwei Eingänge, die einen anderen Typ nennen:

```fuga finding=E-TYP-09@2 unfinished=3
(defisland a :tick 60 :in [(p Int :from main :init 0)] :out [(n Int :init 0)] (send p -> n))
(defisland b :tick 60 :in [(p String :from main :init "a")] :out [(m String :init "")] (send p -> m))
(send _ -> p)
```

Was das Modell an einem Ausgang von `main` nicht prüfen kann, hält es auch hier an ([[PORT-17]]):

```fuga clean open=signatures unfinished=1
(send _ -> p)
(count (port main p :init [1 2]))
```

Hinter `:read` lässt ein Loch offen, ob der Leser einen Wert oder die Events liest ([[FIND-17]]); welchen Typ sie haben, sagt der Ausgang trotzdem:

```fuga clean value=_ unfinished=2 effects=0->z ticks=1
(send (port main z :init 0) -> z)
(count (port main z :read _ :init 0))
```

```fuga finding=E-TYP-09@2 unfinished=2
(send (port main z :init 0) -> z)
(not (port main z :read _ :init 0))
```

Passt alles zusammen, bleibt das Programm ohne Befund:

```fuga clean value=1 ticks=1 unfinished=1
(send _ -> z)
(+ 1 (port main z :init 0))
```

Senden sie eine Funktion, hält das Modell an wie bei einem Port einer Island mit einem Funktionstyp ([[PORT-17]], Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
(send (fn [] 1) -> p)
```

```python
def main_sends_a_function(t):
    """An output of main has the type of what is sent to it: a function type stops the model as at any port (PORT-17)."""
    for name, typ in t.facts.notes.get('main-port-types', {}).items():
        if has_function(typ):
            leave_open(t.facts, 'signatures', f'der Ausgang {name} von main hat einen Funktionstyp')


AT_LAST.append(main_sends_a_function)
```
