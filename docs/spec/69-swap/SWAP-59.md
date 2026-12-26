---
type: rule
id: SWAP-59
title: "Zustand auf der GPU mit einem Weg in die Logik"
status: proposed
source: "korpus/befunde.md B1 Regel 1"
---
# SWAP-59 Zustand auf der GPU mit einem Weg in die Logik

> GPU-Zustand ist fest, wenn sein Wert über `readback` in eine CPU-Zelle, ein Ereignis oder ein `Save` fließen kann (ein Zähler im HUD zählt nicht, weil er nur ins Bild geht).

Aus B1 Regel 1, Satz 4. Fest heißt: Der Verlust braucht eine Bestätigung ([[SWAP-12]]). Hier summiert `n` die Helligkeit des Bilds `s`, die ein `readback` mit einem Tick Abstand liest. Der Swap streicht `s`; ohne `confirm` läuft Fassung A weiter:

```fuga clean value=0.0,1.0,3.0,6.0,10.0 size=2x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (mean s :else 0.0) 0.0))]
  n)
;; === swap 3
(let [n (+ (prev n 0.0) 1.0)]
  n)
```

```fuga clean value=0.0,1.0,3.0,4.0,5.0 size=2x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (mean s :else 0.0) 0.0))]
  n)
;; === swap 3 confirm
(let [n (+ (prev n 0.0) 1.0)]
  n)
```

Wird der gelesene Wert nur gezeigt, bleibt das Bild flüchtig, auch wenn daneben etwas zählt:

```fuga clean value=1.0,3.0,5.0,4.0,5.0 size=2x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      n (+ (prev n 0.0) 1.0)]
  (+ n (readback (mean s :else 0.0) 0.0)))
;; === swap 3
(let [n (+ (prev n 0.0) 1.0)]
  n)
```

Auch ein Name neben dem Zähler ist noch kein Weg in ihn:

```fuga clean value=1.0,3.0,5.0,4.0 size=2x1
(let [hell (readback m 0.0)
      s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      m (mean s :else 0.0)
      n (+ (prev n 0.0) 1.0)]
  (+ n hell))
;; === swap 3
(let [n (+ (prev n 0.0) 1.0)]
  n)
```

Hält ein Operator, was er bekommt, sagt sein Aufruf, ob das ein Bild oder ein Wert der CPU ist, auch wo die Signatur dafür eine Typvariable hat ([[TYPE-08]]). Hier geht `hell` nur in ein Bild, das `halt` hält, und `s` bleibt flüchtig; dann geht `hell` selbst durch `halt`, und Fassung A läuft weiter:

```fuga clean value=2x1[0.0;0.0],2x1[0.0;0.0],0.0 size=2x1
(defop halt [(x a)] -> a (prev x x))
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      hell (readback (mean s :else 0.0) 0.0)]
  (halt (fill (rel 1.0) hell)))
;; === swap 2
0.0
```

```fuga clean value=0.0,0.0,1.0,2.0 size=2x1
(defop halt [(x a)] -> a (prev x x))
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      hell (readback (mean s :else 0.0) 0.0)]
  (halt hell))
;; === swap 2
7.0
```

Ebenso ein Pool. Liegt er auf der GPU, ist er kein Weg in die Logik, auf der CPU ist er einer:

```fuga clean value=gpu<0.0|0.0>,gpu<0.0|0.0>,7.0 size=2x1
(defop halt [(x a)] -> a (prev x x))
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      hell (readback (mean s :else 0.0) 0.0)]
  (halt (pool Float :capacity 2 :init (fn [i] hell))))
;; === swap 2
7.0
```

```fuga clean value=<0.0|0.0>,<0.0|0.0>,<1.0|1.0> size=2x1
(defop halt [(x a)] -> a (prev x x))
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      hell (readback (mean s :else 0.0) 0.0)]
  (halt (pool Float :capacity 2 :domain :cpu :init (fn [i] hell))))
;; === swap 2
7.0
```

Ein Ereignis ist auch eine Nachricht, die nur gesendet wird, wenn der gelesene Wert groß genug ist:

```fuga clean value=0.0,1.0,2.0,3.0 effects=-,-,1->p,1->p size=2x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      hell (readback (mean s :else 0.0) 0.0)]
  (when (> hell 1.5) (send 1 -> p))
  hell)
;; === swap 2
7.0
```

```fuga clean effects=-,-,1->p,1->p size=2x1
(when (> (let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)] (readback (mean s :else 0.0) 0.0)) 1.5)
  (send 1 -> p))
;; === swap 3
(when true (send 2 -> p))
```

Ebenso ein `Save`:

```fuga clean value=0.0,1.0,2.0,3.0 effects=0.0->best,1.0->best,2.0->best,3.0->best size=2x1
(Stored best :type Float :else 0.0)
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      hell (readback (mean s :else 0.0) 0.0)]
  (Save best hell)
  hell)
;; === swap 2
(Stored best :type Float :else 0.0)
7.0
```

Den Klammersatz liest das Modell streng: Nicht zählt nur, was ohne eine Zelle auf der CPU ins Bild geht. Hier glättet `hell` den gelesenen Wert auf der CPU, und das ist schon ein Weg in eine CPU-Zelle, auch wenn danach nur ein Bild davon abhängt; Fassung A läuft weiter:

```fuga clean value=2x1[0.0;0.0],2x1[0.15351825952529907;0.15351825952529907],2x1[0.43698692321777344;0.43698692321777344] size=2x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      hell (smooth (readback (mean s :else 0.0) 0.0) 0.1)]
  (fill (rel 1.0) hell))
;; === swap 2
(let [hell (smooth 2.0 0.1)]
  (fill (rel 1.0) hell))
```

Auch ein kürzeres `:delay` verliert etwas, nämlich die Werte, die noch unterwegs sind ([[SWAP-58]]). Zählt `n` sie, braucht es `confirm`; danach fehlen hier die Werte 2.0 und 3.0:

```fuga clean value=0.0,0.0,0.0,1.0,3.0,6.0 size=2x1
(let [t (+ (prev t 0.0) 1.0)
      n (+ (prev n 0.0) (readback (mean (fill (rel 1.0) t) :else 0.0) 0.0 :delay 3))]
  n)
;; === swap 4
(let [t (+ (prev t 0.0) 1.0)
      n (+ (prev n 0.0) (readback (mean (fill (rel 1.0) t) :else 0.0) 0.0 :delay 1))]
  n)
```

```fuga clean value=0.0,0.0,0.0,1.0,5.0,10.0 size=2x1
(let [t (+ (prev t 0.0) 1.0)
      n (+ (prev n 0.0) (readback (mean (fill (rel 1.0) t) :else 0.0) 0.0 :delay 3))]
  n)
;; === swap 4 confirm
(let [t (+ (prev t 0.0) 1.0)
      n (+ (prev n 0.0) (readback (mean (fill (rel 1.0) t) :else 0.0) 0.0 :delay 1))]
  n)
```

Eine Überblendung hält ihre Gewichte auf der CPU, auch zwischen zwei Bildern; hier wählt der gelesene Wert, wohin sie geht, und Fassung A läuft weiter:

```fuga clean value=2x1[0.0;0.0],2x1[0.0;0.0],2x1[3.750000238418579;3.750000238418579],2x1[7.500000476837158;7.500000476837158],2x1[9.0;9.0],2x1[9.0;9.0] size=2x1
(defenum E (A) (B))
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      hell (readback (mean s :else 0.0) 0.0)]
  (xfade (if (> hell 1.5) (B) (A)) :time 0.04 ((A) (fill (rel 1.0) 0.0)) ((B) (fill (rel 1.0) 9.0))))
;; === swap 4
(defenum E (A) (B))
(let [hell (readback (mean (fill (rel 1.0) 0.0) :else 0.0) 0.0)]
  (xfade (if (> hell 1.5) (B) (A)) :time 0.04 ((A) (fill (rel 1.0) 0.0)) ((B) (fill (rel 1.0) 9.0))))
```

Ein `every-when`, das ein Bild hält, hat dagegen nichts auf der CPU ([[SWAP-58]]), auch wenn der gelesene Wert sagt, wann es läuft:

```fuga clean value=2x1[0.0;0.0],2x1[0.0;0.0],2x1[2.0;2.0],2x1[5.0;5.0] size=2x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      hell (readback (mean s :else 0.0) 0.0)]
  (every-when (> hell 1.5) (fill (rel 1.0) hell)))
;; === swap 3
(fill (rel 1.0) 5.0)
```

Der Weg darf über Namen, Aufrufe und weitere Bilder führen. Hier geht `s` in das Bild `b`, und erst dessen Mittelwert kommt zurück und zählt:

```fuga clean value=0.0,2.0,6.0,12.0 size=2x1
(defop summe [(x Float)] -> Float
  (let [n (+ (prev n 0.0) x)] n))
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      b (* 2.0 s)]
  (summe (readback (mean b :else 0.0) 0.0)))
;; === swap 2
0.0
```

Ebenso über den Namen eines Elements, hier `b`, und über einen Namen aus einem Muster:

```fuga finding=W-KOSTEN-01@2 value=[0.0],[0.0],[2.0],[4.0],[6.0] size=2x1
(for-each [b [(fill (rel 1.0) 2.0)]]
  (let [alt (prev b (fill (rel 1.0) 0.0))
        n (+ (prev n 0.0) (readback (mean alt :else 0.0) 0.0))]
    n))
;; === swap 3
(for-each [b [(fill (rel 1.0) 5.0)]]
  (let [n (+ (prev n 0.0) (readback (mean b :else 0.0) 0.0))]
    n))
```

```fuga clean value=0.0,1.0,3.0,6.0,10.0 size=2x1
(defenum Quelle (Bild (Texture Float)) (Leer))
(let [mal 1.0
      s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      q (Bild s)
      hell (match q ((Bild b) (readback (mean b :else 0.0) 0.0)) ((Leer) 0.0))
      n (+ (prev n 0.0) (* mal hell))]
  n)
;; === swap 3
(defenum Quelle (Bild (Texture Float)) (Leer))
(let [mal 1.0
      q (Bild (fill (rel 1.0) 5.0))
      hell (match q ((Bild b) (readback (mean b :else 0.0) 0.0)) ((Leer) 0.0))
      n (+ (prev n 0.0) (* mal hell))]
  n)
```

Ebenso über einen Feldpfad ([[LET-07]], [[RASTER-81]]). `n` summiert hier die erste Komponente von `s`, und Fassung A läuft weiter:

```fuga clean value=0.0,1.0,3.0,6.0,10.0 size=2x1
(let [s (+ (prev s (fill (rel 1.0) (vec2 0.0 0.0))) 1.0)
      n (+ (prev n 0.0) (readback (mean s.x :else 0.0) 0.0))]
  n)
;; === swap 3
(let [s (fill (rel 1.0) (vec2 1.0 0.0))
      n (+ (prev n 0.0) (readback (mean s.x :else 0.0) 0.0))]
  n)
```

Ein Zweig mit solchem Zustand geht auch dann nur bestätigt verloren, wenn er noch nie lief ([[SWAP-34]]), und ebenso einer mit einer Überblendung zwischen zwei Bildern:

```fuga clean value=0.0,3.0,6.0,9.0 size=2x1
(let [t (+ (prev t 0) 1)
      b (if (> t 9) (let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)] s) (fill (rel 1.0) 3.0))
      n (+ (prev n 0.0) (readback (mean b :else 0.0) 0.0))]
  n)
;; === swap 2
(let [t (+ (prev t 0) 1)
      n (+ (prev n 0.0) (readback (mean (fill (rel 1.0) 5.0) :else 0.0) 0.0))]
  n)
```

```fuga clean value=2x1[3.0;3.0],2x1[3.0;3.0],2x1[3.0;3.0] size=2x1
(defenum E (A) (B))
(let [t (+ (prev t 0.0) 1.0)]
  (if (> t 9.0)
    (xfade (if (> t 12.0) (B) (A)) :time 0.04 ((A) (fill (rel 1.0) 0.0)) ((B) (fill (rel 1.0) 9.0)))
    (fill (rel 1.0) 3.0)))
;; === swap 2
(let [t (+ (prev t 0.0) 1.0)]
  (fill (rel 1.0) (* 0.25 t)))
```

Zwei Aufrufe sind zwei Instanzen, und nur eine davon hat hier einen Weg in die Logik. Die andere verschwindet ohne Bestätigung:

```fuga clean value=[1.0|0.0],[2.0|1.0],[0.0|3.0] size=2x1
(defop hell [(k Float)] -> (Texture Float)
  (let [s (+ (prev s (fill (rel 1.0) 0.0)) k)] s))
(let [a (hell 1.0)
      b (hell 1.0)
      n (+ (prev n 0.0) (readback (mean b :else 0.0) 0.0))
      t (+ (prev t 0.0) 1.0)]
  [t n])
;; === swap 2
(defop hell [(k Float)] -> (Texture Float)
  (let [s (+ (prev s (fill (rel 1.0) 0.0)) k)] s))
(let [b (hell 1.0)
      n (+ (prev n 0.0) (readback (mean b :else 0.0) 0.0))
      t (+ (prev t 0.0) 1.0)]
  [0.0 n])
```

Fällt dagegen die weg, aus der `n` summiert, läuft ohne `confirm` Fassung A weiter:

```fuga clean value=0.0,1.0,3.0,6.0 size=2x1
(defop hell [(k Float)] -> (Texture Float)
  (let [s (+ (prev s (fill (rel 1.0) 0.0)) k)] s))
(let [b (hell 1.0)
      n (+ (prev n 0.0) (readback (mean b :else 0.0) 0.0))]
  n)
;; === swap 2
(defop hell [(k Float)] -> (Texture Float) (fill (rel 1.0) k))
(let [b (hell 1.0)
      n (+ (prev n 0.0) (readback (mean b :else 0.0) 0.0))]
  n)
```

Das gilt auch für den Zweig eines Operators, der in einem der Aufrufe noch nie lief:

```fuga clean value=2x1[1.0;1.0],2x1[12.0;12.0],2x1[23.0;23.0],2x1[1040.0;1040.0],2x1[1070.0;1070.0] size=2x1
(defop halt [(x (Texture Float)) (c Bool)] -> (Texture Float) (if c (let [y x] (prev y y)) x))
(let [t (+ (prev t 0.0) 1.0)
      b (halt (fill (rel 1.0) t) (> t 9.0))
      n (+ (prev n 0.0) (readback (mean (halt (fill (rel 1.0) (* 10.0 t)) true) :else 0.0) 0.0))]
  (+ b n))
;; === swap 3
(defop halt [(x (Texture Float)) (c Bool)] -> (Texture Float) (if c (let [y x] (prev y y)) x))
(let [t (+ (prev t 0.0) 1.0)
      n (+ (prev n 0.0) (readback (mean (halt (fill (rel 1.0) (* 10.0 t)) true) :else 0.0) 0.0))]
  (+ (fill (rel 1.0) 1000.0) n))
```

Auch ein Parameter kann ein Bild vom Tick davor halten. Hier summiert `n`, was `davor` aus ihm liest, und ohne `confirm` läuft Fassung A weiter:

```fuga clean value=0.0,0.0,1.0,3.0,6.0 size=2x1
(defop davor [(x (Texture Float))] -> (Texture Float) (prev x (fill (rel 1.0) 0.0)))
(let [t (+ (prev t 0.0) 1.0)
      n (+ (prev n 0.0) (readback (mean (davor (fill (rel 1.0) t)) :else 0.0) 0.0))]
  n)
;; === swap 3
(defop davor [(x (Texture Float))] -> (Texture Float) x)
(let [t (+ (prev t 0.0) 1.0)
      n (+ (prev n 0.0) (readback (mean (davor (fill (rel 1.0) t)) :else 0.0) 0.0))]
  n)
```

Ebenso, wo der Operator selbst das Bild zurückliest und summiert:

```fuga clean value=0.0,0.0,1.0,3.0,6.0,10.0 size=2x1
(defop summe [(x (Texture Float))] -> Float
  (let [n (+ (prev n 0.0) (readback (mean (prev x (fill (rel 1.0) 0.0)) :else 0.0) 0.0))] n))
(let [t (+ (prev t 0.0) 1.0)] (summe (fill (rel 1.0) t)))
;; === swap 3
(defop summe [(x (Texture Float))] -> Float
  (let [n (+ (prev n 0.0) (readback (mean x :else 0.0) 0.0))] n))
(let [t (+ (prev t 0.0) 1.0)] (summe (fill (rel 1.0) t)))
```

Und wo erst der Aufruf sagt, dass es ein Bild ist, auch in einem Zweig:

```fuga clean value=0.0,1.0,2.0,4.0,7.0 size=2x1
(defop halt [(x a)] -> a (prev x x))
(let [t (+ (prev t 0.0) 1.0)
      b (if (< t 9.0) (halt (fill (rel 1.0) t)) (fill (rel 1.0) 0.0))
      n (+ (prev n 0.0) (readback (mean b :else 0.0) 0.0))]
  n)
;; === swap 3
(let [t (+ (prev t 0.0) 1.0)
      b (fill (rel 1.0) 5.0)
      n (+ (prev n 0.0) (readback (mean b :else 0.0) 0.0))]
  (+ n 1000.0))
```

Auch was ein `readback` von seinem eigenen Ausdruck zuletzt sah, ist ein Verlust, wenn es in der neuen Fassung einen Namen liest ([[SWAP-58]]) und die Logik damit rechnet:

```fuga clean value=0.0,1.0,3.0,6.0 size=2x1
(let [t (+ (prev t 0.0) 1.0)
      n (+ (prev n 0.0) (readback (mean (fill (rel 1.0) t) :else 0.0) 0.0))]
  n)
;; === swap 2
(let [t (+ (prev t 0.0) 1.0)
      m (mean (fill (rel 1.0) t) :else 0.0)
      n (+ (prev n 0.0) (readback m 0.0))]
  (* 10.0 n))
```

Was ein `readback` zuletzt sah, verliert der Swap auch, wo es danach auf etwas anderes blickt ([[SWAP-58]]). Hier liest es in Fassung A einen Namen und in B einen eigenen Ausdruck, und was `v` zuletzt gab, käme nie in `n` an. Dass `v` eine Zelle bleibt, ändert daran nichts:

```fuga clean value=[0.0|0.0],[1.0|1.0],[2.0|3.0],[3.0|6.0],[4.0|10.0] size=2x1
(let [t (+ (prev t 0.0) 1.0)
      v (mean (fill (rel 1.0) t) :else 0.0)
      n (+ (prev n 0.0) (readback v 0.0))]
  [(readback v 0.0) n])
;; === swap 3
(let [t (+ (prev t 0.0) 1.0)
      v (mean (fill (rel 1.0) t) :else 0.0)
      n (+ (prev n 0.0) (readback (+ v 0.0) 0.0))]
  [(readback v 0.0) n])
```

```fuga clean value=[0.0|0.0],[1.0|1.0],[2.0|3.0],[3.0|3.0],[4.0|7.0] size=2x1
(let [t (+ (prev t 0.0) 1.0)
      v (mean (fill (rel 1.0) t) :else 0.0)
      n (+ (prev n 0.0) (readback v 0.0))]
  [(readback v 0.0) n])
;; === swap 3 confirm
(let [t (+ (prev t 0.0) 1.0)
      v (mean (fill (rel 1.0) t) :else 0.0)
      n (+ (prev n 0.0) (readback (+ v 0.0) 0.0))]
  [(readback v 0.0) n])
```

Blickt es danach auf einen anderen Namen desselben Typs, gibt es gleich, was der zuletzt gab, wie ein `prev`, und nichts beginnt neu:

```fuga clean value=[0.0|0.0|0.0],[1.0|10.0|1.0],[2.0|20.0|3.0],[3.0|30.0|33.0],[4.0|40.0|73.0] size=2x1
(let [t (+ (prev t 0.0) 1.0)
      v (mean (fill (rel 1.0) t) :else 0.0)
      w (mean (fill (rel 1.0) (* 10.0 t)) :else 0.0)
      n (+ (prev n 0.0) (readback v 0.0))]
  [(readback v 0.0) (readback w 0.0) n])
;; === swap 3
(let [t (+ (prev t 0.0) 1.0)
      v (mean (fill (rel 1.0) t) :else 0.0)
      w (mean (fill (rel 1.0) (* 10.0 t)) :else 0.0)
      n (+ (prev n 0.0) (readback w 0.0))]
  [(readback v 0.0) (readback w 0.0) n])
```

Auch durch den Zustand eines `states` führt ein Weg ([[94-states]]): Hier geht `s` in `Some`, `b` ist das Bild darin, und seine Summe entscheidet, wann `st` wechselt. Ohne `confirm` läuft Fassung A weiter:

```fuga clean value=1x1[1.0],1x1[2.0],1x1[3.0],1x1[4.0]
(let [s (+ (prev s (fill (pixels 1 1) 0.0)) 1.0)
      st (states (None)
           ((None) (to (Some s) :after 0.0))
           ((Some b) (to (Some s) :when (> (readback (sum b) 0.0) 3.0))))]
  s)
;; === swap 3
(let [s (fill (pixels 1 1) 9.0)
      st (states (None)
           ((None) (to (Some s) :after 0.0))
           ((Some b) (to (Some s) :when (> (readback (sum b) 0.0) 3.0))))]
  s)
```

```fuga clean value=1x1[1.0],1x1[2.0],1x1[3.0],1x1[9.0]
(let [s (+ (prev s (fill (pixels 1 1) 0.0)) 1.0)
      st (states (None)
           ((None) (to (Some s) :after 0.0))
           ((Some b) (to (Some s) :when (> (readback (sum b) 0.0) 3.0))))]
  s)
;; === swap 3 confirm
(let [s (fill (pixels 1 1) 9.0)
      st (states (None)
           ((None) (to (Some s) :after 0.0))
           ((Some b) (to (Some s) :when (> (readback (sum b) 0.0) 3.0))))]
  s)
```

Ein Name in einem Muster von `match` steht für das, was `match` zerlegt; hier geht die Zelle des `prev` über `b` verloren, und ohne `confirm` läuft Fassung A weiter:

```fuga clean value=0.0,0.0,1.0,3.0,6.0,10.0
(let [t (+ (prev t 0.0) 1.0)
      s (fill (pixels 1 1) t)
      n (+ (prev n 0.0) (match (Some s) ((Some b) (readback (sum (prev b (fill (pixels 1 1) 0.0))) 0.0)) (_ 0.0)))]
  n)
;; === swap 3
(let [t (+ (prev t 0.0) 1.0)
      s (fill (pixels 1 1) t)
      n (+ (prev n 0.0) (match (Some s) ((Some b) (readback (sum b) 0.0)) (_ 0.0)))]
  n)
```

Der Name eines `let` steht für das, woran es ihn bindet, auch wo das `let` in einem Zweig steht; auch hier läuft ohne `confirm` Fassung A weiter:

```fuga clean value=0.0,2.0,5.0,9.0
(let [s (+ (prev s (fill (pixels 1 1) 0.0)) 1.0)
      n (+ (prev n 0.0) (if true (let [b (+ s 1.0)] (readback (sum b) 0.0)) 0.0))]
  n)
;; === swap 2
(let [s (fill (pixels 1 1) 9.0)
      n (+ (prev n 0.0) (if true (let [b (+ s 1.0)] (readback (sum b) 0.0)) 0.0))]
  n)
```

Wird das Bild im Zustand nur weitergereicht, ist es kein Weg:

```fuga clean value=1x1[1.0],1x1[2.0],1x1[3.0],1x1[9.0]
(let [s (+ (prev s (fill (pixels 1 1) 0.0)) 1.0)
      st (states (None)
           ((None) (to (Some s) :after 0.0))
           ((Some b) (to (Some b) :after 1.0)))]
  s)
;; === swap 3
(let [s (fill (pixels 1 1) 9.0)
      st (states (None)
           ((None) (to (Some s) :after 0.0))
           ((Some b) (to (Some b) :after 1.0)))]
  s)
```

## Modell

`read_back` sammelt, was über ein `readback` in die Logik fließen kann: Es beginnt bei jeder Zelle auf der CPU, jeder Nachricht und jedem `Save` und geht zurück durch alles, woraus deren Wert im Text kommt (`sources_of`), auch durch die Bedingungen darum. Hinter jedem `readback` auf diesem Weg liegt Zustand auf der GPU, der fest ist, auch der, auf den es selbst wartet. „Fließen kann“ liest das Modell so weit wie möglich: Hinter einem Feldpfad zählt der ganze Record, hinter einem Namen in der Gruppe eines `states` alles, was darin steht, und `size-of` zählt wie jede andere Rechnung.

```python
GATES = ('if', 'when', 'match', 'xfade', 'every-when', 'reset-when', 'for-each')     # their first part says whether what stands in them computes


def part_of(b, calls, side):
    """What gives a name its value, as given_in; the name of a pattern stands for what the form takes apart, one of a group for
    all that its states may put into the state."""
    given = given_in(b, calls, side)
    around = None if given or head_of(side.nodes.get(b.place)) == 'for-each' else side.nodes.get(b.place[:-1])
    if head_of(around) == 'states':
        return around, calls
    return (around.items[1], calls) if head_of(around) in PARTING else given


def expression_of(cell, side, calls=None):
    """What gives a cell its value, as its place and the calls around it (those of a cell of the text stand beside it): the
    expression bound to its name, what the innermost call hands the parameter, what a pattern takes apart, the collection of the
    name of an element, else the form."""
    form, calls = side.nodes.get(site(cell)), calls_around(cell) if calls is None else calls
    pairs = each_parts(form)[0] if head_of(form) == 'for-each' else ()
    given = next((part_of(b, calls, side) for b in side.facts.bindings if (b.place, b.name) == (site(cell), cell[1])), None)
    value, calls = given or (next((xs for x, xs in pairs if text_of(x) == cell[1]), form), calls)
    return value and value.path, calls


def sources_of(starts, side):
    """Everything the values of these expressions may come from, each with the calls around it, from outside in."""
    seen, todo = {}, list(starts)
    while todo:
        node, calls = todo.pop()
        if (node.path, calls) in seen:
            continue
        seen[node.path, calls] = node
        if isinstance(node, Seq):
            todo += [(n, calls) for n in node.items]
        if node.path in defops_at(side.facts) and node.path not in calls:     # a call, or a bare name that stands as a function
            todo += [(n, calls + (node.path,)) for n in defop_parts(defop_of(side, node))[3]]
        b = binding_at(node, side)
        given = b and part_of(b, calls, side)
        if given:
            todo.append(given)
        elif b and given_by(b, side):                    # the name of an element
            todo.append((given_by(b, side), calls))
    return seen


def conditions(place, calls, side):
    """What decides whether the expression at this place computes, there and around each of the calls that lead to it."""
    ways = [(place, calls)] + [(at, calls[:i]) for i, at in enumerate(calls)]
    return [(side.nodes[at[:i]].items[1], around) for at, around in ways for i in range(1, len(at))
            if at[i] > 1 and head_of(side.nodes.get(at[:i])) in GATES]


def in_logic(side, island):
    """Each expression of an island that has state on the CPU, sends or saves, with what decides whether it computes."""
    facts = side.facts
    acts = [n.path for n in forms_of(facts, 'send', 'emit', 'Save')]
    for root, calls in bodies_run(side, island):
        for place in state_places(facts) + acts:
            node = side.nodes.get(place)
            if node is None or not lies_in(place, root) or built_in(node, facts) == 'readback':
                continue
            if gives_gpu(node, calls, side):
                node = node.items[1] if head_of(node) == 'xfade' else None       # its weights lie on the CPU
            if node:
                yield node, calls
                yield from conditions(place, calls, side)


def read_back(side, island):
    """What gives state on the GPU of an island a value that may flow through a readback into the logic, as expression_of
    gives it."""
    reached = sources_of(in_logic(side, island), side)
    return sources_of([(node, calls) for (path, calls), node in reached.items() if built_in(node, side.facts) == 'readback'], side)
```
