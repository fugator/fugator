---
type: rule
id: COND-05
title: "Falsch geschrieben"
status: decided
decisions:
  - "[[ADR-0135]]"
diagnostic: E-FORM-03
implementation: "`scan_cond` in [[36-cond]]; den Befund gibt [[FORM-01]]"
---
# COND-05 Falsch geschrieben

> Was nicht so geschrieben ist, ist `E-FORM-03`: in der Zeile des Teils, der kein Paar ist oder nach dem letzten Fall steht, und in der Zeile des `cond`, wo ein Fall fehlt.

S5 des Pakets ([[ADR-0135]], Punkt P3); „so“ meint [[COND-01]]. Richtig geschrieben:

```fuga clean value=1.0,0.5,0.0
(let [t (+ (prev t 0) 1)]
  (cond ((= t 1) 1.0)
        ((= t 2) 0.5)
        :else    0.0))
```

Zu viele Teile in einem Fall:

```fuga finding=E-FORM-03@3
(let [t (+ (prev t 0) 1)]
  (cond ((= t 1) 1.0)
        ((= t 2) 0.5 0.3)
        :else    0.0))
```

Kein Paar:

```fuga finding=E-FORM-03@3
(let [t (+ (prev t 0) 1)]
  (cond ((= t 1) 1.0)
        0.5
        :else    0.0))
```

Etwas nach dem letzten Fall:

```fuga finding=E-FORM-03@4
(let [t (+ (prev t 0) 1)]
  (cond ((= t 1) 1.0)
        :else    0.0
        ((= t 2) 0.5)))
```

Fehlt ein Fall, ist es die Zeile des `cond`, ob es der letzte ist, jeder andere oder beide:

```fuga finding=E-FORM-03@1
(cond :else 0.0)
```

```fuga finding=E-FORM-03@1
(cond (true 1.0))
```

```fuga finding=E-FORM-03@1
(cond)
```

Ist beides falsch, sind es zwei Befunde, denn jede Stelle zählt ([[FIND-05]]). Hier ist `0.5` kein Paar, und der letzte Fall fehlt:

```fuga finding=E-FORM-03@1,E-FORM-03@3
(cond
  (true 1.0)
  0.5)
```

Ebenso, wenn der einzige Fall kein Paar ist oder hinter dem letzten steht: Vor dem letzten steht dann kein Fall:

```fuga finding=E-FORM-03@1,E-FORM-03@2
(cond
  (true)
  :else 2)
```

```fuga finding=E-FORM-03@1,E-FORM-03@3
(cond
  :else 2
  (true 1))
```

Ein Teil mit einem Wort ist das Wort mit dem Ausdruck dahinter. `:sonst 0.0` ist kein Paar und nicht der letzte Fall, `:else` ohne Wert auch nicht, und ein zweites `:else 1.0` steht nach dem letzten:

```fuga finding=E-FORM-03@1,E-FORM-03@3
(cond
  (true 1.0)
  :sonst 0.0)
```

```fuga finding=E-FORM-03@1,E-FORM-03@3
(cond
  (true 1.0)
  :else)
```

```fuga finding=E-FORM-03@4
(cond
  (true 1.0)
  :else 0.0
  :else 1.0)
```

Eckige Klammern sind kein Paar:

```fuga finding=E-FORM-03@2
(cond (true  1.0)
      [false 0.5]
      :else  0.0)
```

Was sonst falsch ist, meldet der Prüfer daneben ([[FIND-09]]), jeden Ausdruck für sich: dass ein Fall `1` und ein anderer `"a"` gibt, kommt nicht dazu, und was das `cond` gibt, ist ein Loch ([[FIND-12]]):

```fuga finding=E-FORM-03@1,E-TYP-09@2,E-TYP-09@4
(not (cond
       ((not 1) 1)
       (false "a")
       (true (+ true 1))))
```

Auch in einem Teil, der kein Paar ist:

```fuga finding=E-FORM-03@2,E-TYP-09@2
(cond (true  1)
      (false (+ true 1) 3)
      :else  0)
```

Ob ein Name am Anfang eines solchen Teils eine Bedingung ist oder ein Operator, zeigt erst die Reparatur; dort prüft der Prüfer nichts:

```fuga finding=E-FORM-03@1
(cond (= 1 2) (true 1) :else 2)
```

Was hinter dem Namen steht, prüft er:

```fuga finding=E-FORM-03@2,E-TYP-09@2
(cond (true 1)
      (max (+ true 1) 2 3)
      :else 0)
```

Vergisst jemand die Bedingung, steht dort vielleicht eine ganze Form der Sprache; der Prüfer liest sie als solche:

```fuga finding=E-FORM-03@2,E-TYP-09@2
(cond (true 1)
      (let [a 2 b (not a)] a)
      :else 0)
```

```fuga finding=E-FORM-03@2,E-TYP-09@2
(cond (true (nothing))
      (when 2 (nothing))
      :else (nothing))
```

In einem Ablauf steht ein Schritt auch in einem falsch geschriebenen `cond` richtig, wie in einem `if` ([[STEP-03]]):

```fuga finding=E-FORM-03@2
(sequence
  (cond (true (stay 1 :for 0.1)))
  (stay 2))
```

Tiefer in einer Bedingung steht er auch dort falsch:

```fuga finding=E-ABLAUF-01@3,E-FORM-03@2
(sequence
  (cond
    ((not (wait 1.0)) (nothing))))
```

Ein richtig geschriebenes `cond` in einem falschen bleibt eines:

```fuga finding=E-FORM-03@1,E-TYP-09@3
(cond
  (true (cond (true  1)
              (false "a")
              :else  0)))
```
