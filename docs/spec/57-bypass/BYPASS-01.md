---
type: rule
id: BYPASS-01
title: "Wofür `bypass` steht"
status: decided
decisions:
  - "[[ADR-0132]]"
---
# BYPASS-01 Wofür `bypass` steht

> `(bypass c e)` steht für `(let [x a] (if c x e′))`: `a` ist der erste Eingang von `e`, `e′` ist `e` mit `x` an dessen Stelle, und der Name `x` kommt sonst nirgends vor.

Satz S1 ([[ADR-0132]]); er gibt der Geste aus kern 7 Nr. 20 („der erste Eingang anstelle eines Ausdrucks gleichen Typs“) ihre Form und den Namen aus `nf-abschluss.md`, Abschnitt 5, Punkt 13. Was der erste Eingang ist, sagt [[BYPASS-02]]. Mit `c` wahr ist der Wert der erste Eingang, mit `c` falsch der des Aufrufs:

```fuga clean value=3.0
(bypass true (* 3.0 2.0))
```

```fuga clean value=6.0
(bypass false (* 3.0 2.0))
```

Der erste Eingang steht nur einmal da und rechnet einmal im Tick, ob überbrückt ist oder nicht; der Rest des Aufrufs rechnet nur mit `c` falsch. Was darin Zustand hat, friert ein, wie in jedem Zweig, der nicht läuft ([[IF-04]]). In Tick 3 kommt hier der `ton` durch, der dann 0.0 ist, und `hall` steht:

```fuga clean value=8.0,4.0,0.0,2.0,1.0
(defop hall [(x Float)] -> Float
  (let [s (max x (* 0.5 (prev s 0.0)))] s))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (bypass (= t 3) (hall ton)))
```

Einfrieren heißt also: was im überbrückten Aufruf steht. Ein Zähler darum herum rechnet weiter, mit dem ersten Eingang als Wert. Ist `(prev n 0)` der erste Eingang, bleibt er in Tick 3 stehen; ist es die 1, springt er:

```fuga clean value=1,2,2,3
(let [t (+ (prev t 0) 1)
      n (bypass (= t 3) (+ (prev n 0) 1))]
  n)
```

```fuga clean value=1,2,1,2
(let [t (+ (prev t 0) 1)
      n (bypass (= t 3) (+ 1 (prev n 0)))]
  n)
```

Weil es für ein `if` steht, haben der erste Eingang und das Ergebnis denselben Typ ([[IF-01]]). Hier geht `Int` hinein, und `Bool` kommt heraus:

```fuga finding=E-TYP-09@1
(bypass true (< 1 2))
```

Eine Zahl ohne Punkt nimmt den Typ an, den der Aufruf an dieser Stelle braucht ([[NUM-08]]), auch wenn sie überbrückt herauskommt:

```fuga clean value=3.0
(bypass true (* 3 2.0))
```

Sie nimmt auch den des Ergebnisses an. Bei `random` ist die 7 deshalb im `bypass` ein `Float`, und das ist ein anderer Samen ([[RAND-01]]):

```fuga clean value=0.493388295173645
(random 7)
```

```fuga clean value=0.45724040269851685
(bypass false (random 7))
```

```fuga clean value=0.45724040269851685
(random 7.0)
```

Der Prüfer liest beide Zweige und meldet auch, was im überbrückten falsch ist ([[IF-03]]):

```fuga finding=E-TYP-09@1
(bypass true (+ 1 true))
```

Das gilt auch für einen Namen, den das Modul nicht sieht ([[MOD-23]]):

```fuga finding=E-NAME-07@3
(module haupt)
(use fx :as f)
(bypass true (+ 1.0 (f/helfer 2.0)))
;; ---
(module fx :private [helfer])
(defop helfer [(x Float)] -> Float (* x 10.0))
```

In der Bedingung darf wieder ein `bypass` stehen. Überbrückt ist hier das `not`, und die Bedingung ist falsch:

```fuga clean value=6.0
(bypass (bypass true (not false)) (* 3.0 2.0))
```

Eine Wirkung überbrückt man nicht, man schaltet sie mit `when` ab ([[EFFECT-18]]): Der erste Eingang von `send` ist der Wert, und das Ergebnis ist `Unit`.

```fuga finding=E-TYP-09@1
(bypass true (send 1 -> p))
```

Weil der erste Eingang nicht im Zweig steht, rechnet er in jedem Tick. Ein `readback`, das sonst einen Kreis unterbricht ([[GPU-49]]), unterbricht ihn in einem `bypass` nicht mehr, auch mit `false` nicht, denn sein erster Eingang ist jetzt der Wert von `x`:

```fuga finding=E-KAUSAL-01@1 size=2x1
(let [hell (bypass false (readback m 0.5))
      bild (generate (rel 1.0) (fn [p] (* hell p.uv.x)))
      m    (mean bild :else 0.0)]
  bild)
```

Ebenso nennt ein `readback` in einem `bypass` keinen Namen, den erst eine spätere Zeile bindet:

```fuga finding=E-NAME-01@1 size=2x1
(let [h (bypass false (readback m 0.5))
      m (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0)]
  h)
```

An drei Orten ist ein `bypass` nicht dieses `let` mit seinem `if`: für die Stelle und die Aufrufstelle ([[BYPASS-05]]), für die Zuordnung eines Swaps ([[BYPASS-08]]) und für `(entered?)` ([[BYPASS-06]], [[BYPASS-09]], [[BYPASS-10]]).

Hat ein Operator Zustand und wird an mehreren Stellen aufgerufen, eine davon in einem `bypass`, hält das Modell an wie bei jedem Zweig (Kasten `instances` in [[52-defop]]):

```fuga clean open=instances
(defop hall [(x Float)] -> Float
  (let [s (max x (* 0.5 (prev s 0.0)))] s))
(+ (hall 1.0) (bypass true (hall 2.0)))
```

Wo ein eigener Zweig mit `(entered?)` verboten ist, wie im Startwert eines `prev` ([[ENTER-09]]) und in einem `fn` ([[PURE-01]]), ist es auch ein `bypass` um einen Aufruf, der `(entered?)` liest. Es merkt sich, ob es ihn überbrückt hat ([[BYPASS-09]]), und das ist Zustand:

```fuga finding=E-REIN-05@1
(let [a (prev a (bypass false (= true (entered?))))] a)
```

```fuga finding=E-REIN-01@2
(defop e [(x Int)] -> Int (if (entered?) x 0))
(let [f (fn [] (bypass false (e 1)))]
  (f))
```

## Modell

Am Ende des Lesens steht an der Stelle jedes `bypass` das `let` mit seinem `if` (`written_out` in [[57-bypass]]). Ein `bypass`, das danach noch dasteht, hat keinen ersten Eingang; der Prüfer hat es gemeldet und gibt ihm keinen Typ:

```python
@typer('bypass')
def type_bypass(node, t):
    return ANY                                           # E-FORM-03 (BYPASS-03)
```
