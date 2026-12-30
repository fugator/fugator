---
type: rule
id: STATES-35
title: "Keine Events in einem Zustand"
status: proposed
decisions:
  - "[[ADR-0174]]"
diagnostic: E-ZUSTAND-01
implementation: "`events_in_a_state` in [[STATES-35]]; sieht der Prüfer es dem Typ nicht an, hält das Modell in dem Tick an, in dem der Zustand Events aus einem früheren trägt (`Tick.value` in [[94-states]])"
---
# STATES-35 Keine Events in einem Zustand

> Steckt in einem Payload der Zustände eines `states` `(Events T)`, meldet der Prüfer `E-ZUSTAND-01`.

Die Antwort auf [[NR-245]] ([[ADR-0174]]). Events leben einen Tick (R7 in [[ADR-0145]]), und ein Zustand gilt länger; wer ihn läse, sähe denselben Tipp in jedem Tick wieder. Der Fehler steht an jedem Zustand, der sie mitbringt:

```fuga finding=E-ZUSTAND-01@5
(defenum T (Go))
(defisland pult :tick 60 :out [(op (Events T))] (send (Go) -> op))
(match (states (None)
         (_
           (to (Some (port pult op)) :when true)))
  ((None) 0) ((Some es) (count es)))
```

In einem eigenen Enum ebenso; `(Leer)` und `(Eins 1)` bringen keine mit:

```fuga finding=E-ZUSTAND-01@6,E-ZUSTAND-01@7
(defenum T (Go))
(defenum Z (Leer) (Eins Int) (Voll (Events T)))
(defisland pult :tick 60 :out [(op (Events T))] (send (Go) -> op))
(match (states (Leer)
         ((Leer) (to (Eins 1) :after 0.05))
         ((Eins n) (to (Voll (port pult op)) :after 0.05)
                   (to (if (> n 1) (Leer) (Voll (port pult op))) :after 0.1))
         ((Voll es) (to (Leer) :when (= (count es) 0))))
  ((Leer) 0) ((Eins n) n) ((Voll es) (count es)))
```

Auch tiefer im Payload, hier in einem Paar und in einem Record:

```fuga finding=E-ZUSTAND-01@3
(defenum T (Go))
(defisland pult :tick 60 :out [(op (Events T))] (send (Go) -> op))
(is (states (None) (_ (to (Some (pair 1 (port pult op))) :when true))) Some)
```

```fuga finding=E-ZUSTAND-01@4
(defenum T (Go))
(defrecord Tipps (es (Events T)))
(defisland pult :tick 60 :out [(op (Events T))] (send (Go) -> op))
(is (states (None) (_ (to (Some (Tipps :es (port pult op))) :when true))) Some)
```

Es zählt der Typ. Hat er einen solchen Fall, und kein Ziel nennt ihn, steht der Fehler am `start`:

```fuga finding=E-ZUSTAND-01@4,W-HINWEIS-29@2
(defenum T (Go))
(defenum Z (Leer) (Voll (Events T)))
(match (states
         (Leer)
         ((Leer) (to (Leer) :after 0.05)))
  ((Leer) 0) ((Voll es) (count es)))
```

Was ein Event mitbringt, darf der Zustand halten, auch den ganzen Wert, und ebenso, was man aus den Events rechnet:

```fuga clean value=0,2,2
(defenum T (Go Int))
(defisland pult :tick 60 :out [(op (Events T))] (send (Go 2) -> op))
(match (states (None) :events (port pult op) ((None) (to (Some t) :on t)))
  ((None) 0) ((Some (Go n)) n))
```

```fuga clean value=0,1,1
(defenum T (Go))
(defisland pult :tick 60 :out [(op (Events T))] (send (Go) -> op))
(match (states (None) (_ (to (Some (count (port pult op))) :when true)))
  ((None) 0) ((Some n) n))
```

Ist der Zustand gar kein Enum, ist nur das der Fehler ([[STATES-04]]):

```fuga finding=E-TYP-09@3
(defenum T (Go))
(defisland pult :tick 60 :out [(op (Events T))] (send (Go) -> op))
(states (port pult op) (_ (to (port pult op) :when true)))
```

Sieht der Prüfer dem Typ die Events nicht an, wie in einem Operator über jedem Typ, meldet er nichts, und das Modell hält an, wie an einem `prev` ([[PREV-13]]):

```fuga clean open=signatures ticks=3
(defenum T (Go))
(defisland pult :tick 60 :out [(op (Events T))] (send (Go) -> op))
(defop halt [(x t)] -> (Option t) (states (None) ((None) (to (Some x) :when true))))
(match (halt (port pult op)) ((None) 0) ((Some es) (count es)))
```

Hat noch ein anderes Enum einen Fall `Voll`, sagt `(Leer)`, welcher Typ es ist:

```fuga finding=E-NAME-02@3,E-ZUSTAND-01@5
(defenum T (Go))
(defenum Q (Voll))
(defenum Z (Leer) (Voll (Events T)))
(defisland pult :tick 60 :out [(op (Events T))] (send (Go) -> op))
(states (Leer) ((Leer) (to (Voll (port pult op)) :after 0.05)))
```

## Modell

```python
@rule('STATES-35')
def events_in_a_state(facts):
    for node in facts.notes.get('states', []):
        t = typing(facts)
        cases = cases_of(seen(t.types.get(node.path, ANY), t), t) or {}
        holding = [case for case, payload in cases.items() if any(part.name == 'Events' for typ in payload for part in types_held(typ, t))]
        built = states_built(node)
        bringing = [e for e in built if written_case(e, cases, facts) in (None, *holding)] or built[:1]
        for line in sorted({t.origin(e).line for e in bringing if holding}):
            yield Finding('E-ZUSTAND-01', line, 'der Zustand trüge Events in einen späteren Tick; Events leben einen Tick')
```
