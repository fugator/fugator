---
type: rule
id: ISLAND-37
title: "Der Hinweis zu Zustand aus Nachrichten von außen"
status: decided
decisions:
  - "[[ADR-0106]]"
diagnostic: W-HINWEIS-20
implementation: "`outside_state_hint` und `hinted_place` in [[61-ports]]"
---
# ISLAND-37 Der Hinweis zu Zustand aus Nachrichten von außen

> Rechnet ein Ausdruck in einem Zweig von `if` oder `match` oder in einer Island im Bildtakt Zustand aus Nachrichten von außen, gibt `check` in seiner Zeile den Hinweis `W-HINWEIS-20`.

Aus N2 ([[ADR-0106]], ohne Karte), nach W5 Regel 5 (`korpus/befunde.md`, entschieden): „5. Solche Logik steht auf oberster Ebene einer Island auf dem Raster. In einem Zweig friert sie ein, in einer Island im Bildtakt wird sie unter Last langsamer. `check` gibt dafür einen Hinweis (Lint).“ Was „Zustand aus Nachrichten von außen rechnen“ heißt, sagen [[ISLAND-38]] und [[ISLAND-39]]. Eine Island im Bildtakt ist eine mit `:tick :display`, und `main` ([[ISLAND-20]]). Ein Zweig ist auch einer von `when` und `xfade`, die das Modell wie ein `if` rechnet; kein Zweig ist der Körper eines `for-each` oder eines `reset-when`. Der Hinweis steht dort, wo die Events gelesen werden: Im Zweig ist es das Lesen, das ausfällt. Er ändert keinen Wert.

Was `Pen` liefert, stellt das Modell noch nicht zu ([[SRC-06]]), darum sind die Werte unten `0, 0, 0, 0`.

In `main`, im Bildtakt:

```fuga finding=W-HINWEIS-20@2 value=0,0,0,0
(Pen stift)
(let [s (+ (prev s 0) (count (port stift pen)))] s)
```

Zwei solche Stellen in einer Zeile sind zwei Hinweise ([[FIND-06]]):

```fuga finding=W-HINWEIS-20@2,W-HINWEIS-20@2 value=0,0,0,0
(Pen stift)
(let [s (+ (prev s 0) (+ (count (port stift pen)) (count (port stift pen))))] s)
```

Auf oberster Ebene einer Island auf dem Raster gibt es keinen Hinweis:

```fuga clean value=0,0,0,0
(Pen stift)
(defisland welt :tick 120 :in [(pen (Events PenEvent) :from stift)] :out [(summe Int :init 0)]
  (let [s (+ (prev s 0) (count pen))] (send s -> summe)))
(port welt summe)
```

In einem Zweig derselben Island: In den Ticks, in denen der Zweig nicht läuft, gehen die Events verloren. Der Hinweis steht in Zeile 4, wo der Eingang gelesen wird, nicht in Zeile 3, wo das `let` den Namen bindet:

```fuga finding=W-HINWEIS-20@4 value=0,0,0,0
(Pen stift)
(defisland welt :tick 120 :in [(pen (Events PenEvent) :from stift)] :out [(summe Int :init 0)]
  (let [t (+ (prev t 0) 1)
        s (if (> t 2) (+ (prev s 0) (count pen)) 0)]
    (send s -> summe)))
(port welt summe)
```

In einem Zweig eines `match`:

```fuga finding=W-HINWEIS-20@3 value=0,0,0,0
(Pen stift)
(defenum Phase (A) (B))
(let [s (match (A) ((A) (+ (prev s 0) (count (port stift pen)))) ((B) 0))] s)
```

In einer Island mit `:tick :display`:

```fuga finding=W-HINWEIS-20@3 value=0,0,0,0
(Pen stift)
(defisland bild :tick :display :in [(pen (Events PenEvent) :from stift)] :out [(summe Int :init 0)]
  (let [s (+ (prev s 0) (count pen))] (send s -> summe)))
(port bild summe)
```

Im Korpus und in den Szenarien bekommen drei Stellen den Hinweis, sobald das Modell ihre Deklarationen kennt: `korpus/19-fehler.fuga` Zeile 40 (`WebSocket`, in `main`), `korpus/neu/SZ-12-garten.fuga` Zeile 67 (die Matte an `OscIn`, in `main`) und `korpus/neu/SZ-11-timeline-mit-spuren.fuga` Zeile 54 (`OscIn`, in einem Zweig der Island `ablauf`). `OscIn` kennt es seit [[ADR-0124]]; an `WebSocket` hält es heute an (Kasten `library` in [[20-expressions]]).

Bindet das Programm den Namen `port`, liest `(port …)` nichts von außen ([[LET-08]]). Ist das Lesen nicht so geschrieben, wie es sein muss, gilt es wie ein Loch:

```fuga clean value=1.0,2.0
(OscIn saal :port 9000 :out [(x Float :init 0.0)])
(let [port (fn [a b] 1.0)
      s (+ (prev s 0.0) (port 1 2))]
  s)
```

```fuga clean open=signatures
(OscIn saal :port 9000 :out [(e (Events Float))])
(let [s (+ (prev s 0.0) (fold 0.0 (port e) (fn [a b] (+ a 1.0))))]
  s)
```
