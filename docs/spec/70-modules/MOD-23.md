---
type: rule
id: MOD-23
title: "x/name ohne passendes :as"
status: decided
diagnostic: E-NAME-07
decisions:
  - "[[ADR-0073]]"
---
# MOD-23 x/name ohne passendes :as

> Nennt kein `use` dieses Moduls `:as x`, oder trägt das Modul mit `:as x` keinen öffentlichen Namen `name`, meldet der Prüfer `E-NAME-07`.

N23 zu F6, Karte 6 ([[ADR-0073]]).

`fx` hat keinen Namen `nichts`:

```fuga finding=E-NAME-07@3
(module haupt)
(use fx :as f)
(f/nichts 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Kein `use` nennt `:as fx`:

```fuga finding=E-NAME-07@3
(module haupt)
(use fx)
(fx/glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Ebenso in den Grenzen eines Controls:

```fuga finding=E-NAME-07@3
(module haupt)
(use teile)
(Control h :default 0.5 :range [(teile/null) 1.0])
;; ---
(module teile)
(defop null [] -> Float 0.0)
```

Dabei bleibt es, wenn ein Modul eine Island `y` trägt oder das eigene einen `defop` `f`, auch wo eine Bindung ihn verdeckt: Der Name mit Vorsatz meint nichts davon.

```fuga finding=E-NAME-07@3
(module haupt)
(use b)
(l/y 1)
;; ---
(module b)
(defisland y :tick 60 :out [(o Int :init 0)] (send 1 -> o))
```

```fuga finding=E-NAME-07@2
(defop f [(x Int)] -> Int x)
(let [f (fn [x] 2)] (x/f true))
```

Was an einem solchen Namen hängt, ist wie ein Loch ([[FIND-12]]): Ob eine Instanz zu ihrem Interface passt, ob es sie schon gibt und ob ein Typ eine hat, zeigt erst die Reparatur.

```fuga finding=E-NAME-07@3,E-NAME-07@4,E-NAME-07@5
(module haupt)
(use formen :as f)
(instance f/Flaeche Int (inhalt [x] true))
(instance f/Flaeche Int (inhalt [x] 2.0))
(f/inhalt 1)
;; ---
(module formen :private [Flaeche])
(definterface Flaeche [t] (inhalt [(x t)] -> Float))
```

```fuga finding=E-NAME-07@3
(module haupt)
(use formen :as f)
(defop doppelt [(x t)] -> Int :where [(f/Flaeche t)] 1)
(doppelt 1)
;; ---
(module formen :private [Flaeche])
(definterface Flaeche [t] (inhalt [(x t)] -> Float))
```

`helfer` ist privat in `fx` ([[MOD-26]]):

```fuga finding=E-NAME-07@3
(module haupt)
(use fx :as f)
(f/helfer 1.0)
;; ---
(module fx :private [helfer])
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Auch ohne Module:

```fuga finding=E-NAME-07@1
(l/glow 1.0)
```

In einem Aufruf eines solchen Namens liest der Prüfer nichts weiter; der Befund steht am Namen.

## Modell

Trägt `fx` den Namen, meint `f/glow` den `glow` aus `fx`:

```fuga clean value=5.0
(module haupt)
(use fx :as f)
(f/glow 1.0)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

Ebenso ein Ziel mit Vorsatz, wenn `fx` keine Island und keine Deklaration dieses Namens trägt, auch wo ein `defop` dort so heißt: Ein eigener Ausgang trägt keinen Vorsatz.

```fuga finding=E-NAME-07@3
(module haupt)
(use fx :as x)
(send 1 -> x/p)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

```fuga finding=E-NAME-07@3
(module haupt)
(use fx :as x)
(send 1 -> x/glow)
;; ---
(module fx)
(defop glow [(x Float)] -> Float (+ x 0.5))
```

Trägt `pult` den Namen nicht, steht der Befund auch dort allein, wo das Programm unter ihm liest, speichert oder sendet; dass es kein Control, keinen Trigger, kein `Stored` und kein Ziel dieses Namens gibt, folgt daraus und ist keine eigene Meldung:

```fuga finding=E-NAME-07@4,E-NAME-07@5,E-NAME-07@6,E-NAME-07@7,E-NAME-07@7
(module haupt)
(use pult :as p)
(let [v 1.0]
  (Save p/a v)
  (send v -> p/b)
  (if (fired? p/c) 0.0
    (+ (control p/d) (stored p/a))))
;; ---
(module pult)
(defop eins [] -> Int 1)
```

```fuga finding=E-NAME-07@3,E-NAME-07@4
(module haupt)
(use pult :as p)
(defop melde [(x Int)] -> Unit (send x -> p/b))
(defisland i :tick 60 :out [(n Int :init 0)] (send 1 -> p/b))
(melde (port i n))
;; ---
(module pult)
(defop eins [] -> Int 1)
```

Trägt `pult` ihn, aber nur als `defop`, sieht das Modul den Namen, und es gibt kein Control, keinen Trigger und kein `Stored`, das so heißt ([[PORT-18]], [[SRC-21]], [[STORE-13]]):

```fuga finding=E-PORT-03@4,E-QUELLE-03@3,E-SPEICHER-02@4
(module haupt)
(use pult :as p)
(if (fired? p/eins) 0
  (+ (control p/eins) (stored p/eins)))
;; ---
(module pult)
(defop eins [] -> Int 1)
```

```python
@rule('MOD-23')
def prefix_unknown(facts):
    return forced_findings(facts, 'E-NAME-07', True)


def waits_for_prefix(name, scope):
    """A call of a name with a prefix that nothing binds and that names nothing in the program: MOD-23 reports it, or
    the prefix names a module of the library or one that is neither in the program nor in the library (MOD-46); the
    checker reads nothing under it."""
    return is_prefixed(name)


WAITING.append(waits_for_prefix)
WAITING_TYPES.append(is_prefixed)                 # a type with a prefix: the typing reads nothing at it
```
