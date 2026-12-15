---
type: rule
id: DEFOP-30
title: "Ein benannter Parameter ist Pflicht, außer mit Vorgabe"
status: decided
source: "K1 Regel 6"
decisions:
  - "[[ADR-0063]]"
implementation: "`param_parts` in [[52-defop]] und `call_with` in [[54-types]], der Befund in [[DEFOP-34]]"
---
# DEFOP-30 Ein benannter Parameter ist Pflicht, außer mit Vorgabe

> Ein benannter Parameter ist Pflicht, außer er trägt einen Vorgabewert: `:wobble (wobble Float :default 0.0)` (N11).

Z1.22 ([[ADR-0063]]). Ohne Vorgabe fehlt `k` am Aufruf, `E-AUFRUF-01` ([[DEFOP-34]]):

```fuga finding=E-AUFRUF-01@2
(defop f [(x Float) :k (k Float)] -> Float (+ x k))
(f 1.0)
```

```fuga finding=E-AUFRUF-01@2
(defop f [(x Int) :k (k Int)] -> Int x)
(f 1)
```

Mit `k` ist der Wert 3.0:

```fuga clean value=3.0
(defop f [(x Float) :k (k Float)] -> Float (+ x k))
(f 1.0 :k 2.0)
```

Die Vorgabe heißt `:default`; eine andere Angabe am Parameter ist eine falsche Schreibweise, `E-FORM-03` ([[FORM-01]]):

```fuga finding=E-FORM-03@1
(defop f [(x Float) :k (k Float :else 0.0)] -> Float x)
(f 1.0)
```

Mehrere benannte Parameter stehen hintereinander, mit Vorgabe und ohne; der Wert ist 3.0:

```fuga clean value=3.0
(defop f [(x Float) :k (k Float) :m (m Float :default 1.0)] -> Float (+ x (+ k m)))
(f 1.0 :k 1.0)
```

Ein Schlüsselwort ohne Klammer dahinter und ein Parameter mit drei Teilen ohne Schlüsselwort davor sind keine der beiden Schreibweisen, `E-FORM-03`:

```fuga finding=E-FORM-03@1
(defop f [(x Float) :k] -> Float x)
(f 1.0)
```

```fuga finding=E-FORM-03@1
(defop f [(x Float 1.0) (y Float)] -> Float y)
(f 1.0 2.0)
```

Im Körper hat ein benannter Parameter seinen Typ, und die Vorgabe muss zu ihm passen ([[TYPE-04]]); beides ist hier nicht so, `E-TYP-09`:

```fuga finding=E-TYP-09@1
(defop f [(x Float) :k (k Int :default 1)] -> Float (+ x k))
(f 1.0)
```

```fuga finding=E-TYP-09@1
(defop f [(x Float) :k (k Float :default true)] -> Float (+ x k))
(f 1.0)
```

Eine Vorgabe darf ein Funktionswert sein; der Wert ist 3.0:

```fuga clean value=3.0
(defop f [(x Float) :g (g (Fn [Float] Float) :default (fn [y] (* y 2.0)))] -> Float (g x))
(f 1.5)
```

Was ohne Argument gilt, sagt [[DEFOP-33]].
