---
type: rule
id: BYPASS-03
title: "Ohne ersten Eingang"
status: decided
decisions:
  - "[[ADR-0132]]"
implementation: "`first_input` in [[BYPASS-02]]; den Befund gibt [[FORM-01]]"
---
# BYPASS-03 Ohne ersten Eingang

> Hat, was in einem `bypass` steht, keinen ersten Eingang, ist es `E-FORM-03`.

Satz S3 ([[ADR-0132]]). Einen ersten Eingang haben ein Aufruf mit einem positionellen Argument, auch als Kette geschrieben, ein `for-each` und ein `bypass`, in dem etwas mit einem steht ([[BYPASS-02]]). Jede andere Form hat keinen, auch wenn ein Ausdruck in ihr vorne steht:

```fuga finding=E-FORM-03@1
(bypass true (let [n (+ (prev n 0) 1)] n))
```

```fuga finding=E-FORM-03@1
(bypass true (if true 1 2))
```

```fuga finding=E-FORM-03@1
(let [a 1] (bypass true (every-when true a)))
```

Ein Name und ein Wert sind kein Aufruf, und ein Aufruf ohne Argument hat nichts, das durchlaufen könnte:

```fuga finding=E-FORM-03@1
(let [a 1] (bypass true a))
```

```fuga finding=E-FORM-03@2
(defop eins [] -> Int 1)
(bypass true (eins))
```

Ein benanntes Argument ist nicht positionell:

```fuga finding=E-FORM-03@2
(defop k [:a (a Int :default 1)] -> Int a)
(bypass true (k :a 2))
```

Vorne in `port`, `control`, `stored`, `Save`, `fired?` und `output` steht der Name einer Island, eines Controls, eines Stored, eines Triggers oder eines Ausgangs. Ein Name ist kein Eingang:

```fuga finding=E-FORM-03@2
(Control c :default 0.0)
(bypass true (control c))
```

```fuga finding=E-FORM-03@2
(Trigger leeren)
(bypass true (fired? leeren))
```

```fuga finding=E-FORM-03@2
(Stored s :type Int :else 0)
(do (bypass true (Save s 2)) (stored s))
```

Bindet das Programm einen dieser Namen selbst, ist es ein Aufruf wie jeder andere:

```fuga clean value=1
(let [stored (fn [a b] (+ a b))] (bypass true (stored 1 2)))
```

Und geschrieben ist es immer mit genau einer Bedingung und einem Aufruf:

```fuga finding=E-FORM-03@1
(bypass (+ 1 2))
```

```fuga finding=E-FORM-03@1
(bypass true (+ 1 2) (+ 3 4))
```

Stehen zwei ineinander und beiden fehlt der Eingang, gibt es einen Befund:

```fuga finding=E-FORM-03@1
(bypass true (bypass false 3))
```
