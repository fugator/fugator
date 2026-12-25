---
type: rule
id: REWRITE-04
title: "`hold-when` anders geschrieben"
status: decided
decisions:
  - "[[ADR-0113]]"
diagnostic: E-FORM-03
implementation: "`scan_hold_when` schreibt es zu den falsch geschriebenen Formen; den Befund meldet [[FORM-01]] (`malformed_form`)"
---
# REWRITE-04 `hold-when` anders geschrieben

> Anders geschrieben ist `hold-when` `E-FORM-03`.

Satz N39 zu P11 ([[ADR-0113]]). Anders heißt: anders als `(hold-when c k :init start)` ([[REWRITE-03]]).

```fuga clean value=0,0,3
(let [t (+ (prev t 0) 1)]
  (hold-when (< 2 t) t :init 0))
```

Der Startwert ist Pflicht, und das Wort davor auch:

```fuga finding=E-FORM-03@2
(let [t (+ (prev t 0) 1)]
  (hold-when (< 2 t) t))
```

```fuga finding=E-FORM-03@2
(let [t (+ (prev t 0) 1)]
  (hold-when (< 2 t) t 0))
```

```fuga finding=E-FORM-03@2
(let [t (+ (prev t 0) 1)]
  (hold-when (< 2 t) t :start 0))
```

```fuga finding=E-FORM-03@2
(let [t (+ (prev t 0) 1)]
  (hold-when (< 2 t) t :init 0 1))
```

Was in einem falsch geschriebenen steht, prüft der Prüfer für sich ([[FIND-09]]):

```fuga finding=E-FORM-03@1,E-TYP-09@1
(hold-when (+ 1 true) 1)
```

In der Bedingung kann ein anderes stehen. Hier hält das innere ab dem dritten Tick fest, dass `t` im zweiten 2 war:

```fuga clean value=0,2,3,4
(let [t (+ (prev t 0) 1)]
  (hold-when (hold-when (< t 3) (= t 2) :init false) t :init 0))
```

Bindet ein `let` in ihm das Wort, meint es dort die Bindung ([[LET-11]]), gleich was dahinter steht:

```fuga finding=E-AUFRUF-01@2
(hold-when
  (let [hold-when (fn [a b] (= a b))] (hold-when 1 2 :init 0)) 1 :init 0)
```

In einer Pipe steht `hold-when` nicht, wie jede Form außer `for-each` ([[DEFOP-32]]):

```fuga finding=E-FORM-03@1
(|> true (hold-when 1 :init 0))
```

## Modell

Jedes richtig geschriebene `hold-when`, das keine Bindung verdeckt, hat der Leser schon ausgeschrieben (`written_out`); was der Prüfer noch trifft, ist anders geschrieben. Nur für `written_out` selbst liest er auch ein richtiges, damit er sieht, was darin verdeckt ist.

```python
@scanner('hold-when')
def scan_hold_when(node, scope, owner, facts):
    if held(node) is None:
        facts.malformed.append((node.line, 'hold-when ist nicht als (hold-when c körper :init start) geschrieben'))
        return apart(node, node.items[1:], scope, owner, facts)
    for item in node.items[1:]:
        scan(item, scope, owner, facts)
```
