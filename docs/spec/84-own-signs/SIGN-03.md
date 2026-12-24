---
type: rule
id: SIGN-03
title: "Je Zeichen und Typen eine Festlegung"
status: decided
diagnostic: E-NAME-02
decisions:
  - "[[ADR-0130]]"
---
# SIGN-03 Je Zeichen und Typen eine Festlegung

> Legen zwei `defop` dasselbe Rechenzeichen für dieselben Typen fest, meldet der Prüfer `E-NAME-02` an der zweiten Definition, und stehen sie in verschiedenen Modulen, an beiden.

Satz N4 zu Karte 2 ([[ADR-0130]]). Zweimal in einem Modul:

```fuga finding=E-NAME-02@3
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(defop + [(a Meter) (b Meter)] -> Meter a)
```

Bei dreien bekommt jede spätere einen Befund, und auf den Typ des Ergebnisses kommt es nicht an:

```fuga finding=E-NAME-02@3,E-NAME-02@4
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(defop + [(a Meter) (b Meter)] -> Float a.wert)
(defop + [(x Meter) (y Meter)] -> Meter y)
```

In zwei Modulen, die `Meter` aus einem dritten haben:

```fuga finding=E-NAME-02@7,E-NAME-02@11
(module haupt)
(use a b)
;; ---
(module a)
(use geo)
; hier legt a das Zeichen fest
(defop + [(x Meter) (y Meter)] -> Meter x)
;; ---
(module b)
(use geo)
(defop + [(x Meter) (y Meter)] -> Meter y)
;; ---
(module geo)
(defrecord Meter (wert Float))
```

Die Typen zählen in ihrer Reihenfolge. `Float` mal `Meter` und `Meter` mal `Float` sind zwei Festlegungen, und beide gelten (P1):

```fuga clean value=14.0
(defrecord Meter (wert Float))
(defop * [(k Float) (m Meter)] -> Meter (Meter :wert (* k m.wert)))
(defop * [(m Meter) (k Float)] -> Meter (Meter :wert (* k m.wert 2.0)))
(let [a (* 2.0 (Meter :wert 1.0))
      b (* (Meter :wert 3.0) 2.0)]
  (+ a.wert b.wert))
```

Das `-` mit einem Parameter und das mit zweien sind auch zwei:

```fuga clean value=3.0
(defrecord Meter (wert Float))
(defop - [(a Meter)] -> Meter (Meter :wert (- a.wert)))
(defop - [(a Meter) (b Meter)] -> Meter (Meter :wert (- a.wert b.wert)))
(let [m (- (Meter :wert 1.0) (- (Meter :wert 2.0)))]
  m.wert)
```

Zwei Module dürfen je einen Typ `Punkt` haben; es sind zwei Typen ([[MOD-01]]), und jeder hat sein `+`:

```fuga clean value=5.0
(module haupt)
(use a :as a)
(use b :as b)
(+ (a/zwei) (b/zwei))
;; ---
(module a)
(defrecord Punkt (x Float))
(defop + [(p Punkt) (q Punkt)] -> Punkt (Punkt :x (+ p.x q.x)))
(defop zwei [] -> Float (let [p (+ (Punkt :x 1.0) (Punkt :x 1.0))] p.x))
;; ---
(module b)
(defrecord Punkt (x Float))
(defop + [(p Punkt) (q Punkt)] -> Punkt (Punkt :x (+ p.x q.x 1.0)))
(defop zwei [] -> Float (let [p (+ (Punkt :x 1.0) (Punkt :x 1.0))] p.x))
```

## Modell

```python
@rule('SIGN-03')
def sign_twice(facts):
    signs = [(node, b) for node, b in facts.notes.get('defop-names', []) if is_sign(b.name) and b.name[1:] != '()'] if facts.modules else []
    for i, (node, b) in enumerate(signs):
        same = [other for other, o in signs if o.name == b.name]
        if same[0] is not node or any(module_of(other, facts) is not module_of(node, facts) for other in same):
            yield Finding('E-NAME-02', node.line, f'{written_sign(b.name)} ist im Programm schon festgelegt')
```
