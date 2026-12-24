---
type: rule
id: PURE-58
title: "Deklarationen, die der Host außerhalb eines Ticks auswertet"
status: decided
decisions:
  - "[[ADR-0071]]"
implementation: "für ein `Control` `host_not_free` in [[PORT-37]], mit [[PORT-38]] und [[PORT-39]]: dort meldet der Prüfer `E-FREI-01`, ebenso für das `:else` eines `File` in `else_of_a_file` in [[87-files]]; für die anderen noch keine: Das Modell kennt die anderen Deklarationen nicht, die der Host außerhalb eines Ticks auswertet, und hält an ihren Köpfen an (Kasten `library` in [[20-expressions]]); für den Ort steht der Kasten `pure-places` in [[53-purity]]"
---
# PURE-58 Deklarationen, die der Host außerhalb eines Ticks auswertet

> Wertet der Host eine Deklaration außerhalb eines Ticks aus, meldet der Prüfer Gelesenes, Zustand und Wirkung in ihren Ausdrücken und Delegates mit `E-FREI-01`.

Der Satz N2 aus [[ADR-0071]]; er beantwortet [[NR-47]] mit Antwort 1 (Karte 2). `kern.md` 9.1 verlangt dort „umgebungsfrei, wo der Host außerhalb eines Ticks auswertet“, und `E-FREI-01` ist der Code, wo umgebungsfrei verlangt ist ([[PURE-21]]), wie im Kopf einer Island ([[PORT-22]]). Für Deklarationen, die eine Island auswertet, bleibt es bei `E-REIN-03` ([[PURE-13]]). Welche Deklarationen der Host auswertet, sagen ihre Kapitel (`formal.md` NR6).

Die Route aus `34-protokolle`; der Host wertet ihren Delegate aus, wenn eine Nachricht kommt. Er liest `now`; der Satz verlangt `E-FREI-01` in Zeile 4. Das Modell kennt Deklarationen nicht:

```fuga open=library
(OscIn pult-osc :port 9000)
(defenum Befehl (Blob (id Int) (pos Vec2)) (Unbekannt (adresse String)))
(OscRoutes pult-osc -> Befehl
  (Route "/blob/{id:int}/pos" [Float Float] (fn [id x y] (Blob id (vec2 x (* y now)))))
  :else (fn [adresse] (Unbekannt adresse)))
```

Ruft der Delegate `traege` auf, einen Operator mit Zustand, verlangt der Satz `E-FREI-01` in Zeile 7, und der `fn` bekommt dazu `E-REIN-01` am Aufruf ([[FN-13]], [[PURE-09]]):

```fuga open=library
(defop traege [(x Float)] -> Float
  (let [y (+ (* (prev y 0.0) 0.9) (* x 0.1))]
    y))
(OscIn pult-osc :port 9000)
(defenum Befehl (Blob (id Int) (pos Vec2)) (Unbekannt (adresse String)))
(OscRoutes pult-osc -> Befehl
  (Route "/blob/{id:int}/pos" [Float Float] (fn [id x y] (Blob id (vec2 (traege x) y))))
  :else (fn [adresse] (Unbekannt adresse)))
```

Die Route, wie sie im Korpus steht, liest nichts und hat keinen Zustand; sie ist gültig:

```fuga clean open=library
(OscIn pult-osc :port 9000)
(defenum Befehl (Blob (id Int) (pos Vec2)) (Unbekannt (adresse String)))
(OscRoutes pult-osc -> Befehl
  (Route "/blob/{id:int}/pos" [Float Float] (fn [id x y] (Blob id (vec2 x y))))
  :else (fn [adresse] (Unbekannt adresse)))
```
