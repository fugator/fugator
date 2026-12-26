---
type: rule
id: IFACE-42
title: "Der Hinweis, wenn eine Methode ihren Funktionsparameter anderswo aufruft"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "`method_calls` in [[59-interfaces]], gelesen in [[52-defop]] und [[63-transitions]]"
---
# IFACE-42 Der Hinweis, wenn eine Methode ihren Funktionsparameter anderswo aufruft

> Ruft eine Methode einen Funktionsparameter in einem anderen Kontext auf, als die Funktion steht, steht der Hinweis an dem Aufruf der Methode, der sie übergibt, wie bei einem `defop`; welche Instanz gilt, sagt der Typ, und bei einer Typvariablen genügt eine.

Satz K22 ([[ADR-0150]]), zu Issue #456 (Punkt 26). Für einen `defop` sagt es [[FN-24]]. Die Instanz ruft `g` in einem Zweig auf, die Funktion steht aber im `main`: `(entered?)` ist dort nur im ersten Tick wahr:

```fuga finding=W-HINWEIS-03@3 value=1,3,3,3
(definterface Z [t] (z [(x t) (g (Fn [] Bool))] -> Int))
(instance Z Int (z [x g] (if true (if (g) 1 x) 0)))
(z 3 (fn [] (entered?)))
```

Ein zweiter Name für die Methode ändert nichts ([[FN-05]]):

```fuga finding=W-HINWEIS-03@4 value=1,3,3,3
(definterface Z [t] (z [(x t) (g (Fn [] Bool))] -> Int))
(instance Z Int (z [x g] (if true (if (g) 1 x) 0)))
(let [y z]
  (y 3 (fn [] (entered?))))
```

Ohne Zweig im Körper stehen Aufruf und Funktion im selben Kontext:

```fuga clean value=1,3,3,3
(definterface Z [t] (z [(x t) (g (Fn [] Bool))] -> Int))
(instance Z Int (z [x g] (if (g) 1 x)))
(z 3 (fn [] (entered?)))
```

Es zählt die Instanz für den Typ des Aufrufs. Hier ist es die für `Bool`, und die ruft `g` nicht im Zweig auf:

```fuga clean value=1,0,0,0
(definterface Z [t] (z [(x t) (g (Fn [] Bool))] -> Int))
(instance Z Int (z [x g] (if true (if (g) 1 x) 0)))
(instance Z Bool (z [x g] (if (g) 1 0)))
(z true (fn [] (entered?)))
```

In einem Körper der GPU ist ein gelesenes Texel vom Typ des Texels, und es gilt die Instanz für ihn ([[GPU-79]]):

```fuga finding=W-HINWEIS-03@4 size=2x1
(definterface Z [t] (z [(x t) (g (Fn [] Bool))] -> Float))
(instance Z Float (z [x g] (if true (if (g) 1.0 0.0) x)))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (generate (rel 1.0) (fn [p] (z (texel a p.px) (fn [] (entered?))))))
```

In einem `defop` mit Typvariable steht der Typ nicht fest. Der Hinweis steht am Aufruf des `defop` und kommt, sobald eine der Instanzen es so macht; welche der Aufruf in Zeile 5 trifft, prüft `check` nicht:

```fuga finding=W-HINWEIS-03@5 value=1,0,0,0
(definterface Z [t] (z [(x t) (g (Fn [] Bool))] -> Int))
(instance Z Int (z [x g] (if true (if (g) 1 x) 0)))
(instance Z Bool (z [x g] (if (g) 1 0)))
(defop f [(x t) (g (Fn [] Bool))] -> Int :where [(Z t)] (z x g))
(f true (fn [] (entered?)))
```

Der Weg geht auch durch eine Methode hindurch: `z` gibt `g` an `wende`, und `wende` ruft es im Zweig auf:

```fuga finding=W-HINWEIS-03@5 value=true,false,false,false
(defop wende [(g (Fn [] Bool))] -> Bool
  (if true (g) false))
(definterface Z [t] (z [(x t) (g (Fn [] Bool))] -> Bool))
(instance Z Int (z [x g] (wende g)))
(z 1 (fn [] (entered?)))
```

Gibt die Methode die Funktion zurück, zählt, wo das Ergebnis aufgerufen wird, hier im Zweig in Zeile 4 ([[FN-17]]):

```fuga finding=W-HINWEIS-03@4 value=1,3,3,3
(definterface Z [t] (z [(x t) (g (Fn [] Bool))] -> (Fn [] Bool)))
(instance Z Int (z [x g] g))
(let [h (z 3 (fn [] (entered?)))]
  (if true (if (h) 1 3) 0))
```
