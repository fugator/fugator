---
type: rule
id: PURE-13
title: "Ausdrücke in Deklarationen"
status: decided
decisions:
  - "[[ADR-0042]]"
  - "[[ADR-0080]]"
diagnostic: E-REIN-03
---
# PURE-13 Ausdrücke in Deklarationen

> Was in einem Ausdruck oder Delegate einer Deklaration nicht rein ist, ist `E-REIN-03`, außer im Körper einer Deklaration mit eigener Island (`Test … :run`).

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Ausdrücke und Delegates in Deklarationen, außer dem Körper einer Deklaration mit eigener Island (`Test … :run`): E-REIN-03 (F35).“, aus [[ADR-0042]]. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der dritte Punkt der Liste zu P1 ([[ADR-0042]]). `kern.md` 1.4: „Die Daten der Show-Deklarationen sind Werte, Ausdrücke und Delegates darin sind Programm (W8 Regel 3) und müssen rein sein“, mit der Ausnahme „der Körper einer Deklaration, die ihn in einer eigenen Island laufen lässt (`Test … :run`; Schreibweise an NM)“. Lesen bleibt erlaubt ([[FN-25]]), außer wo der Host die Deklaration außerhalb eines Ticks auswertet: Dort verlangt `kern.md` 9.1 sie umgebungsfrei, und ein Verstoß dort ist `E-FREI-01` ([[PURE-58]]).

F35 aus der Probe ohne seine Kopfzeilen: Der Satz verlangt E-REIN-03 am Aufruf von `smooth` in Zeile 2. Das Modell kennt `:gain` nicht:

```fuga open=library size=2x1
(Venue Studio
  (Output wand :display 1 :gain (smooth (control helligkeit) 0.2)))

(output wand (fill (rel 1.0) 0.5))
```

G03 aus der Probe: Der Körper von `Test … :run` läuft in einer eigenen Island und darf Zustand haben:

```fuga clean open=library
(Test glaettung-naehert-sich
  :ticks 120 :tick-rate 60
  :run    (smooth 1.0 0.2)
  :expect (fn [trace] (> (last trace) 0.99)))
```

Die Funktion in einem `Clip` einer `Timeline` ([[LINE-40]]) ist ein Delegate einer Deklaration, der im Tick rechnet: Lesen darf er, Zustand haben nicht. Als `fn` bekommt er auch dessen Code ([[PURE-09]]), am `prev` wie am Aufruf eines Operators mit Zustand:

```fuga finding=E-REIN-01@4,E-REIN-03@4,E-REIN-01@5,E-REIN-03@5
(defop glatt [(x Float)] -> Float (let [y (* 0.5 (+ x (prev y x)))] y))
(Timeline stueck
  (Track licht
    (Clip (fn [t] (let [x (+ 1.0 (prev x 0.0))] x)) 0:00)
    (Clip (fn [t] (glatt (seconds t))) 0:10)))
1
```

```fuga clean value=0.5
(Control hell :default 0.5)
(Timeline stueck (Track licht (Clip (fn [t] (control hell)) 0:00)))
(track stueck.licht (seconds 1.0) :else 0.0)
```

An einer Wirkung darin hält das Modell an wie in jedem `fn` (Kasten `effect-purity` in [[62-effects]]).

## Modell

Welche Delegates einer Deklaration im Tick rechnen, sagen die Kapitel der Deklarationen; was der Host außerhalb eines Ticks auswertet, prüft [[PURE-58]]. An den Deklarationen, die das Modell nicht kennt, hält es an (Kasten `pure-places` in [[53-purity]]).

```python
DELEGATES = []            # functions(facts) -> the delegates of declarations that compute in a tick (chapter 95)


def state_within(delegates, facts):
    """What FN-02, FN-12 and FN-13 find in the fns at these places."""
    only = replace(facts, notes={**facts.notes, 'fns': [(f, o) for f, o in facts.notes.get('fns', []) if f.path in delegates]})
    return [*state_in_fn(only), *reading_call_in_branch_of_fn(only), *stateful_call_in_fn(only)]


@rule('PURE-13')
def state_in_a_declaration(facts):
    for f in state_within({fn.path for fns in DELEGATES for fn in fns(facts)}, facts):
        yield Finding('E-REIN-03', f.line, 'ein Delegate in einer Deklaration hat keinen eigenen Zustand')
```
