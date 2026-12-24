---
type: rule
id: PORT-34
title: "Der Typ eines Ausgangs von main"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`main_port_type` in [[PORT-35]]: Der Typ eines Ausgangs von `main` ist der des ersten `send` an ihn"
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
