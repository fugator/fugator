---
type: rule
id: MOD-12
title: "Zwei use bringen denselben Namen"
status: decided
diagnostic: E-NAME-06
decisions:
  - "[[ADR-0073]]"
---
# MOD-12 Zwei use bringen denselben Namen

> Bringen zwei `use` denselben Namen ohne Vorsatz, und definiert das Modul ihn nicht selbst, meldet der Prüfer jeden Gebrauch dieses Namens ohne Vorsatz mit `E-NAME-06`.

N12 zu F3, Karte 3 ([[ADR-0073]]).

`glow` kommt aus `fx` und aus `licht`:

```fuga finding=E-NAME-06@3
(module haupt)
(use fx licht)
(glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
;; ---
(module licht)
(defop glow [(x Float)] -> Float (+ x 0.5))
```

Wer den Namen nicht schreibt, bekommt keinen Befund:

```fuga clean value=10.0
(module haupt)
(use fx licht)
(helfer 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
;; ---
(module licht)
(defop glow [(x Float)] -> Float (+ x 0.5))
```

Ebenso ein Fall: `a` und `b` haben je ein Enum mit `(Pause)` (F5). Er steht in Zeile 3 zweimal, als Ausdruck und im Muster, und jede Stelle bekommt ihren Befund ([[FIND-05]]):

```fuga finding=E-NAME-06@3,E-NAME-06@3
(module haupt)
(use a b)
(match (Pause) ((Pause) 1) (_ 2))
;; ---
(module a)
(defenum OpCmd (Go) (Pause))
;; ---
(module b)
(defenum Betrieb (Aus) (Pause))
```

Ein Eingang bindet seinen Namen für Werte, nicht für Typen ([[PORT-20]], [[MOD-13]]); im Kopf steht kein Befund, hinter `(List` einer:

```fuga finding=E-NAME-06@4
(module haupt)
(use a b)
(defisland welt :tick 60 :in [(K Int :init 0)] :out [(n Int :init 0)]
  (send (count (list (List K))) -> n))
(port welt n)
;; ---
(module a)
(defrecord K (x Int))
;; ---
(module b)
(defrecord K (x Int))
```

Ein eigenes Rechenzeichen ist kein Name; zwei Module dürfen `+` für verschiedene Typen festlegen ([[SIGN-02]]).

## Modell

```python
@rule('MOD-12')
def brought_twice(facts):
    return forced_findings(facts, 'E-NAME-06', False)
```
