---
type: rule
id: STATES-04
title: "Ein Enum"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-TYP-09
implementation: "`type_states` in [[94-states]]"
---
# STATES-04 Ein Enum

> `start` und jedes Ziel haben denselben Typ, ein Enum, sonst ist es der Fehler zweier Zweige eines `if`.

Der zweite Teil von S3 des Pakets ([[ADR-0145]], Karte 1). Den Fehler zweier Zweige sagt [[TYPE-04]]:

```fuga finding=E-TYP-09@2
(defenum Z (A) (B))
(states (A) ((A) (to 3 :when true)))
```

```fuga finding=E-TYP-09@1
(states 1 (_ (to 2 :when true)))
```

Ist ein Ziel falsch, ist nur das der Fehler, und nicht auch, wo der Wert gebraucht wird ([[TYPE-25]]):

```fuga finding=E-TYP-09@4
(defenum Z (A) (B))
(+ 1
  (states (A)
    ((A) (to 3 :when true))))
```

Auch ein Enum der Bibliothek ist eines:

```fuga clean value=false,true,true
(is (states (None) ((None) (to (Some 1) :when true))) Some)
```

Eine Funktion steckt darin nicht, denn ein `states` hält seinen Zustand in einer Zelle ([[FN-27]]). Der Fehler steht an jedem Zustand, der eine mitbringt:

```fuga finding=E-FUNKTION-02@2,E-FUNKTION-02@3
(let [z (states
          (Some (fn [x] (+ x 1)))
          (_ (to (Some (fn [x] (+ x 2))) :after 0.05)
             (to (None) :after 1.0)))]
  (match z ((Some f) (f 1)) ((None) 0)))
```

```fuga finding=E-FUNKTION-02@3
(states
  (None)
  (_ (to (Some (fn [x] true)) :after 0.05)))
```

Zeigt erst ein Aufruf oder ein `if`, dass eine darin steckt, steht er dort:

```fuga finding=E-FUNKTION-02@4
(let [f (fn [x] (Some x))]
  (states
    (None)
    (_ (to (f (fn [y] true)) :after 0.05))))
```

```fuga finding=E-FUNKTION-02@3
(states
  (None)
  (_ (to (if (< 1 2) (Some (fn [x] true)) (None))
         :after 0.05)))
```

Zeigt es erst der Gebrauch, steht er am `start`:

```fuga finding=W-HINWEIS-29@1,E-FUNKTION-02@2
(let [z (states
          (None)
          (_ (to (None) :after 0.05)))]
  (match z ((Some f) (f 1)) ((None) 0)))
```

Eine Funktion selbst ist kein Enum, und das ist der einzige Fehler:

```fuga finding=E-TYP-09@1
(let [f (states (fn [x] (+ x 1.0)) (_ (to (fn [x] x) :after 0.05)))]
  (f 1.0))
```

Das Muster einer Gruppe und das hinter `back-to` haben den Typ der Zustände, das hinter `:on` den der Events; ein Fall eines anderen Typs ist der Fehler von [[MATCH-04]]:

```fuga finding=E-MUSTER-02@4,E-MUSTER-02@5,E-MUSTER-02@6
(defenum Z (A) (B))
(defenum T (Go))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(states (A) :events (port pult op) ((Go) (to (B) :when true))
  ((A) (to (B) :on (B)))
  ((B) (back-to (Go) :when true) (to (A) :when true)))
```

Hinter `:events` stehen Events, hinter `:after` ein `Float` und hinter `:when` ein `Bool`:

```fuga finding=E-TYP-09@2,E-TYP-09@4,E-TYP-09@5
(defenum Z (A) (B))
(states (A) :events 3
  ((A) (to (B)
         :after (seconds 1.0)
         :when 1)))
```
