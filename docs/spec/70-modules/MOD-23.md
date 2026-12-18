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

Ebenso ein Ziel mit Vorsatz, wenn `fx` keine Island dieses Namens trägt:

```fuga finding=E-NAME-07@3
(module haupt)
(use fx :as x)
(send 1 -> x/p)
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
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
