---
type: rule
id: RAND-09
title: "Ein Zweig ohne eigenen Fall in der Aufrufstelle"
status: decided
decisions:
  - "[[ADR-0108]]"
implementation: "`labels_of` in [[RAND-02]]"
---
# RAND-09 Ein Zweig ohne eigenen Fall in der Aufrufstelle

> Hat ein Zweig eines `match` keinen Fall, der ihn allein nennt, schreibt die Aufrufstelle nach `case:` sein ganzes Muster, mit `_` für jeden Namen darin.

Aus P7 ([[ADR-0108]]). [[RAND-02]] nennt für den Zweig eines `match` „`case:` und den Namen des Falls“ und sagt nicht, was dort steht, wo der Fall ihn nicht allein nennt. Es ist, was den Zweig in seiner Stelle nennt ([[SWAP-21]]):

```fuga clean value=0.18097567558288574
(defenum Befehl (Leeren) (Weg (id Int)))
(defenum Eingang (Stift (x Float)) (Kommando Befehl))
(let [x (match (Kommando (Weg 2)) ((Kommando (Leeren)) 0.0) ((Kommando (Weg id)) (random)) (_ (random)))] x)
```

```pycon
>>> site_texts('(defenum Befehl (Leeren) (Weg (id Int)))\n(defenum Eingang (Stift (x Float)) (Kommando Befehl))\n(let [x (match (Kommando (Weg 2)) ((Kommando (Leeren)) 0.0) ((Kommando (Weg id)) (random)) (_ (random)))] x)')
[(3, '/main/x/case:(Kommando (Weg _))#0'), (3, '/main/x/case:_#0')]
```

Ein Name als ganzes Muster ist dort derselbe Rest:

```pycon
>>> site_texts('(defenum Befehl (Leeren) (Weg (id Int)))\n(defenum Eingang (Stift (x Float)) (Kommando Befehl))\n(let [x (match (Kommando (Weg 2)) ((Kommando (Leeren)) 0.0) ((Kommando (Weg id)) (random)) (anders (random)))] x)')
[(3, '/main/x/case:(Kommando (Weg _))#0'), (3, '/main/x/case:_#0')]
```

Wo der Fall den Zweig allein nennt, bleibt der Weg der von RAND-02, auch mit einem Namen im Payload:

```pycon
>>> site_texts('(defenum Befehl (Leeren) (Weg (id Int)))\n(let [x (match (Weg 2) ((Weg id) (random)) ((Leeren) (random)))] x)')
[(2, '/main/x/case:Weg#0'), (2, '/main/x/case:Leeren#0')]
```

Ob der Fall ihn allein nennt, sagt sein eigenes Muster, wie in der Stelle ([[SWAP-21]]): `((Kommando y) …)` heißt auch neben `((Kommando (Leeren)) …)` nach seinem Fall, und `((Kommando (Weg id)) …)` nach seinem Muster, auch wo kein anderer Zweig `Kommando` nennt:

```pycon
>>> site_texts('(defenum Befehl (Leeren) (Weg (id Int)))\n(defenum Eingang (Stift (x Float)) (Kommando Befehl))\n(let [x (match (Kommando (Weg 2)) ((Kommando (Leeren)) 0.0) ((Kommando y) (random)) (_ (random)))] x)')
[(3, '/main/x/case:Kommando#0'), (3, '/main/x/case:_#0')]
>>> site_texts('(defenum Befehl (Leeren) (Weg (id Int)))\n(defenum Eingang (Stift (x Float)) (Kommando Befehl))\n(let [x (match (Kommando (Weg 2)) ((Kommando (Weg id)) (random)) (_ (random)))] x)')
[(3, '/main/x/case:(Kommando (Weg _))#0'), (3, '/main/x/case:_#0')]
```

Der Satz spricht vom `match`, wie [[RAND-02]]. Der Zweig eines `xfade` steht in der Aufrufstelle nicht; zwei Aufrufe in zweien seiner Zweige unterscheidet ihre Nummer:

```pycon
>>> site_texts('(defenum Befehl (Leeren) (Weg (id Int)))\n(defenum Eingang (Stift (x Float)) (Kommando Befehl))\n(let [x (xfade (Kommando (Weg 2)) ((Kommando (Weg id)) (random)) (_ (random)))] x)')
[(3, '/main/x#0'), (3, '/main/x#1')]
```
