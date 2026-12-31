---
type: page
title: "Die Knoten der Bibliothek in ganzen Sätzen"
---
# Die Knoten der Bibliothek in ganzen Sätzen

So erklärt Fugator in der Knotenliste und beim Schreiben im Text, was ein Knoten der Bibliothek tut ([[ADR-0191]]). Unter jedem Namen steht zuerst ein Satz oder zwei, und im Absatz darunter ein kleines Beispiel in Backticks. Beide lassen sich hier frei ändern; das Fenster nimmt sie beim nächsten Bau, und eine Kopie dieser Datei im Ordner `texte` neben dem Programm gilt beim nächsten Start. Es sind Erklärungen: Was gilt, sagen die Regeln, und wo eine Erklärung ihnen widerspricht, gelten die Regeln.

Die Namen in Backticks, etwa `low` und `high`, sind die der Eingänge, wie die Knotenliste sie zeigt. Jedes Beispiel ist ein ganzes Programm, das man in eine leere Datei schreiben kann. Ein eigener Knoten steht nicht hier: Zu ihm zeigt die Liste den Kommentar über seinem `defop`.

## Zahlen

### `+`

Zählt zusammen. Geht auch mit Vektoren, Farben und mehr als zwei Werten.

`(+ 1.0 2.0)`

### `-`

Zieht `b` von `a` ab. Mit einem Wert allein dreht es sein Vorzeichen um.

`(- 5.0 2.0)`

### `*`

Multipliziert. Eine Zahl neben einem Vektor oder einer Farbe macht alles daran größer oder kleiner.

`(* 0.5 (vec2 4.0 2.0))`

### `/`

Teilt `a` durch `b`. Zwei ganze Zahlen ergeben eine ganze.

`(/ 1.0 4.0)`

### `mod`

Der Rest beim Teilen zweier ganzer Zahlen. Damit zählt etwas im Kreis: 0, 1, 2, 0, 1, 2. Für Kommazahlen gibt es `fract` und `cycle`.

`(mod 7 3)`

### `min`

Der kleinere von beiden. So wird etwas nie größer als eine Grenze.

`(min 0.8 1.0)`

### `max`

Der größere von beiden. So wird etwas nie kleiner als eine Grenze.

`(max 0.0 -0.3)`

### `clamp`

Hält `x` zwischen `low` und `high`.

`(clamp 1.7 0.0 1.0)`

### `mix`

Mischt zwei Werte: bei `t` 0 kommt `a`, bei 1 kommt `b`, dazwischen ein Gemisch.

`(mix 0.0 10.0 0.25)`

### `lerp`

Dasselbe wie `mix`. Eigene Arten von Werten lernen das Mischen unter diesem Namen.

`(lerp 0.0 10.0 0.25)`

### `abs`

Der Betrag: lässt das Minus weg.

`(abs -0.5)`

### `floor`

Rundet ab. Das Ergebnis bleibt eine Kommazahl.

`(floor 2.7)`

### `ceil`

Rundet auf. Das Ergebnis bleibt eine Kommazahl.

`(ceil 2.1)`

### `round`

Rundet zur nächsten ganzen Zahl. Das Ergebnis bleibt eine Kommazahl.

`(round 2.6)`

### `fract`

Was hinter dem Komma steht: wächst `x`, läuft es immer wieder von 0 bis 1.

`(fract 2.75)`

### `int`

Macht aus einer Kommazahl eine ganze und lässt weg, was hinter dem Komma steht.

`(int 2.7)`

### `float`

Macht aus einer ganzen Zahl eine Kommazahl.

`(* 0.5 (float 3))`

### `floor-int`

Rundet ab und gibt eine ganze Zahl.

`(floor-int 2.7)`

### `ceil-int`

Rundet auf und gibt eine ganze Zahl.

`(ceil-int 2.1)`

### `round-int`

Rundet zur nächsten ganzen Zahl und gibt sie als solche.

`(round-int 2.6)`

### `step`

Ein harter Sprung: 0, solange `x` unter `edge` liegt, sonst 1.

`(step 0.5 0.7)`

### `smoothstep`

Ein weicher Übergang: 0 bis `low`, 1 ab `high`, dazwischen steigt es sanft an.

`(smoothstep 0.0 1.0 0.3)`

### `ease-in`

Beginnt langsam und wird schneller, für ein `t` von 0 bis 1.

`(ease-in 0.5)`

### `ease-out`

Beginnt schnell und wird langsamer, für ein `t` von 0 bis 1.

`(ease-out 0.5)`

### `ease-in-out`

Beginnt und endet langsam, für ein `t` von 0 bis 1.

`(ease-in-out 0.25)`

### `sqrt`

Die Quadratwurzel.

`(sqrt 9.0)`

### `pow`

`x` hoch `y`.

`(pow 2.0 3.0)`

### `exp`

e hoch `x`. Mit einem Minus davor klingt etwas sanft ab.

`(exp -1.0)`

### `log`

Der natürliche Logarithmus, die Umkehrung von `exp`.

`(log 2.0)`

### `sin`

Der Sinus: eine Welle zwischen -1 und 1. Eine volle Welle ist `tau` lang.

`(sin (* tau (cycle now (seconds 4.0))))`

### `cos`

Der Kosinus: dieselbe Welle wie `sin`, beginnt aber bei 1.

`(cos (* tau (cycle now (seconds 4.0))))`

### `tan`

Der Tangens eines Winkels, im Bogenmaß.

`(tan 0.5)`

### `asin`

Der Winkel, dessen Sinus `x` ist, für ein `x` von -1 bis 1.

`(asin 0.5)`

### `acos`

Der Winkel, dessen Kosinus `x` ist, für ein `x` von -1 bis 1.

`(acos 0.5)`

### `atan`

Der Winkel, dessen Tangens `x` ist.

`(atan 1.0)`

### `atan2`

Der Winkel zum Punkt mit diesem `x` und `y`, einmal rundherum. Das `y` steht vorn.

`(atan2 1.0 1.0)`

## Bedingungen

### `if`

Wenn `test` stimmt, kommt `then`, sonst `else`. Gerechnet wird nur, was gebraucht wird.

`(if (< 1 2) 1.0 0.0)`

### `=`

Ob beide gleich sind.

`(= 3 3)`

### `not=`

Ob beide verschieden sind.

`(not= 3 4)`

### `<`

Ob `a` kleiner ist als `b`.

`(< 1.0 2.0)`

### `<=`

Ob `a` kleiner ist als `b` oder gleich.

`(<= 2.0 2.0)`

### `>`

Ob `a` größer ist als `b`.

`(> 2.0 1.0)`

### `>=`

Ob `a` größer ist als `b` oder gleich.

`(>= 2.0 2.0)`

### `not`

Dreht um: aus wahr wird falsch.

`(not (= 1 2))`

### `and`

Wahr, wenn beides stimmt.

`(and (< 0 1) (< 1 2))`

### `or`

Wahr, wenn eins von beiden stimmt oder beide.

`(or (< 2 1) (< 1 2))`

### `select`

Wählt in einem Bild für jeden Bildpunkt einzeln. Gerechnet wird immer beides.

`(generate (rel 1.0) (fn [p] (select (< p.uv.x 0.5) (rgb 1.0 0.0 0.0) (rgb 0.0 0.0 1.0))))`

## Vektoren

### `vec2`

Zwei Kommazahlen zusammen, etwa ein Ort im Bild. Eine einzige Zahl gilt für beide.

`(vec2 0.5 0.25)`

### `vec3`

Drei Kommazahlen zusammen, etwa ein Ort im Raum. Eine einzige Zahl gilt für alle.

`(vec3 0.0 1.0 0.5)`

### `ivec2`

Zwei ganze Zahlen zusammen, etwa Spalte und Zeile.

`(ivec2 3 4)`

### `ivec3`

Drei ganze Zahlen zusammen.

`(ivec3 1 2 3)`

### `length`

Wie lang ein Vektor ist, also wie weit ein Punkt vom Punkt 0, 0 weg ist.

`(length (vec2 3.0 4.0))`

### `distance`

Wie weit zwei Punkte voneinander weg sind.

`(distance (vec2 0.0 0.0) (vec2 3.0 4.0))`

### `normalize`

Behält die Richtung und macht die Länge zu 1.

`(normalize (vec2 3.0 4.0))`

### `limit-length`

Kürzt einen Vektor, der länger ist als `most`, und lässt kürzere, wie sie sind.

`(limit-length (vec2 3.0 4.0) 1.0)`

### `dot`

Wie sehr zwei Richtungen übereinstimmen: 0, wenn sie im rechten Winkel stehen.

`(dot (vec2 1.0 0.0) (vec2 0.5 0.5))`

### `cross`

Ein Vektor, der auf zwei anderen im Raum senkrecht steht.

`(cross (vec3 1.0 0.0 0.0) (vec3 0.0 1.0 0.0))`

### `unit-circle`

Ein Punkt auf dem Kreis mit Radius 1. `turns` zählt Umdrehungen: 0.25 ist eine Vierteldrehung.

`(unit-circle (cycle now (seconds 8.0)))`

### `angle-of`

Der Winkel, in den ein Vektor zeigt, im Bogenmaß.

`(angle-of (vec2 1.0 1.0))`

### `rotate`

Dreht einen Vektor. Der Winkel zählt im Bogenmaß: eine ganze Drehung ist `tau`.

`(rotate (vec2 1.0 0.0) (* tau 0.25))`

## Farben

### `rgb`

Eine Farbe aus Rot, Grün und Blau, jedes von 0 bis 1.

`(rgb 1.0 0.5 0.0)`

### `rgba`

Eine Farbe mit Deckkraft: Bei `alpha` 0 ist sie durchsichtig, bei 1 deckt sie ganz.

`(rgba 1.0 0.5 0.0 0.5)`

### `over`

Legt `above` über `below`, Farben oder ganze Bilder.

`(over (rgb 0.0 0.0 1.0) (rgba 1.0 0.0 0.0 0.5))`

### `fade`

Blendet eine Farbe aus: Bei `by` 0 ist sie weg, bei 1 ganz da.

`(fade (rgb 1.0 0.5 0.0) 0.3)`

### `shift-hue`

Dreht den Farbton im Farbkreis. 1 ist einmal rundherum.

`(shift-hue (rgb 1.0 0.0 0.0) (cycle now (seconds 10.0)))`

### `luma`

Wie hell eine Farbe wirkt, als eine Zahl.

`(luma (rgb 0.2 0.8 0.4))`

### `gradient-map`

Ein Farbverlauf: Bei `x` 0 kommt die erste Farbe, bei 1 die letzte. Es dürfen mehr als zwei sein.

`(gradient-map 0.3 (rgb 0.0 0.0 0.3) (rgb 1.0 0.6 0.0) (rgb 1.0 1.0 1.0))`

### `paper-grain`

Legt eine Körnung wie von Papier über ein Bild. `strength` geht von 0 bis 1.

`(paper-grain (fill (rel 1.0) (rgb 0.9 0.8 0.6)) 0.5)`

## Zufall

### `random`

Eine zufällige Zahl von 0 bis 1, in jedem Tick eine neue. Mit einer anderen `id` kommt eine andere.

`(random 1)`

### `random2`

Zwei zufällige Zahlen von 0 bis 1 als `Vec2`, in jedem Tick neue.

`(random2 1)`

### `random3`

Drei zufällige Zahlen von 0 bis 1 als `Vec3`, in jedem Tick neue.

`(random3 1)`

### `hash`

Eine ganze Zahl, die wie gewürfelt aussieht, für dasselbe `x` aber immer dieselbe ist.

`(hash 7)`

### `hash-float`

Eine Zahl von 0 bis 1, die wie gewürfelt aussieht, für dasselbe `x` aber immer dieselbe ist.

`(for-each [i (range 5)] (hash-float i))`

### `noise2`

Sanfter Zufall in der Fläche: Nachbarpunkte bekommen ähnliche Werte, von -1 bis 1.

`(generate (rel 1.0) (fn [p] (rgb (noise2 (* 8.0 p.uv)) 0.0 0.0)))`

### `noise3`

Sanfter Zufall im Raum. Nimm die Zeit als dritte Zahl, dann bewegt sich das Muster.

`(noise3 (vec3 0.5 0.5 (seconds now)))`

### `fbm`

Rauschen in mehreren Feinheiten übereinander, wie Wolken. `octaves` sagt, wie viele.

`(generate (rel 1.0) (fn [p] (rgb (fbm (* 4.0 p.uv)) 0.0 0.0)))`

## Zeit

### `now`

Die Zeit der Show. `(seconds now)` macht eine Zahl daraus.

`(seconds now)`

### `time-scaled`

Eine Zeit mit eigenem Tempo: Mit 2.0 läuft sie doppelt so schnell wie die Show, mit 0.0 steht sie. Ändert sich das Tempo, geht sie ohne Sprung weiter.

`(cycle (time-scaled 2.0) (seconds 4.0))`

### `tick-dt`

Wie lang ein Tick dauert. Damit läuft etwas auf jedem Rechner gleich schnell.

`(let [x (+ (prev x 0.0) (* 0.5 (seconds tick-dt)))] x)`

### `wall-clock`

Datum und Uhrzeit des Rechners.

`wall-clock.time`

### `seconds`

Macht aus einer Zahl eine Zeitspanne in Sekunden, und aus einer Zeit wieder eine Zahl.

`(seconds now)`

### `cycle`

Läuft in der Zeit `length` von 0 bis 1 und beginnt dann von vorn, etwa alle vier Sekunden mit `(seconds 4.0)`.

`(cycle now (seconds 4.0))`

### `anim-at`

Der Wert einer Animation zur Zeit `t`. Sie geht durch Anker, und zwischen zweien ziehen zwei Griffe an ihr.

`(defrecord Punkt (t Duration) (x Float)) (let [a (anim (list (Punkt :t (seconds 0) :x 0.0) (Punkt :t (seconds 1) :x 0.0) (Punkt :t (seconds 1) :x 1.0) (Punkt :t (seconds 2) :x 1.0)))] (match (anim-at a (seconds (* 2.0 (cycle now (seconds 2.0))))) ((Some k) k.x) ((None) 0.0)))`

### `days-between`

Wie viele Tage von einem Datum bis zum anderen vergehen.

`(days-between 2026-12-24 2027-01-06)`

### `time-between?`

Ob eine Uhrzeit zwischen zwei anderen liegt, auch über Mitternacht.

`(time-between? wall-clock.time 22:00 06:00)`

### `format-time`

Schreibt eine Zeit als Text, nach einem Muster aus Buchstaben.

`(format-time wall-clock "HH:mm")`

### `parse-time`

Liest eine Uhrzeit aus einem Text.

`(parse-time "18:30")`

### `parse-date`

Liest ein Datum aus einem Text.

`(parse-date "2027-01-06")`

### `parse-wall-time`

Liest Datum und Uhrzeit aus einem Text.

`(parse-wall-time "2027-01-06 18:30:00")`

## Partitur

### `clip`

Ein Clip für eine Partitur: Der Wert gilt ab dieser Zeit. Mit `:until` hört er auf, mit `:fade-in` und `:fade-out` blendet er ein und aus.

`(let [start (prev start now)] (play (score [(clip 0.8 (seconds 0) :fade-in (seconds 2))]) (- now start) (fn [x t] x) :else 0.0))`

### `score`

Eine Partitur aus Clips: eine Timeline, die ein Programm selbst aufnehmen und bearbeiten kann. Jeder Clip bekommt darin seine Nummer. Mit einem Typ statt der Liste ist sie leer.

`(count (clips (score [(clip "rot" (seconds 0)) (clip "blau" (seconds 5))])))`

### `clips`

Alle Clips einer Partitur als Liste, der früheste zuerst.

`(for-each [c (clips (score [(clip "blau" (seconds 5)) (clip "rot" (seconds 0))]))] c.what)`

### `score-at`

Der Clip, der zu dieser Zeit gilt, wenn da einer ist. Liegen zwei übereinander, gilt der spätere.

`(let [start (prev start now)] (match (score-at (score [(clip "rot" (seconds 3))]) (- now start)) ((Some c) c.what) ((None) "noch nichts")))`

### `play`

Spielt eine Partitur ab: Der `fn` bekommt den Wert des Clips und die Zeit seit seinem Anfang. Wo ein Clip ein- oder ausblendet, mischt `play`, und wo keiner liegt, gilt `:else`.

`(let [start (prev start now)] (play (score [(clip 2.0 (seconds 0)) (clip 0.5 (seconds 4))]) (- now start) (fn [speed t] (* speed (seconds t))) :else 0.0))`

### `record`

Nimmt einen Wert auf: Wo er sich ändert, beginnt ein neuer Clip. Mit `prev` wächst die Partitur von Tick zu Tick weiter.

`(let [start (prev start now) log (record (prev log (score Int)) (- now start) (int (seconds now)))] (match (score-at log (- now start)) ((Some c) c.what) ((None) 0)))`

### `edit`

Bearbeitet eine Partitur mit einer Liste von Griffen, einer nach dem anderen: `Insert`, `Remove` und `Replace`.

`(count (clips (edit (score [(clip 1.0 (seconds 0))]) [(Insert (clip 0.5 (seconds 2))) (Remove 0)])))`

### `Insert`

Ein Griff für `edit`: legt einen neuen Clip in die Partitur.

`(count (clips (edit (score Float) [(Insert (clip 0.5 (seconds 2)))])))`

### `Remove`

Ein Griff für `edit`: nimmt den Clip mit dieser Nummer heraus. Gibt es ihn nicht, ändert sich nichts.

`(count (clips (edit (score [(clip 0.5 (seconds 2))]) [(Remove 0)])))`

### `Replace`

Ein Griff für `edit`: setzt einen anderen Clip an die Stelle des Clips mit dieser Nummer, etwa denselben mit einem neuen Anfang.

`(for-each [c (clips (edit (score [(clip 0.5 (seconds 2))]) [(Replace 0 (clip 0.5 (seconds 3)))]))] c.at)`

## Gedächtnis

### `prev`

Der Wert von vorhin: was `x` im vorigen Tick war, und beim ersten Mal `start`. So zählt etwas weiter.

`(let [n (+ (prev n 0) 1)] n)`

### `hold-when`

Nimmt `x`, solange `test` stimmt, und hält sonst den letzten Wert fest.

`(hold-when (< (cycle now (seconds 2.0)) 0.5) (seconds now) :init 0.0)`

### `smooth`

Folgt `x` weich statt sprunghaft. Je größer `time`, desto träger.

`(smooth (if (< (cycle now (seconds 4.0)) 0.5) 0.0 1.0) 0.3)`

### `delay`

Was `x` vor `time` Sekunden war.

`(delay (cycle now (seconds 4.0)) 0.5)`

### `debounce`

Nimmt einen neuen Wert erst, wenn er `time` Sekunden lang gleich geblieben ist. Das hält Flackern fern.

`(debounce (< (cycle now (seconds 4.0)) 0.5) 0.2)`

### `history`

Die letzten Werte von `x` als Liste, der neueste zuerst. `depth` sagt, wie viele.

`(history (cycle now (seconds 4.0)) :depth 10)`

### `changed?`

Wahr in dem Tick, in dem sich `x` geändert hat.

`(changed? (floor-int (seconds now)))`

### `rising`

Wahr in dem Tick, in dem aus falsch wahr wird.

`(rising (< (cycle now (seconds 2.0)) 0.5))`

### `falling`

Wahr in dem Tick, in dem aus wahr falsch wird.

`(falling (< (cycle now (seconds 2.0)) 0.5))`

### `time-true`

Wie lange `x` schon ohne Unterbrechung wahr ist.

`(seconds (time-true (< (cycle now (seconds 4.0)) 0.5)))`

### `first?`

Wahr im ersten Tick, und in einem Zweig in dem Tick, in dem er zum ersten Mal läuft. Nach einem `reset-when` gilt es wieder.

`(first?)`

### `since-enter`

Wie lange dieser Zweig schon läuft. Damit beginnt etwas von vorn, wenn man ihn betritt.

`(if (< (cycle now (seconds 4.0)) 0.5) (seconds (since-enter)) 0.0)`

### `entered?`

Wahr in dem Tick, in dem dieser Zweig anfängt.

`(if (< (cycle now (seconds 4.0)) 0.5) (entered?) false)`

### `reset-when`

Lässt alles, was sich `x` gemerkt hat, von vorn beginnen, sobald `test` stimmt.

`(reset-when (rising (< (cycle now (seconds 4.0)) 0.5)) (let [n (+ (prev n 0) 1)] n))`

### `every-when`

Rechnet `x` ganz am Anfang und immer, wenn `test` stimmt, und hält dazwischen das letzte Ergebnis.

`(every-when (pulse-rate 2.0) (random 1))`

### `every`

Rechnet `x` nur in jedem so vielten Tick und hält dazwischen das letzte Ergebnis.

`(every 30 (random 1))`

### `pulse-every`

Wahr in jedem so vielten Tick. `phase` verschiebt den Schlag um so viele Ticks.

`(pulse-every 30)`

### `pulse-rate`

Wahr so viele Male in der Sekunde.

`(pulse-rate 2.0)`

### `readback`

Holt einen Wert von der Grafikkarte zurück. Er kommt etwas später an; bis dahin gilt `start`.

`(readback (mean (generate (rel 0.1) (fn [p] p.uv.x)) :else 0.0) 0.0)`

## Listen

### `for-each`

Rechnet `y` für jedes Element von `xs` und gibt die Ergebnisse als Liste.

`(for-each [x [1 2 3]] (* 10 x))`

### `range`

Die ganzen Zahlen von 0 an, so viele wie `count`.

`(range 5)`

### `count`

Wie viele Elemente eine Liste hat.

`(count [4 5 6])`

### `append`

Hängt die Elemente einer Liste hinten an eine andere.

`(append [1 2] [3 4])`

### `filter`

Behält nur die Elemente, für die der Test stimmt.

`(filter [1 2 3 4] (fn [x] (< 2 x)))`

### `fold`

Macht aus einer Liste einen einzigen Wert: Sie beginnt mit `start` und rechnet Element für Element daraus den nächsten. Hier entsteht so eine Summe.

`(fold 0 [1 2 3] (fn [so-far x] (+ so-far x)))`

### `iterate`

Rechnet denselben Schritt mehrmals hintereinander, jedes Mal mit dem Ergebnis von davor.

`(iterate 1.0 5 (fn [x i] (* 2.0 x)))`

### `sum`

Zählt alle Elemente zusammen.

`(sum [1.0 2.0 3.0])`

### `mean`

Der Durchschnitt. Ist die Liste leer, kommt `else`.

`(mean [1.0 2.0 6.0] :else 0.0)`

### `min-of`

Das kleinste Element. Ist die Liste leer, kommt `else`.

`(min-of [3.0 1.0 2.0] :else 0.0)`

### `max-of`

Das größte Element. Ist die Liste leer, kommt `else`.

`(max-of [3.0 1.0 2.0] :else 0.0)`

### `any`

Ob wenigstens ein Element wahr ist.

`(any (for-each [x [1 2 3]] (< 2 x)))`

### `all`

Ob alle Elemente wahr sind.

`(all (for-each [x [1 2 3]] (< 0 x)))`

### `first`

Das erste Element, wenn es eins gibt. Mit `or-else` sagst du, was sonst gilt.

`(or-else (first [4 5 6]) 0)`

### `last`

Das letzte Element, wenn es eins gibt. Mit `or-else` sagst du, was sonst gilt.

`(or-else (last [4 5 6]) 0)`

### `at`

Das Element an diesem Platz, wenn es ihn gibt. Gezählt wird ab 0.

`(or-else (at [4 5 6] 1) 0)`

### `set-at`

Dieselbe Liste, nur steht an diesem Platz jetzt `x`. Gezählt wird ab 0.

`(set-at [4 5 6] 1 9)`

### `take`

Die ersten Elemente, so viele wie `count`.

`(take [1 2 3 4] 2)`

### `take-last`

Die letzten Elemente, so viele wie `count`.

`(take-last [1 2 3 4] 2)`

### `drop`

Alles außer den ersten Elementen, so vielen wie `count`.

`(drop [1 2 3 4] 1)`

### `drop-last`

Alles außer dem letzten Element.

`(drop-last [1 2 3 4])`

### `find`

Das erste Element, für das der Test stimmt, wenn es eins gibt.

`(or-else (find [1 2 3 4] (fn [x] (< 2 x))) 0)`

### `find-last`

Das letzte Element, für das der Test stimmt, wenn es eins gibt.

`(or-else (find-last [1 2 3 4] (fn [x] (< 2 x))) 0)`

### `remove-where`

Wirft die Elemente weg, für die der Test stimmt.

`(remove-where [1 2 3 4] (fn [x] (< 2 x)))`

### `update-where`

Ändert die Elemente, für die der Test stimmt, und lässt die anderen, wie sie sind.

`(update-where [1 2 3 4] (fn [x] (< 2 x)) (fn [x] (* 10 x)))`

### `flatten`

Macht aus einer Liste von Listen eine einzige.

`(flatten [[1 2] [3 4]])`

### `reverse`

Dreht die Reihenfolge um.

`(reverse [1 2 3])`

### `sort`

Ordnet nach der Größe, das kleinste zuerst.

`(sort [3 1 2])`

### `sort-by`

Ordnet nach dem, was du aus jedem Element rechnest, das kleinste zuerst.

`(sort-by [3 1 2] (fn [x] (- x)))`

### `group-by`

Teilt eine Liste in Gruppen: Was denselben Wert ergibt, kommt zusammen in eine Map.

`(group-by [1 2 3 4] (fn [x] (mod x 2)))`

### `distinct`

Lässt weg, was schon einmal da war.

`(distinct [1 2 1 3 2])`

### `contains?`

Ob `x` in der Liste steht.

`(contains? [1 2 3] 2)`

### `bounded`

Schneidet eine Liste ab, die länger ist als `most`. Die Grafikkarte braucht so eine Grenze.

`(bounded [1 2 3 4] 3)`

### `retain`

Behält Elemente, die verschwinden, noch eine Weile, damit sie ausblenden können: `alive` sagt, ob eines noch da ist.

`(for-each [r (retain (range (if (< (cycle now (seconds 4.0)) 0.5) 3 1)) :key (fn [x] x) :for 1.0) :key r.value] (smooth (if r.alive 1.0 0.0) 0.3))`

### `added`

Die Elemente, die im vorigen Tick noch nicht da waren. `key` sagt, woran man eines wiedererkennt.

`(added (range (if (< (cycle now (seconds 4.0)) 0.5) 3 1)) :key (fn [x] x))`

### `removed`

Die Elemente, die im vorigen Tick noch da waren und jetzt fehlen. `key` sagt, woran man eines wiedererkennt.

`(removed (range (if (< (cycle now (seconds 4.0)) 0.5) 3 1)) :key (fn [x] x))`

### `merge`

Führt zwei Quellen von Ereignissen zusammen, etwa die Tasten zweier Keyboards.

`(MidiIn a :device "links") (MidiIn b :device "rechts") (count (merge (port a notes) (port b notes)))`

### `gather`

Die Ereignisse seit dem letzten Mal, als `test` stimmte, als Liste. Danach beginnt sie leer von vorn.

`(MidiIn a) (count (gather (pulse-rate 1.0) (port a notes)))`

## Paare und Maps

### `pair`

Zwei Werte zusammen. Man liest sie mit `.first` und `.second` hinter dem Namen.

`(let [p (pair 1 "eins")] p.second)`

### `get`

Der Wert zu einem Schlüssel, wenn die Map einen hat.

`(or-else (get {"rot" 1 "blau" 2} "blau") 0)`

### `entries`

Alle Einträge einer Map als Liste von Paaren aus Schlüssel und Wert.

`(for-each [[name x] (entries {"rot" 1 "blau" 2})] x)`

### `keys`

Alle Schlüssel einer Map als Liste.

`(keys {"rot" 1 "blau" 2})`

### `values`

Alle Werte einer Map als Liste.

`(values {"rot" 1 "blau" 2})`

### `put`

Dieselbe Map mit diesem Wert zu diesem Schlüssel.

`(values (put {"rot" 1} "blau" 2))`

### `remove`

Dieselbe Map ohne diesen Schlüssel.

`(keys (remove {"rot" 1 "blau" 2} "rot"))`

### `from-entries`

Macht aus einer Liste von Paaren eine Map.

`(keys (from-entries [(pair "rot" 1) (pair "blau" 2)]))`

## Was fehlen kann

### `or-else`

Der Wert, wenn es einen gibt, sonst `else`.

`(or-else (first [4 5 6]) 0)`

### `and-then`

Rechnet weiter, wenn es einen Wert gibt, und bleibt sonst leer.

`(or-else (and-then (first [4 5 6]) (fn [x] (Some (* 10 x)))) 0)`

### `is-none`

Ob hier kein Wert ist.

`(is-none (first (list Int)))`

### `Some`

Ein Wert, der auch fehlen könnte und da ist. Das Gegenstück heißt `(None)`.

`(or-else (if (< 1 2) (Some 5) (None)) 0)`

### `Ok`

Ein Ergebnis, das gelungen ist. Das Gegenstück ist `Err`.

`(or-else (if (< 1 2) (Ok 5) (Err "zu groß")) 0)`

### `Err`

Ein Ergebnis, das misslungen ist, mit dem Grund. Das Gegenstück ist `Ok`.

`(or-else (if (< 2 1) (Ok 5) (Err "zu groß")) 0)`

### `oks`

Nur, was gelungen ist, aus einer Liste von Ergebnissen.

`(oks (for-each [i [0 1 9]] (catch (at! [4 5 6] i))))`

### `catch`

Fängt auf, wenn etwas scheitert: gibt `Ok` mit dem Wert oder `Err` mit dem Grund.

`(or-else (catch (at! [4 5 6] 9)) 0)`

### `first!`

Das erste Element. Ist die Liste leer, scheitert es; `first` ist vorsichtiger.

`(first! [4 5 6])`

### `last!`

Das letzte Element. Ist die Liste leer, scheitert es; `last` ist vorsichtiger.

`(last! [4 5 6])`

### `at!`

Das Element an diesem Platz, ab 0 gezählt. Gibt es ihn nicht, scheitert es; `at` ist vorsichtiger.

`(at! [4 5 6] 1)`

### `get!`

Der Wert zu einem Schlüssel. Fehlt er, scheitert es; `get` ist vorsichtiger.

`(get! {"rot" 1 "blau" 2} "blau")`

## Texte

### `str`

Macht einen Text aus einem Wert und hängt mehrere aneinander.

`(str "Runde " 3)`

### `format`

Setzt Werte in einen Text ein, dort, wo `{}` steht. `{:.1}` rundet auf eine Stelle hinter dem Komma.

`(format "{:.1} Sekunden" 2.54)`

### `join`

Hängt eine Liste von Texten aneinander, mit `between` dazwischen.

`(join ["rot" "blau"] ", ")`

### `split`

Zerlegt einen Text überall dort, wo `at` steht.

`(split "rot,blau,grün" ",")`

### `upper`

Schreibt alles groß.

`(upper "hallo")`

### `lower`

Schreibt alles klein.

`(lower "HALLO")`

### `trim`

Lässt Leerzeichen am Anfang und am Ende weg.

`(trim "  hallo ")`

### `starts-with?`

Ob ein Text mit `start` beginnt.

`(starts-with? "hallo" "ha")`

### `chars`

Die Zeichen eines Textes als Liste, eins nach dem anderen.

`(chars "hallo")`

### `graphemes`

Wie viele Zeichen ein Text hat, so gezählt, wie man sie sieht.

`(graphemes "hallo")`

### `drop-last-grapheme`

Lässt das letzte Zeichen weg, wie die Rücktaste.

`(drop-last-grapheme "hallo")`

### `parse-int`

Liest eine ganze Zahl aus einem Text, wenn eine darin steht.

`(or-else (parse-int "42") 0)`

### `parse-float`

Liest eine Kommazahl aus einem Text, wenn eine darin steht. Sie hat einen Punkt.

`(or-else (parse-float "0.5") 0.0)`

## Bilder

### `fill`

Ein Bild, das überall denselben Wert hat.

`(fill (rel 1.0) (rgb 0.1 0.0 0.3))`

### `generate`

Rechnet ein Bild, jeden Bildpunkt einzeln. `p.uv` sagt, wo er liegt: links oben ist 0 und 0, rechts unten 1 und 1.

`(generate (rel 1.0) (fn [p] (rgb p.uv.x p.uv.y 0.5)))`

### `rel`

Eine Größe im Verhältnis zum Bild: 1 ist ganz so groß, 0.5 halb so breit und halb so hoch.

`(fill (rel 0.5) (rgb 1.0 0.5 0.0))`

### `pixels`

Eine Größe in Bildpunkten.

`(fill (pixels 320 180) (rgb 1.0 0.5 0.0))`

### `vox`

Die Größe eines Volumens, also eines Bilds mit Tiefe.

`(mean (generate (vox 4 4 4) (fn [p] p.uvw.z)) :else 0.0)`

### `size-of`

Wie groß ein Bild ist. Damit wird ein neues genauso groß.

`(let [bild (fill (rel 0.5) (rgb 1.0 0.5 0.0))] (fill (size-of bild) (rgb 0.0 0.0 1.0)))`

### `sample`

Liest ein Bild an einer Stelle von 0 bis 1 und mischt die Nachbarn. So lässt es sich verzerren.

`(let [bild (generate (rel 1.0) (fn [p] (rgb p.uv.x p.uv.y 0.5)))] (generate (rel 1.0) (fn [p] (sample bild (* 2.0 p.uv) :edge :mirror))))`

### `texel`

Liest genau einen Bildpunkt, gezählt ab 0.

`(let [bild (generate (rel 1.0) (fn [p] (rgb p.uv.x p.uv.y 0.5)))] (generate (rel 1.0) (fn [p] (texel bild (+ p.px (ivec2 10 0))))))`

## Zeichnen

### `draw-strokes`

Zeichnet Striche: von jedem Element seine Kurve, mit Breite und Farbe.

`(defrecord Strich (curve (Curve Vec2)) (width Float) (color Color)) (draw-strokes [(Strich :curve (curve [(vec2 -2.0 0.0) (vec2 -1.0 2.0) (vec2 1.0 -2.0) (vec2 2.0 0.0)]) :width 0.2 :color (rgb 1.0 0.5 0.0))])`

### `draw`

Zeichnet ein Netz aus Dreiecken. `:fragment` sagt, welche Farbe jeder Punkt bekommt.

`(draw (mesh [(vec2 -1.0 -1.0) (vec2 1.0 -1.0) (vec2 0.0 1.0)]) :fragment (fn [f i] (rgb 1.0 0.5 0.0)))`

### `mesh`

Ein Netz aus Dreiecken: Je drei Punkte der Liste sind eins.

`(draw (mesh [(vec2 -1.0 -1.0) (vec2 1.0 -1.0) (vec2 0.0 1.0)]) :fragment (fn [f i] (rgb 1.0 0.5 0.0)))`

### `curve`

Eine Kurve aus vier Punkten: Anfang, zwei Griffe, die an ihr ziehen, und Ende. Je drei weitere hängen ein Stück an.

`(length-of (curve [(vec2 -2.0 0.0) (vec2 -1.0 2.0) (vec2 1.0 -2.0) (vec2 2.0 0.0)]))`

### `fit-curve`

Legt eine glatte Kurve durch viele Punkte. Je größer `tolerance`, desto weiter darf sie danebenliegen.

`(length-of (fit-curve [(vec2 0.0 0.0) (vec2 1.0 0.8) (vec2 2.0 1.0) (vec2 3.0 0.7)] :tolerance 0.1))`

### `points`

Die Punkte einer Kurve als Liste, auch ihre Griffe.

`(count (points (curve [(vec2 0.0 0.0) (vec2 1.0 1.0) (vec2 2.0 1.0) (vec2 3.0 0.0)])))`

### `length-of`

Wie lang eine Kurve ist.

`(length-of (curve [(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 2.0 0.0) (vec2 3.0 0.0)]))`

### `camera`

Von wo man auf das Gezeichnete blickt: `eye` ist das Auge, `target`, wohin es schaut, und `fov`, wie weit es sieht, in Grad.

`(draw (mesh [(vec2 -1.0 -1.0) (vec2 1.0 -1.0) (vec2 0.0 1.0)]) :fragment (fn [f i] (rgb 1.0 0.5 0.0)) :camera (camera :eye (vec3 2.0 1.0 4.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 45.0))`

### `project`

Wo eine Fläche im Raum getroffen wird, wenn man im Bild auf eine Stelle zeigt. Trifft man sie nicht, kommt nichts.

`(match (project (vec2 1.0 0.5) (pose)) ((Some h) h.pos) ((None) (vec2 0.0 0.0)))`

## Lagen im Raum

### `pose`

Eine Lage im Raum: wo etwas ist, wie es gedreht ist und wie groß.

`(place (pose :pos (vec3 1.0 0.0 0.0) :scale 2.0) (vec3 1.0 1.0 0.0))`

### `compose`

Setzt eine Lage in eine andere, wie eine Hand an einem Arm.

`(let [hand (compose (pose :pos (vec3 1.0 0.0 0.0)) (pose :pos (vec3 0.0 2.0 0.0)))] hand.pos)`

### `invert`

Die umgekehrte Lage: Sie macht rückgängig, was die andere tut.

`(let [zurück (invert (pose :pos (vec3 1.0 0.0 0.0)))] zurück.pos)`

### `place`

Bringt einen Punkt an seinen Ort in einer Lage.

`(place (pose :pos (vec3 1.0 0.0 0.0)) (vec3 0.0 1.0 0.0))`

### `turn`

Eine Drehung um eine Achse. Der Winkel zählt im Bogenmaß: eine ganze Drehung ist `tau`.

`(place (pose :rot (turn (vec3 0.0 0.0 1.0) (* tau 0.25))) (vec3 1.0 0.0 0.0))`
