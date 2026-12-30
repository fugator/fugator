---
type: rule
id: MOD-24
title: "Einen Namen mit Vorsatz bindet nichts"
status: decided
diagnostic: E-NAME-04
decisions:
  - "[[ADR-0073]]"
---
# MOD-24 Einen Namen mit Vorsatz bindet nichts

> Einen Namen mit Vorsatz bindet kein `let`, kein Parameter und keine Definition; sonst meldet der Prüfer `E-NAME-04`.

N24 zu F6, Karte 6 ([[ADR-0073]]).

Heute ist `l/glow` ein gewöhnlicher Name, und das Programm ergibt 1.5; nach dem Satz nicht mehr:

```fuga finding=E-NAME-04@1
(let [l/glow 1.5] l/glow)
```

Ein Parameter:

```fuga finding=E-NAME-04@1
(defop f [(a/b Float)] -> Float a/b)
(f 1.0)
```

Ein `defop`:

```fuga finding=E-NAME-04@1
(defop a/f [] -> Float 1.0)
(a/f)
```

Auch einer, der nicht auf oberster Ebene steht, und auch wo etwas anderes ohne Vorsatz so heißt:

```fuga finding=E-NAME-04@2
(Trigger P)
(let [y/P 1] 1)
```

```fuga finding=E-FORM-04@2,E-NAME-04@2
(use fx :as x)
(let [z 1] (defop y/f [] -> Int 1))
;; ---
(module fx)
(Control f :default 1)
```

Auch wo der Vorsatz der eines `use` ist, sei es ein Modul der Bibliothek oder eines des Programms:

```fuga finding=E-NAME-04@2
(use core :as x)
(let [x/pi 5] pi)
```

```fuga finding=E-NAME-04@2
(use fx :as x)
(defop f [(x/glow Float)] -> Float 1.0)
(f 1.5)
;; ---
(module fx)
(defop glow [] -> Float 2.5)
```

Ein Parameter mit Namen schreibt den Vorsatz auch in sein Schlüsselwort:

```fuga finding=E-NAME-04@2
(use core :as x)
(defop f [:x/pi (x/pi Int :default 3)] -> Int 1)
(f)
```

Und ein Muster und ein `for-each`, die ihren Namen ebenso binden wie ein `let`:

```fuga finding=E-NAME-04@2
(use core :as x)
(match (Some 5) ((Some x/pi) 1) (_ 0))
```

```fuga finding=E-NAME-04@2
(use core :as x)
(for-each [x/pi [5]] 1)
```

```fuga finding=E-NAME-04@2
(use core :as x)
(xfade (Some 1.0) :time 1.0 :inactive :freeze ((Some x/pi) 1.0) (_ 0.5))
```

Auch in einem `fn` und in der Methode einer Instanz:

```fuga finding=E-NAME-04@2
(use core :as x)
(let [f (fn [x/pi] 1)] (f 5))
```

```fuga finding=E-NAME-04@3
(use core :as x)
(definterface Glatt [t] (glatt [(a t)] -> t))
(instance Glatt Float (glatt [x/pi] 7.0))
(glatt 2.0)
```

Gebunden ist damit nichts: `pi` meint weiter den Wert der Bibliothek, und dass daneben eine Bindung `pi` heißt, ist kein zweiter Befund:

```fuga finding=E-NAME-04@2
(use core :as x)
(let [a (+ pi 1.0) x/pi "s"] a)
```

```fuga finding=E-NAME-04@2
(use core :as x)
(let [f (fn [x/pi pi] pi)] (f 5 6))
```

```fuga finding=E-NAME-04@2
(use core :as x)
(defop f [(x/pi Int) (pi Int)] -> Int pi)
(f 1 2)
```

Auch ein Eingang bindet seinen Namen im Körper der Island ([[PORT-20]]); `x/pi` und `pi` sind auch dort nicht ein Name zweimal ([[PORT-02]]):

```fuga finding=E-NAME-04@3
(use core :as x)
(defisland a :tick 60
  :in [(x/pi Float :init 1.0) (pi Float :init 2.0)]
  :out [(n Float :init 0.0)] (send 2.0 -> n))
(port a n)
```

```fuga finding=E-NAME-04@4
(module haupt)
(use fx :as f)
(defisland a :tick 60 :out [(glow Int :init 0)] (send 2 -> glow))
(defisland welt :tick 60 :in [(f/glow Int :from a)] :out [(n Int :init 0)] (send 3 -> n))
(port welt n)
;; ---
(module fx)
(defop glow [] -> Int 1)
```

Nur wo der Name gebunden wird, steht der Befund, nicht wo er steht, um etwas zu nennen:

```fuga clean value=5.0
(use fx :as x)
(let [glow 2.5] (+ glow (x/glow)))
;; ---
(module fx)
(defop glow [] -> Float 2.5)
```

In einer Form, in der der Prüfer nichts prüft ([[FIND-10]]), steht der Befund nicht:

```fuga finding=E-FORM-03@1
(let (count (defop a/f [] -> Float 1.0)) 1)
(not (a/f))
```

Auch ein Record, ein Enum und ein Interface nicht. Mit `x` beginnt der Name zudem klein:

```fuga finding=E-NAME-04@1,E-NAME-04@1
(defenum x/Ort (Hier) (Dort))
1
```

```fuga finding=E-NAME-04@1,E-NAME-04@1
(definterface x/Hell [t] (hell [(x t)] -> Int))
1
```

```fuga finding=E-NAME-04@1,E-NAME-04@1
(defrecord x/Ort (a Int))
1
```

Mit einem großen Vorsatz bleibt der eine Fehler:

```fuga finding=E-NAME-04@1
(defenum F/Ort (Hier) (Dort))
1
```

## Modell

Ein Name ohne Vorsatz lässt sich binden:

```fuga clean value=1.5
(let [glow 1.5] glow)
```

```python
@rule('MOD-24')
def prefix_bound(facts):
    named = [(b.name, b.line, node_at(facts, b.place)) for b in facts.bindings]
    named += [(name.text, line, form) for name, kind, enum, line in type_names_of(facts) if kind != 'case'
              for form in [node_at(facts, name.path[:-1])] if form.items[0].text != 'defrecord']                 # the own name of an enum or an interface no expression uses: it has no binding
    for name, line, form in named:
        if (is_prefixed(name) or name.startswith(';')) and not unchecked(form, facts, False):
            yield Finding('E-NAME-04', line, 'einen Namen mit Vorsatz bindet nichts')
```
