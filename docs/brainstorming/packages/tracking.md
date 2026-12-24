# Tracking: Fragen zum Entscheiden

Paket Tracking, [Issue #737](https://github.com/fugator/fugator/issues/737). Stand vor der ersten Karte: 24.12.2026, geprüft am gemeinsamen Zweig von Pull Request 728 (2cdd25e1), der vor dem Bau auf `main` kommt. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Das Paket sagt, wie die Leute vor einer Kamera in ein Programm kommen: mit einer weiteren Art von Gerät, `Tracker`, nach denselben Sätzen wie Mikrofon, Keyboard und Touch. Eine neue Form gibt es nicht.

   ```fuga
   (Tracker koerper :api :azure-kinect)
   (count (port koerper bodies))
   ```

   Das ist die Zahl der Leute, die der Sensor gerade sieht.
2. Zwei Punkte bekommen eine Karte: was ein Programm von jemandem weiß (K1), und was aus den Leuten im Bild wird, wenn der Sensor ausfällt (K2). Bei beiden empfehle ich A.
3. Ohne Karte entscheidet dein Merge drei Wurzeln und Konflikte, sechs kleine Fragen und fünf Folgerungen. Zehn Sätze kommen neu dazu.
4. SZ-03, SZ-09, SZ-12 und `17-rauch` halten danach nicht mehr am Tracker. Was sie sonst noch aufhält, steht unter „Belege“.

## Worum es geht

**Umfang.** Eine Art aus der Liste der Geräte, die das Paket „Geräte und Ausgänge“ hierher geschoben hat: „Tracker, NDI und Spout, Timecode, HTTP, WebSocket, Webseite, Laser, Motoren | spätere Pakete. Sie bringen neue Arten nach denselben Sätzen, keine neue Form“, und „`bodies` bleibt für das Paket mit dem Tracker“ (`packages/geraete-und-ausgaenge.md`, Grenze und Z2).

**Grenze.**

| Was | Wohin |
| --- | --- |
| Mit welchem Sensor und welcher Bibliothek die Engine Leute verfolgt | eine eigene Entscheidung, wenn die Engine so weit ist (AGENTS.md Regel 27). Der PRD legt den Tracker weder in den ersten Bau noch in die erste Show |
| Laserscanner, Bodenmatten und Tracking-Rechner, die OSC schicken | geht schon: ein `OscIn` mit einem Record des Programms, wie `i06-boden` (W2) |
| Finger, Gesichter, Gesten, Schultern, Knie und Füße | kommt, wenn eine Show sie braucht; neue Felder an `Body` machen kein Programm ungültig, das nur liest |
| `spawn-count`, `draw-points`, `to-unit-cube` und die anderen Operatoren, an denen dieselben Programme noch halten | Bibliothek, eigene Pakete |

**Stand.** Das Modell hält an `(Tracker …)` im Kasten `library`. Vier Programme in `korpus/neu/` deklarieren einen: `17-rauch`, `SZ-03-partikel-modul`, `SZ-09-gpu-simulation` und `SZ-12-garten`; dazu `03-foyer` und `28-ledraum` im alten Korpus.

**Womit ich gerechnet habe.** Mit einem Probebau: Ich habe in einer Kopie des Modells die Art `Tracker`, den Record `Body` nach N2 und den Satz N10 eingetragen, zusammen drei Zeilen, und die Beispiele laufen lassen. Die Ergebnisse unter A sind also vom Modell gerechnet, die unter B und C von Hand. `main` rechnet mit 60 Hz. Im Drehbuch heißt `;; @ k`: nach k/120 Sekunden; was dort geschieht, sieht `main` im ersten Tick danach, bei k = 2 in Tick 2, bei k = 6 in Tick 4 ([[ISLAND-03]], [[SRC-06]]).

**So liest du es.** Eine Karte bekommt, was man beim Schreiben oder auf der Bühne spürt, an einem Programm eines Szenarios oder des Korpus (ADR-0079). Alles andere steht hier mit Empfehlung und Grund, und dein Merge entscheidet es.

**Zusagen.** Was ein Tracker liefert und ob er da ist, sind Eingänge des Ticks wie bei jedem Gerät ([[ISLAND-35]]) und stehen im Journal; ein Replay fragt keinen Sensor ([[ZS-10]]). Zugestellt wird wie bisher ([[ZS-19]], [[ZS-25]]), und beim Swap bleibt das Gerät offen ([[ZS-26]] bis [[ZS-29]]). Neu ist nur, was am Gerät geschieht, bevor es liefert; daran hängt keine Zusage.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Karte | Programm von der Bühne | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| F1 Was weiß ein Programm von jemandem vor der Kamera? | **K1** | `17-rauch`, `SZ-03`, `SZ-09` | A: `17-rauch` bleibt, `SZ-03` und `SZ-09` sagen, welche Hand und wo sie auf der Wand liegt. B: `SZ-03` und `SZ-09` bleiben, der Rauch im Raum geht nicht. C: alles geht, und der Sensor muss oben eingemessen werden | keiner |
| F2 Was wird aus den Leuten im Bild, wenn der Sensor ausfällt? | **K2** | `SZ-03`, `28-ledraum` | A: Die Funken hören auf. B: Sie sprühen weiter, wo zuletzt die Hand war, bis der Sensor wieder da ist | [[DEVICE-43]] nennt nur `held`, `level` und `audio`; A fügt `bodies` dazu |
| W1 bis W3 | keine | | was entschiedener Text beantwortet | jeweils genannt |
| P1 bis P6, Z1 bis Z5 | keine | | kleine Fragen und Folgerungen | |

## Fragen mit Karte

### F1 Was weiß ein Programm von jemandem vor der Kamera? (K1)

**Warum es offen ist.** Die Programme sind sich nicht einig. `17-rauch` liest `b.hand-right` und rechnet mit einem Punkt im Raum, `28-ledraum` liest `b.head` als Punkt im Raum, `SZ-03` liest `b.value.hand` und legt den Punkt geradewegs auf die Wand, `SZ-09` liest `b.hand` und rechnet ihn erst mit `wand-lage` um. Kein Text sagt, was gilt.

**Antworten.**

- **A (Empfehlung) Punkte im Raum, in Metern.** Von jedem Menschen die Mitte, den Kopf und beide Hände: `pos`, `head`, `hand-left`, `hand-right`. Wo ein Punkt auf der Wand liegt, sagt das Programm mit einer eigenen Funktion.
- **B Ein Punkt auf der Wand.** Von jedem Menschen `pos` und `hand`, in der Welt des Bilds wie bei einem Finger auf dem Tisch ([[DEVICE-33]]); `hand` ist die höhere der beiden Hände. Wie der Sensor zur Wand steht, misst man außerhalb des Programms ein.
- **C Beides.** Die Punkte aus A und dazu `wall-left` und `wall-right`. Dafür steht am Gerät, wie groß die Wand ist und wo der Sensor steht: `(Tracker koerper :api :azure-kinect :wall [4.0 2.25] :at [0.0 -0.25])`.

**An den Programmen.** Jemand steht zwei Meter vor dem Sensor und hebt die rechte Hand: einen halben Meter nach rechts, 75 cm über den Sensor. Die Wand ist 2,5 m hoch, ihre Mitte liegt 25 cm über dem Sensor.

```fuga
(Tracker koerper :api :azure-kinect)
(defop auf-der-wand [(h Vec3)] -> Vec2 :pure
  (vec2 (* 0.8 h.x) (* 0.8 (- h.y 0.25))))
(for-each [b (port koerper bodies)] (auf-der-wand b.hand-right))
;; @ 2 koerper bodies [(Body :id 1 :pos (vec3 0.0 0.0 2.0) :head (vec3 0.0 0.625 2.0) :hand-left (vec3 -0.25 0.0 2.0) :hand-right (vec3 0.5 0.75 1.5))]
```

Unter A: `[]`, `[]`, dann in jedem Tick `[(0.4 0.4)]`, als `Float` 0.4000000059604645. Der Punkt liegt rechts oben im Bild, dessen Höhe von −1 bis 1 geht ([[CAM-08]]).

| | A | B | C |
| --- | --- | --- | --- |
| `17-rauch`: Rauch an der rechten Hand, im Raum | bleibt, wie es ist | `E-TYP-11`, `Body` hat kein Feld `hand-right`; ein Bild in 3D geht mit Leuten nicht | bleibt |
| `28-ledraum`: Das Bild stimmt für den Kopf des Betrachters | bleibt | geht nicht | bleibt |
| `SZ-03`: Funken an der Hand | zwei Stellen ändern sich zu `(auf-der-wand b.value.hand-right)`, die Funktion oben kommt dazu | bleibt | zwei Stellen heißen `b.value.wall-right` |
| `SZ-09`: Das Muster wächst an der erhobenen Hand | `wand-lage` bekommt seinen Text, und eine zweite Funktion nimmt die höhere Hand | `wand-lage` fällt weg | die höhere Hand, `wand-lage` fällt weg |
| Einmessen in der Halle | zwei Zahlen im Programm, live zu ändern | ein Schritt in einem Werkzeug, das es noch nicht gibt | drei Zahlen am Gerät |

**Grund für A.** Ein Sensor misst Punkte im Raum; A gibt sie weiter und lässt dem Programm die Wahl. Es ist die einzige Antwort, die alle Programme trägt, ohne dass das Gerät etwas über die Wand wissen muss, und eine Projektion auf den Boden oder drei Wände brauchen ohnehin eigene Funktionen.

**Gegenposition.** Die meisten Installationen haben eine Wand und einen Sensor davor. Für sie ist B eine Zeile kürzer, und niemand muss an Meter denken. Unter A schreibt jedes solche Programm dieselbe kleine Funktion. Wenn sich das bei drei Shows wiederholt, gehört sie in die Bibliothek; A steht dem nicht im Weg.

**Sätze:** N2 bis N6. Unter B lautet N2 „… `Body` mit den Feldern `id Int`, `pos Vec2` und `hand Vec2`“, N3 „Die Lagen in einem `Body` stehen in der Welt, die die Kamera ohne Angabe zeigt“. Unter C kommt zu A ein Satz für `:wall` und `:at` dazu.

### F2 Was wird aus den Leuten im Bild, wenn der Sensor ausfällt? (K2)

**Warum es offen ist.** In `SZ-03` steht jemand vor der Wand, und in diesem Moment rutscht das USB-Kabel des Sensors heraus. Für Geräte gilt: „Ein Ausgang eines Geräts, der kein Event-Port ist, behält seinen letzten Wert, auch wenn das Gerät schweigt oder verschwindet“ ([[DEVICE-40]]). Für das, was gehalten wird, hast du anders entschieden (Karte 4 der Geräte, „Das Gerät lässt los“): „Verschwindet ein Gerät, liefert es als Letztes an `held`, `level` und `audio`, was vor der ersten Nachricht galt“ ([[DEVICE-43]]). Leute nennt der Satz nicht.

**Antworten.**

- **A (Empfehlung) Es ist niemand mehr da.** Verschwindet der Sensor, liefert er als Letztes die leere Liste.
- **B Alle bleiben stehen, wo sie zuletzt waren.** Wer das nicht will, schreibt `(if (ok? koerper) (port koerper bodies) (list Body))`.

**Am Programm der Bühne.** `SZ-03`, gekürzt; statt 0,5 s überbrückt es hier 0,05 s, also drei Ticks:

```fuga
(Tracker koerper :api :azure-kinect)
(let [leute (retain (port koerper bodies) :key (fn [b] b.id) :for 0.05)]
  (for-each [b leute :key b.value.id]
    (let [glut (min 1.0 (+ (prev glut 0.0) 0.25))] glut)))
;; @ 2 koerper bodies [(Body :id 1 :pos (vec3 0.0 0.0 2.0) :head (vec3 0.0 0.625 2.0) :hand-left (vec3 -0.25 0.0 2.0) :hand-right (vec3 0.5 0.75 1.5))]
;; @ 6 koerper :gone
```

| | die Glut in den Ticks 0 bis 8 | im Foyer |
| --- | --- | --- |
| A | `[]` `[]` `[0.25]` `[0.5]` `[0.75]` `[1.0]` `[1.0]` `[]` `[]` | Eine halbe Sekunde nach dem Ausfall hören die Funken auf, die letzten sinken noch |
| B | `[]` `[]` `[0.25]` `[0.5]` `[0.75]` `[1.0]` `[1.0]` `[1.0]` `[1.0]` | Aus der leeren Luft sprühen 300 Funken je Sekunde, bis jemand den Sensor wieder einsteckt, vielleicht die ganze Nacht |

In `28-ledraum` steht für den Fall, dass niemand erkannt wird, ein Ersatz: `(or-else (first …) (control blick))`. Unter A gilt er auch, wenn der Sensor ausfällt; unter B bleibt das Bild auf den letzten Kopf gerichtet.

**Grund für A.** Es ist deine Antwort für Finger und Tasten, und ein Programm muss dafür nichts über den Ausfall wissen. Wackelt das Kabel nur kurz, überbrückt es `retain`, so wie es eine verlorene Person überbrückt.

**Gegenposition.** Bei einem kurzen Aussetzer friert unter B das Bild einen Moment ein, statt dass alle verschwinden; ohne `retain` sieht das ruhiger aus. Nach dem Wiederkommen haben die Leute allerdings meist neue Nummern, und dann beginnt ihr Halo unter beiden Antworten von vorn.

**Sätze:** N10; unter B entfällt er, und es gilt [[DEVICE-40]].

## Wurzeln und Konflikte ohne Karte

**W1 `Tracker` ist eine Art von Gerät wie die anderen.** Der Korpus schreibt `(Tracker name :api …)` und liest `(port name bodies)`. Empfehlung: So bleibt es. `bodies` ist ein Wert, keine Events: Die Liste sagt, wer jetzt da ist, und bleibt zwischen zwei Messungen stehen ([[DEVICE-40]]). Ein Sensor misst etwa 30-mal je Sekunde; wer mit 60 Hz zeichnet, sieht jede Liste zweimal. Verworfen: Ausgänge `entered` und `left` mit Events, wie `pressed` und `released` am `Touch`. Kein Programm liest so etwas, und `(entered?)` in einem `for-each` mit `:key` sagt dasselbe. Satz N1.

**W2 Die Matte in `SZ-12` ist ein Sensor, kein Tracker.** `SZ-12` schreibt `(Tracker matte :api :floor)` und liest `(port matte tritte)` als Events mit einem Ort. Das wäre eine zweite Sorte Tracker mit einem anderen Ausgang. Der PRD hat es schon anders eingeordnet: „Die Matte in SZ-12 zählt als Sensor, den §14 in Phase 1 legt (`serialport`).“ Empfehlung: Die Matte schreibt man als `OscIn`, mit dem, was es seit [[ADR-0124]] gibt; nur diese eine Zeile ändert sich:

```fuga
(OscIn matte :port 9000 :out [(tritte (Events Vec2) :at "/tritt")])
```

`Serial` ginge auch, liefert aber je Eintrag eine Zahl und keinen Ort ([[DEVICE-09]]); das Programm müsste x und y selbst zusammensetzen. `(port matte tritte)` an einem `Tracker` ist dann `E-PORT-03`, weil die Art keinen solchen Ausgang hat ([[SRC-01]]). Eine Karte bekommt der Punkt nicht, weil entschiedener Text ihn beantwortet.

**W3 A auf K2 geht an [[DEVICE-43]] vorbei, ohne ihn zu ändern.** Der Satz zählt drei Ausgänge auf und bleibt, wie er ist; N10 sagt dasselbe für `bodies`. [[DEVICE-40]] widerspricht nicht: Der letzte Wert ist dann die leere Liste, und der bleibt.

## Kleine Fragen

**P1 Wo null ist, und wo rechts.** Empfehlung: Null ist der Sensor. x geht nach rechts und y nach oben, so wie es jemand sieht, der zum Sensor schaut, und z geht vom Sensor weg in den Raum. Steht der Sensor an der Wand, ist damit die rechte Hand auch im Bild rechts, wie im Spiegel, und niemand muss ein Vorzeichen umdrehen. Es sind dieselben Richtungen wie in der Welt, die die Kamera zeigt ([[CAM-08]]): Dort steht die Kamera bei z = 8 und schaut zur Wand. Die Bibliothek der Azure Kinect zählt anders (x aus der Sicht des Sensors, y nach unten, Millimeter); das rechnet der Host um. Satz N3.

**P2 Welcher Punkt die Mitte, der Kopf, die Hand ist.** Empfehlung: `pos` ist die Mitte des Beckens, denn die sieht ein Sensor am sichersten, `head` die Mitte des Kopfs, `hand-left` und `hand-right` sind die Handflächen der linken und der rechten Hand der Person. Satz N4.

**P3 Eine Hand hinter dem Rücken.** Empfehlung: Dann steht dort, wo der Sensor sie vermutet, sonst, wo sie zuletzt war, und wenn er sie noch nie sah, die Mitte. Verworfen: `Option` an jedem Feld. Dann stünde in jedem Programm an jeder Hand ein `match` für einen Fall, den man im Bild nicht sieht. Wer keine Mitte hat, ist nicht da. Sätze N5 und N6.

**P4 Die Nummer und die Reihenfolge.** Empfehlung: Solange jemand in der Liste steht, bleibt seine `id`. Wer dazukommt, bekommt eine, die seit dem Start des Programms noch niemand hatte, damit nie ein Fremder den Halo eines anderen erbt. Kommen zwei zugleich, entscheidet der Host, wer die kleinere bekommt. Nur wen der Sensor wiedererkennt, der bekommt seine alte zurück; ob er das kann, ist Sache des Sensors, und `SZ-03` baut darauf (bei 5 s verliert er A für 0,2 s, und man sieht nichts). Die Liste ist nach `id` geordnet, damit „der erste“ in `28-ledraum` nicht von Bild zu Bild ein anderer ist. Sätze N7 und N8.

**P5 Angaben am Gerät.** Empfehlung: `:api`, `:device`, `:filter` und `:timeout`; eine andere ist `E-GERAET-01` ([[DEVICE-57]]). `:api` nennt die Art des Sensors, ohne Angabe nimmt der Host den ersten, den er findet. `:filter (OneEuro :cutoff 2.0)` glättet jeden Punkt, bevor das Gerät liefert, wie am Stift ([[SRC-03]]); das Modell liest seinen Wert nicht. Zwei Deklarationen mit derselben `:api` und demselben `:device` sind dasselbe Gerät, `E-GERAET-04` ([[DEVICE-59]]). Das ist eine Zeile in der Tabelle der Arten in [[86-devices]], kein eigener Satz.

**P6 Vor dem ersten Bild.** Empfehlung: Die Liste ist leer, wie bei `held` ([[DEVICE-37]]); kein `:init` nötig. Satz N9.

## Folgerungen zum Bestätigen

- **Z1** `(port g bodies)` und `(leute (List Body) :from g)` lesen wie bei jedem Gerät ([[SRC-02]]), auch aus einer anderen Island. Status, `:timeout` und `ready?` gelten unverändert ([[DEVICE-44]] bis [[DEVICE-49]]); ein `:timeout` allein leert die Liste nicht, er sagt nur, dass der Sensor schweigt.
- **Z2** `b.id` ist ein `Int` und darf hinter `:key` stehen (Z3 in `packages/sammlungen.md`).
- **Z3** Ein Programm, das selbst einen Record `Body` schreibt, wie `22-pga` und die Marionette, behält ihn; der eigene verdeckt den der Bibliothek, wie bei `TouchPoint` ([[DEVICE-39]]).
- **Z4** Einen Hinweis `W-HINWEIS-20` (Zustand aus Nachrichten von außen im Bildtakt) gibt es am Tracker nicht, denn `bodies` sind keine Events. `SZ-12` bekommt ihn in Zeile 67 an der Matte, wie [[ADR-0106]] es angekündigt hat; er ist ein Hinweis, kein Fehler.
- **Z5** Auf die GPU kommen die Leute wie jede Liste der CPU, mit `(bounded leute 8)` ([[GPU-42]]); `Body` hat eine feste Größe.

## Neuer Wortlaut

Der Bau legt die Sätze als Regeln `TRACK-01` bis `TRACK-10` in [[86-devices]] ab, einen Satz je Regel. Was der Host tut, bevor er liefert (N3 bis N8), zeigt eine Funktion des Modells in einer Sitzung, wie bei den anderen Geräten.

- **N1 (W1)** „Ein Gerät der Art `Tracker` hat einen Ausgang `bodies` vom Typ `(List Body)` mit einem Eintrag für jeden Menschen, den der Sensor jetzt sieht.“
- **N2 (F1)** „Das Modul `input` der Bibliothek hat den Record `Body` mit den Feldern `id Int`, `pos Vec3`, `head Vec3`, `hand-left Vec3` und `hand-right Vec3`.“
- **N3 (F1, P1)** „Die Lagen in einem `Body` zählen in Metern vom Sensor aus: x nach rechts und y nach oben, wie es jemand sieht, der zum Sensor schaut, und z vom Sensor weg.“
- **N4 (P2)** „`pos` ist die Mitte des Beckens, `head` die Mitte des Kopfs, und `hand-left` und `hand-right` sind die Handflächen der linken und der rechten Hand der Person.“
- **N5 (P3)** „Sieht der Sensor den Kopf oder eine Hand nicht, steht dort die Lage, die er vermutet, sonst die letzte, die er gesehen hat, und sonst `pos`.“
- **N6 (P3)** „Wessen `pos` der Sensor nicht kennt, steht nicht in `bodies`.“
- **N7 (P4)** „Solange ein Mensch in `bodies` steht, bleibt seine `id`; wer dazukommt und wen der Sensor nicht wiedererkennt, bekommt eine, die seit dem Start des Programms niemand hatte.“
- **N8 (P4)** „`bodies` ist nach `id` geordnet, die kleinste zuerst.“
- **N9 (P6)** „Vor der ersten Nachricht ist `bodies` leer.“
- **N10 (F2)** „Verschwindet ein Tracker, liefert er als Letztes an `bodies` die leere Liste.“

**Beispiele.** Zu N1, N9 und N10, der Sensor sieht ab k = 2 eine Person und fällt bei k = 6 aus; daneben `ok?`, das bei k = 10 wieder wahr wird:

```fuga
(Tracker koerper :api :azure-kinect)
[(if (ok? koerper) 1 0) (count (port koerper bodies))]
;; @ 2 koerper bodies [(Body :id 1 :pos (vec3 0.0 0.0 2.0) :head (vec3 0.0 0.625 2.0) :hand-left (vec3 -0.25 0.0 2.0) :hand-right (vec3 0.5 0.75 1.5))]
;; @ 6 koerper :gone
;; @ 10 koerper :back
```

`[1|0]` `[1|0]` `[1|1]` `[1|1]` `[0|0]` `[0|0]` `[1|0]`

Zu N2: `(for-each [b (port koerper bodies)] b.hand)` ist `E-TYP-11`: `Body` hat kein Feld `hand`. Zu N10, `28-ledraum`: Mit dem Ersatz `(vec3 0.0 1.6 1.0)` und einem Kopf bei `(vec3 0.5 0.625 2.0)` ab k = 2 bis zum Ausfall bei k = 6 ist der Blickpunkt in den Ticks 0 bis 6 Ersatz, Ersatz, Kopf, Kopf, Ersatz, Ersatz, Ersatz.

Zu N3, eine Hand, die die Azure Kinect bei (−500, −750, 1500) Millimetern meldet, links von ihr aus gesehen und über ihr: `hand-right` ist (0.5, 0.75, 1.5).

Zu N5, die rechte Hand einer Person, deren Mitte bei (0, 0, 2) steht, in vier Messungen: nicht gesehen und nicht vermutet, gesehen bei (0.5, 0.75, 1.5), nicht gesehen und nicht vermutet, vermutet bei (0.25, 0, 2). `hand-right` ist (0, 0, 2), (0.5, 0.75, 1.5), (0.5, 0.75, 1.5), (0.25, 0, 2).

Zu N6 bis N8, der Sensor meldet in fünf Messungen unter seinen eigenen Nummern: 7; dann 7 und 3; dann nur 3; dann 3 und eine neue Person, die er wieder 7 nennt, ohne die alte erkannt zu haben; dann dazu noch eine, von der er nur eine Hand sieht. `bodies` hat die Nummern `1`, `1 2`, `2`, `2 3`, `2 3`: Die neue Person ist die 3 und erbt nichts von der 1, und wer keine Mitte hat, kommt nicht vor.

## Was der Bau an entschiedenen Regeln ändert

- [[MOD-15]], [[SRC-01]] und [[PORT-44]] zeigen an `(Tracker kinect)`, dass das Modell an einer Art hält, die es nicht kennt. Der Bau nimmt dort eine andere Art, die noch fehlt (`Ndi`), und nennt jedes Beispiel unter „For Johannes“; ihre Sätze ändern sich nicht. [[ISLAND-37]] nennt in seinem Text die Matte aus `SZ-12` als `Tracker`; dort steht dann `OscIn`.
- [[86-devices]] bekommt eine Zeile in der Tabelle der Arten und die Regeln `TRACK-n`; der Vorsatz DEVICE ist voll.
- Im Korpus: `SZ-03-partikel-modul` (Zeilen 9, 30 und 36 und eine Funktion), `SZ-09-gpu-simulation` (Zeile 44, dazu `wand-lage` und die höhere Hand), `SZ-12-garten` (Zeile 5) und die Seiten der drei Szenarien. `17-rauch` bleibt.

## Belege

Gerechnet am 24.12.2026 mit dem Probebau auf 2cdd25e1. Die Programme des Korpus nach dem Probebau:

| Programm | hält noch an |
| --- | --- |
| `17-rauch` | `divergence`, `gradient`, `to-unit-cube`, `orbit-camera`, `camera-ray`, `ray-box`, `sky` |
| `SZ-03-partikel-modul`, mit der Änderung aus F1 | `spawn-count`, `hud` (gebaut in Pull Request 661) |
| `SZ-09-gpu-simulation`, mit `wand-lage` | `output-size`: wie groß `(rel 0.5)` ist, bevor eine Wand da ist |
| `SZ-12-garten`, mit der Matte als `OscIn` | `draw-points`, und `signatures`: ob das `fold` im Garten Events von außen liest |
| `03-foyer` | `Presets`, `Schedule`, `StateMachine`, `run`, `approach`, `Blob`, `add` |
| `28-ledraum` | `Venue` mit `LedWall`, `walls`, `off-axis-camera` und andere |

In `SZ-09` liegt mit `(vec2 (+ 0.5 (* 0.25 h.x)) (- 0.5 (* 0.25 (- h.y 0.5))))` als `wand-lage` für eine Wand von vier Metern die erhobene Hand aus F1 bei (0.625, 0.4375).
