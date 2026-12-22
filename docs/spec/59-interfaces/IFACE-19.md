---
type: rule
id: IFACE-19
title: "Die Interfaces, die `derive` schreibt"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "`HAS` und `declare_derives` in [[59-interfaces]]"
---
# IFACE-19 Die Interfaces, die `derive` schreibt

> Die Interfaces, für die `derive` eine Instanz schreibt, sind `Eq`, `Ord`, `Hash` und `Lerp`.

Satz N49 zu P12 und W3 ([[ADR-0112]]); er macht die Menge aus [[IFACE-07]] fest, deren Aufzählung dort mit „…“ endet.

```fuga clean value=true
(defrecord V (a Int) (b Float))
(derive Eq V)
(derive Ord V)
(derive Hash V)
(= (V :a 1 :b 0.5) (V :a 1 :b 0.5))
```

```fuga clean value=0.5
(defrecord L (x Float))
(derive Lerp L)
(let [m (lerp (L :x 0.0) (L :x 1.0) 0.5)] m.x)
```

Ein Interface, das weder das Programm noch die Menge kennt, kennt nur die Bibliothek; dort hält das Modell an:

```fuga clean open=library
(defrecord L (x Float))
(derive Show L)
```

```fuga clean open=library
(instance Show Int (show [x] x))
```

```fuga clean open=library
(defop zeige [(x t)] -> Int :where [(Show t)] 1)
(zeige 1)
```

Ob ein Typ, den ein `:where` prüft, sein `=` nur aus der Bibliothek hat, sagt ebenfalls erst sie:

```fuga clean open=library
(defop gleich [(a t) (b t)] -> Bool :where [(Eq t)] (= a b))
(let [k (curve [(vec2 0.0 0.0) (vec2 1.0 0.0)])] (gleich k k))
```
