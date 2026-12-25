# Tracking: Fragen zum Entscheiden

Paket Tracking, [Issue #737](https://github.com/fugator/fugator/issues/737). Stand vor der ersten Karte: 24.12.2026, geprüft am gemeinsamen Zweig von Pull Request 728 (2cdd25e1), der vor dem Bau auf `main` kommt. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Das Paket sagt, wie die Leute vor einer Kamera in ein Programm kommen: mit einer weiteren Art von Gerät, `Tracker`, nach denselben Sätzen wie Mikrofon, Keyboard und Touch. Eine neue Form gibt es nicht.

   ```fuga
   (Tracker koerper :api :azure-kinect)
   (count (port koerper bodies))
   ```

   Das ist die Zahl der Leute, die der Sensor gerade sieht.
2. Drei Punkte bekommen eine Karte: was ein Programm von jemandem weiß (K1), was aus den Leuten im Bild wird, wenn der Sensor ausfällt (K2), und was mit einer Hand ist, die er gerade nicht sieht (K3). Überall empfehle ich A.
3. Ohne Karte entscheidet dein Merge drei Wurzeln und Konflikte, fünf kleine Fragen und fünf Folgerungen. Elf Sätze kommen neu dazu.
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

**Womit ich gerechnet habe.** Mit einem Probebau: Ich habe in einer Kopie des Modells die Art `Tracker`, den Record `Body` nach N2 und den Satz N11 eingetragen, zusammen drei Zeilen, und die Beispiele laufen lassen. Die Ergebnisse unter A sind also vom Modell gerechnet, die unter B und C von Hand. `main` rechnet mit 60 Hz. Im Drehbuch heißt `;; @ k`: nach k/120 Sekunden; was dort geschieht, sieht `main` im ersten Tick danach, bei k = 2 in Tick 2, bei k = 6 in Tick 4 ([[ISLAND-03]], [[SRC-06]]).

**So liest du es.** Eine Karte bekommt, was man beim Schreiben oder auf der Bühne spürt, an einem Programm eines Szenarios oder des Korpus (ADR-0079). Alles andere steht hier mit Empfehlung und Grund, und dein Merge entscheidet es.

**Zusagen.** Was ein Tracker liefert und ob er da ist, sind Eingänge des Ticks wie bei jedem Gerät ([[ISLAND-35]]) und stehen im Journal; ein Replay fragt keinen Sensor ([[ZS-10]]). Zugestellt wird wie bisher ([[ZS-19]], [[ZS-25]]), und nach einem Swap, der am Gerät nichts ändert, bleibt die Liste ([[DEVICE-53]]). Neu ist nur, was am Gerät geschieht, bevor es liefert; daran hängt keine Zusage.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Karte | Programm von der Bühne | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| F1 Was weiß ein Programm von jemandem vor der Kamera? | **K1** | `17-rauch`, `SZ-03`, `SZ-09` | A: `17-rauch` bleibt, `SZ-03` und `SZ-09` sagen, welche Hand und wo sie auf der Wand liegt. B: `SZ-03` bleibt, der Rauch im Raum geht nicht. C: alles geht, und die Wand muss am Gerät eingemessen werden | keiner |
| F2 Was wird aus den Leuten im Bild, wenn der Sensor ausfällt? | **K2** | `SZ-03`, `28-ledraum` | A: Die Funken hören auf. B: Sie sprühen weiter, wo zuletzt die Hand war, bis der Sensor wieder da ist | [[DEVICE-43]] nennt nur `held`, `level` und `audio`; A fügt `bodies` dazu |
| F3 Die Hand ist hinter dem Rücken | **K3** | `SZ-03`, `17-rauch` | A: Die Funken sprühen weiter, wo der Sensor die Hand vermutet oder zuletzt sah. B: Das Programm sagt es selbst, und bis dahin ist jede Hand ein Fehler | keiner |
| W1 bis W3 | keine | | Wurzeln und Konflikte, die auf der Bühne niemand merkt | jeweils genannt |
| P1 bis P5, Z1 bis Z5 | keine | | kleine Fragen und Folgerungen | |

## Fragen mit Karte

### F1 Was weiß ein Programm von jemandem vor der Kamera? (K1)

**Warum es offen ist.** Die Programme sind sich nicht einig. `17-rauch` liest `b.hand-right` und rechnet mit einem Punkt im Raum, `28-ledraum` liest `b.head` als Punkt im Raum, `SZ-03` liest `b.value.hand` und legt den Punkt geradewegs auf die Wand, `SZ-09` liest `b.hand` und rechnet ihn erst mit `wand-lage` um. Kein Text sagt, was gilt.

**Antworten.**

- **A (Empfehlung) Punkte im Raum, in Metern.** Von jedem Menschen die Mitte, den Kopf und beide Hände: `pos`, `head`, `hand-left`, `hand-right`. Gezählt wird vom Sensor aus, x nach rechts, wie du es siehst, wenn du zu ihm schaust, y senkrecht nach oben, z waagrecht von ihm weg (P1). Wo ein Punkt auf der Wand liegt, sagt das Programm mit einer eigenen Funktion.
- **B Ein Punkt auf der Wand.** Von jedem Menschen `pos` und `hand`, in der Welt des Bilds wie bei einem Finger auf dem Tisch ([[DEVICE-33]]); `hand` ist die höhere der beiden Hände. Wie der Sensor zur Wand steht, misst man außerhalb des Programms ein.
- **C Beides.** Die Punkte aus A und dazu `wall-left` und `wall-right`. Dafür steht am Gerät, wie groß die Wand ist und wo ihre Mitte vom Sensor aus liegt: `(Tracker koerper :api :azure-kinect :wall [4.0 2.5] :at [0.0 0.25])`.

**An den Programmen.** Jemand steht zwei Meter vor dem Sensor und hebt die rechte Hand: einen halben Meter nach rechts, 75 cm über den Sensor. Die Wand ist 2,5 m hoch, ihre Mitte liegt 25 cm über dem Sensor.

```fuga
(Tracker koerper :api :azure-kinect)
(defop auf-der-wand [(h Vec3)] -> Vec2 :pure
  (vec2 (* 0.8 h.x) (* 0.8 (- h.y 0.25))))
(for-each [b (port koerper bodies)] (auf-der-wand b.hand-right))
;; @ 2 koerper bodies [(Body :id 1 :pos (vec3 0.0 0.0 2.0) :head (vec3 0.0 0.625 2.0) :hand-left (vec3 -0.25 0.0 2.0) :hand-right (vec3 0.5 0.75 1.5))]
```

Unter A: `[]`, `[]`, dann in jedem Tick `[(0.4 0.4)]`, als `Float` 0.4000000059604645. Der Punkt liegt rechts oben im Bild, dessen Höhe von −1 bis 1 geht ([[CAM-08]]). Unter B liest dasselbe Programm `b.hand` statt `(auf-der-wand b.hand-right)` und unter C `b.wall-right`; beide geben `[]`, `[]`, dann `[(0.4 0.4)]`, wenn die Wand richtig eingemessen ist. Bei jemandem, der die linke Hand höher hebt, gibt B die linke, A und C die rechte.

| | A | B | C |
| --- | --- | --- | --- |
| `17-rauch`: Rauch an der rechten Hand, im Raum | bleibt, wie es ist | `E-TYP-11`, `Body` hat kein Feld `hand-right`; ein Bild in 3D geht mit Leuten nicht | bleibt |
| `28-ledraum`: Das Bild stimmt für den Kopf des Betrachters | der Ort des Sensors kommt dazu, `(+ b.head (vec3 0.0 2.0 -1.5))`, denn der Raum zählt vom Boden in seiner Mitte | geht nicht | wie A |
| `SZ-03`: Funken an der Hand | zwei Stellen ändern sich zu `(auf-der-wand b.value.hand-right)`, die Funktion oben kommt dazu | bleibt | zwei Stellen heißen `b.value.wall-right` |
| `SZ-09`: Das Muster wächst an der erhobenen Hand; es zählt von 0 bis 1 und von oben | `wand-lage` bekommt seinen Text und rechnet aus dem Raum, eine zweite Funktion nimmt die höhere Hand | `wand-lage` rechnet nur das Bild um | die höhere Hand, und `wand-lage` rechnet das Bild um |
| Einmessen in der Halle | wie hoch die Wand ist und wo ihre Mitte liegt: ein, zwei Zahlen im Programm, live zu ändern | ein Schritt in einem Werkzeug, das es noch nicht gibt | vier Zahlen am Gerät |

`SZ-03` nimmt wie heute eine Hand je Person; seine Seite sagt „An jeder Hand“, rechnet aber mit 300 Teilchen je Person. Unter A und C geht auch beides.

**Grund für A.** Ein Sensor misst Punkte im Raum; A gibt sie weiter und lässt dem Programm die Wahl. Es ist die einzige Antwort, die alle Programme trägt, ohne dass das Gerät etwas über die Wand wissen muss, und eine Projektion auf den Boden oder drei Wände brauchen ohnehin eigene Funktionen.

**Gegenposition.** Die meisten Installationen haben eine Wand und einen Sensor davor. Für sie ist B eine Zeile kürzer, und niemand muss an Meter denken. Unter A schreibt jedes solche Programm dieselbe kleine Funktion. Wenn sich das bei drei Shows wiederholt, gehört sie in die Bibliothek; A steht dem nicht im Weg.

**Sätze:** N2 bis N4. Unter B lautet N2 „… `Body` mit den Feldern `id Int`, `pos Vec2` und `hand Vec2`“, N3 „Die Lagen in einem `Body` stehen in der Welt, die die Kamera ohne Angabe zeigt“, N4 „`hand` ist die höhere der beiden Handflächen“. Unter C bekommt `Body` auch `wall-left Vec2` und `wall-right Vec2`, und ein Satz sagt, wie sie aus `:wall` und `:at` kommen: der Punkt der Wand gerade vor der Hand, in der Welt des Bilds.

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

**Gegenposition.** Bei einem kurzen Aussetzer friert unter B das Bild einen Moment ein, statt dass alle verschwinden; ohne `retain` sieht das ruhiger aus. Nach dem Wiederkommen haben die Leute allerdings meist neue Nummern, und dann beginnt ihr Halo unter beiden Antworten von vorn. Dasselbe geschieht, wenn du live etwas am Tracker änderst, etwa `:filter`: Der Host öffnet ihn neu, und das Gerät verschwindet für einen Moment ([[DEVICE-54]]). Unter A sieht man das ohne `retain`.

**Sätze:** N11; unter B entfällt er, und es gilt [[DEVICE-40]].

### F3 Die Hand ist hinter dem Rücken (K3)

**Warum es offen ist.** Jemand steht vor der Wand und nimmt die rechte Hand hinter den Rücken. Der Sensor sieht sie nicht mehr. Was steht dann in `hand-right`? Kein Text sagt es.

**Antworten.**

- **A (Empfehlung) Es steht immer etwas da.** Wo der Sensor die Hand vermutet, sonst, wo sie zuletzt war, und wenn er sie noch nie sah, die Mitte des Körpers.
- **B Vielleicht nichts.** `hand-right` ist eine `(Option Vec3)`, und das Programm sagt mit `match`, was ohne Hand geschieht.

**An den Programmen.** Die Hand ist bei (0.5, 0.75, 1.5) zu sehen, dann nicht mehr:

| | A | B |
| --- | --- | --- |
| `SZ-03`: Funken an der Hand | sprühen weiter, dort, wo die Hand verschwand oder vermutet wird | hören auf, wenn das Programm es so schreibt |
| `(auf-der-wand b.hand-right)` | weiter (0.4 0.4), solange der Sensor nichts anderes vermutet | `E-TYP-09`: `Option` statt `Vec3`. Jede Stelle, die eine Hand liest, braucht ein `match` |
| `17-rauch` | Der Rauch steigt weiter auf | dasselbe `match` |

**Grund für A.** Sensoren wie die Azure Kinect vermuten verdeckte Gelenke selbst, meist gut genug, dass man es nicht sieht. Die Programme bleiben kurz.

**Gegenposition.** Geht die Vermutung daneben oder bleibt sie aus, sprühen unter A Funken, wo keine Hand ist, so wie unter B auf K2. Es dauert hier aber nur, bis die Hand wieder vorn ist oder die Person geht.

**Sätze:** N5; unter B entfällt er, und N2 nennt `(Option Vec3)` für `head` und die Hände.

## Wurzeln und Konflikte ohne Karte

**W1 `Tracker` ist eine Art von Gerät wie die anderen.** Der Korpus schreibt `(Tracker name :api …)` und liest `(port name bodies)`. Empfehlung: So bleibt es. `bodies` ist ein Wert, keine Events: Die Liste sagt, wer jetzt da ist, und bleibt zwischen zwei Messungen stehen ([[DEVICE-40]]). Ein Sensor misst etwa 30-mal je Sekunde; wer mit 60 Hz zeichnet, sieht jede Liste zweimal. Verworfen: Ausgänge `entered` und `left` mit Events, wie `pressed` und `released` am `Touch`. Kein Programm liest so etwas; wer kommt, merkt man an `(entered?)` in einem `for-each` mit `:key`, wer geht, an `alive` von `retain` ([[FADE-42]]). Satz N1.

**W2 Die Matte in `SZ-12` ist ein Sensor, kein Tracker.** `SZ-12` schreibt `(Tracker matte :api :floor)` und liest `(port matte tritte)` als Events mit einem Ort. Das wäre eine zweite Sorte Tracker mit einem anderen Ausgang. Der PRD ordnet sie anders ein: „Die Matte in SZ-12 zählt als Sensor, den §14 in Phase 1 legt (`serialport`).“ Empfehlung: Die Matte schreibt man als `OscIn`, mit dem, was es seit [[ADR-0124]] gibt; nur diese eine Zeile ändert sich:

```fuga
(OscIn matte :port 9000 :out [(tritte (Events Vec2) :at "/tritt")])
```

`Serial` ginge auch, liefert aber je Eintrag eine Zahl und keinen Ort ([[DEVICE-09]]); das Programm müsste x und y selbst zusammensetzen. `(port matte tritte)` an einem `Tracker` ist dann `E-PORT-03`, weil die Art keinen solchen Ausgang hat ([[SRC-01]]). Eine Karte bekommt der Punkt nicht: Im Garten sieht man keinen Unterschied, und eine Zeile für die Matte schreibt man so oder so.

**W3 A auf K2 geht an [[DEVICE-43]] vorbei, ohne ihn zu ändern.** Der Satz zählt drei Ausgänge auf und bleibt, wie er ist; N11 sagt dasselbe für `bodies`. [[DEVICE-40]] widerspricht nicht: Der letzte Wert ist dann die leere Liste, und der bleibt.

## Kleine Fragen

**P1 Wo null ist, und wo rechts.** Empfehlung: Null ist der Sensor. x geht nach rechts, so wie es jemand sieht, der zum Sensor schaut, y senkrecht nach oben, und z waagrecht vom Sensor weg in den Raum. Hängt der Sensor schräg, rechnet der Host die Neigung heraus; die Azure Kinect misst sie selbst, bei einem Sensor, der das nicht kann, nimmt der Host an, dass er gerade steht. Verworfen: die Achsen des Sensors. Dann läge jede Hand auf der Wand falsch, sobald jemand ihn kippt. Steht der Sensor an der Wand, ist damit die rechte Hand auch im Bild rechts, wie im Spiegel, und niemand muss ein Vorzeichen umdrehen. Es sind dieselben Richtungen wie in der Welt, die die Kamera zeigt ([[CAM-08]]): Dort steht die Kamera bei z = 8 und schaut zur Wand. Die Bibliothek der Azure Kinect zählt anders (x aus der Sicht des Sensors, y nach unten, Millimeter); das rechnet der Host um. Satz N3.

**P2 Welcher Punkt die Mitte, der Kopf, die Hand ist.** Empfehlung: `pos` ist die Mitte des Beckens, denn die sieht ein Sensor am sichersten, `head` die Mitte des Kopfs, `hand-left` und `hand-right` sind die Handflächen der linken und der rechten Hand der Person. Satz N4.

**P3 Die Nummer und die Reihenfolge.** Empfehlung: Solange jemand in der Liste steht, bleibt seine `id`. Wer dazukommt, bekommt eine, die noch niemand hatte, damit nie ein Fremder den Halo eines anderen erbt; das gilt auch nach einem Neustart, denn eine Island mit `:resume true` hat ihre Halos dann noch ([[STORE-23]]). Nur wen der Sensor wiedererkennt, der bekommt seine alte zurück; ob er das kann, ist Sache des Sensors, und `SZ-03` baut darauf (bei 5 s verliert er A für 0,2 s, und man sieht nichts). Die Liste ist nach `id` geordnet, wer am längsten da ist, steht also vorn und bleibt es. Verworfen: der Nächste zuerst. Dann spränge in `28-ledraum`, das `first` nimmt, das Bild von einem zum anderen, sobald sich zwei Leute aneinander vorbeibewegen. Eine Karte bekommt das nicht, denn wem das Bild folgt, ist Sache des Programms: „Bei mehreren Besuchern braucht es eine Regel, wem das Bild folgt. Das ist ein Zustandsautomat“ (N28.7 im Korpus). Sätze N7 bis N9.

**P4 Angaben am Gerät.** Empfehlung: `:api`, `:device`, `:filter` und `:timeout`; eine andere ist `E-GERAET-01` ([[DEVICE-57]]). `:api` nennt die Art des Sensors, ohne Angabe nimmt der Host den ersten, den er findet. `:filter (OneEuro :cutoff 2.0)` glättet jeden Punkt, bevor das Gerät liefert, wie am Stift ([[SRC-03]]); das Modell liest seinen Wert nicht. Zwei Deklarationen mit derselben `:api` und demselben `:device` sind dasselbe Gerät, `E-GERAET-04` ([[DEVICE-59]]). Nennt nur eine von beiden den Sensor, merkt es erst der Host. Das ist eine Zeile in der Tabelle der Arten in [[86-devices]], kein eigener Satz.

**P5 Vor dem ersten Bild.** Empfehlung: Die Liste ist leer, wie bei `held` ([[DEVICE-37]]); kein `:init` nötig. Satz N10.

## Folgerungen zum Bestätigen

- **Z1** `(port g bodies)` und `(leute (List Body) :from g)` lesen wie bei jedem Gerät ([[SRC-02]]), auch aus einer anderen Island. Status, `:timeout` und `ready?` gelten unverändert ([[DEVICE-44]] bis [[DEVICE-49]]); ein `:timeout` allein leert die Liste nicht, er sagt nur, dass der Sensor schweigt.
- **Z2** `b.id` ist ein `Int` und darf hinter `:key` stehen (Z3 in `packages/sammlungen.md`).
- **Z3** Ein Programm, das selbst einen Record `Body` schreibt, wie `22-pga` und die Marionette, behält ihn; der eigene verdeckt den der Bibliothek, wie bei `TouchPoint` ([[DEVICE-39]]).
- **Z4** Einen Hinweis `W-HINWEIS-20` (Zustand aus Nachrichten von außen im Bildtakt) gibt es am Tracker nicht, denn `bodies` sind keine Events. `SZ-12` bekommt ihn in Zeile 67 an der Matte, wie [[ADR-0106]] es angekündigt hat; er ist ein Hinweis, kein Fehler.
- **Z5** Auf die GPU kommen die Leute wie jede Liste der CPU, mit `(bounded leute 8)` ([[GPU-42]]); `Body` hat eine feste Größe.

## Neuer Wortlaut

Der Bau legt die Sätze als Regeln `TRACK-01` bis `TRACK-11` in [[86-devices]] ab, einen Satz je Regel. Was der Host tut, bevor er liefert (N3 bis N9), zeigt eine Funktion des Modells in einer Sitzung, wie bei den anderen Geräten.

- **N1 (W1)** „Ein Gerät der Art `Tracker` hat einen Ausgang `bodies` vom Typ `(List Body)`.“
- **N2 (F1)** „Das Modul `input` der Bibliothek hat den Record `Body` mit den Feldern `id Int`, `pos Vec3`, `head Vec3`, `hand-left Vec3` und `hand-right Vec3`.“
- **N3 (F1, P1)** „Die Lagen in einem `Body` zählen in Metern vom Sensor aus: x nach rechts, wie es jemand sieht, der zum Sensor schaut, y senkrecht nach oben und z waagrecht vom Sensor weg.“
- **N4 (F1, P2)** „`pos` ist die Mitte des Beckens, `head` die Mitte des Kopfs, und `hand-left` und `hand-right` sind die Handflächen der linken und der rechten Hand der Person.“
- **N5 (F3)** „Sieht der Sensor den Kopf oder eine Hand nicht, steht dort die Lage, die er vermutet, sonst die letzte, die dort stand, und beim ersten Mal `pos`.“
- **N6 (W1)** „In `bodies` steht jeder Mensch, dessen `pos` der Sensor in seiner letzten Messung gesehen oder vermutet hat.“
- **N7 (P3)** „Solange ein Mensch in `bodies` steht, bleibt seine `id`.“
- **N8 (P3)** „Wer dazukommt, bekommt die `id`, die er schon hatte, wenn der Sensor ihn wiedererkennt, und sonst eine, die noch niemand hatte, auch nicht vor einem Neustart.“
- **N9 (P3)** „`bodies` ist nach `id` geordnet, die kleinste zuerst.“
- **N10 (P5)** „Vor der ersten Nachricht ist `bodies` leer.“
- **N11 (F2)** „Verschwindet ein Tracker, liefert er als Letztes an `bodies` die leere Liste.“

**Beispiele.** Zu N1, N10 und N11, der Sensor sieht ab k = 2 eine Person und fällt bei k = 6 aus; daneben `ok?`, das bei k = 10 wieder wahr wird:

```fuga
(Tracker koerper :api :azure-kinect)
[(if (ok? koerper) 1 0) (count (port koerper bodies))]
;; @ 2 koerper bodies [(Body :id 1 :pos (vec3 0.0 0.0 2.0) :head (vec3 0.0 0.625 2.0) :hand-left (vec3 -0.25 0.0 2.0) :hand-right (vec3 0.5 0.75 1.5))]
;; @ 6 koerper :gone
;; @ 10 koerper :back
```

`[1|0]` `[1|0]` `[1|1]` `[1|1]` `[0|0]` `[0|0]` `[1|0]`

Zu N2: `(for-each [b (port koerper bodies)] b.hand)` ist `E-TYP-11`: `Body` hat kein Feld `hand`. Zu N11, `28-ledraum`: Der Sensor hängt bei (0, 2, −1.5) im Raum, der Ersatz ist `(vec3 0.0 1.6 1.0)`. Mit einem Kopf bei `(vec3 0.5 -0.375 2.0)` vom Sensor aus, ab k = 2 bis zum Ausfall bei k = 6, ist der Blickpunkt in den Ticks 0 bis 6 Ersatz, Ersatz, (0.5 1.625 0.5), (0.5 1.625 0.5), Ersatz, Ersatz, Ersatz.

Zu N3, eine Hand, die die Azure Kinect bei (−500, −750, 1500) Millimetern meldet, links von ihr aus gesehen und über ihr: `hand-right` ist (0.5, 0.75, 1.5). Hängt sie so nach unten gekippt, dass ihr Blick auf 2 m Weite um 1,5 m fällt, und meldet einen Kopf bei (0, 0, 2500), genau in der Mitte ihres Bilds, so ist `head` (0, −1.5, 2).

Zu N4: Meldet der Sensor für eine Person Becken, Brust, Kopf und beide Handflächen, ist `pos` das Becken, nicht die Brust, und `hand-left` die Hand, die die Person ihre linke nennt, auch wenn sie dem Sensor den Rücken zudreht.

Zu N5, die rechte Hand einer Person, deren Mitte bei (0, 0, 2) steht, in fünf Messungen: nichts, gesehen bei (0.5, 0.75, 1.5), nichts, vermutet bei (0.25, 0, 2), nichts. `hand-right` ist (0, 0, 2), (0.5, 0.75, 1.5), (0.5, 0.75, 1.5), (0.25, 0, 2), (0.25, 0, 2). Der Kopf ebenso.

Zu N6 bis N9, der Sensor meldet in sechs Messungen unter seinen eigenen Nummern: 7; dann 3 und 7; dann nur 3; dann wieder 7 und 3, und er sagt, dass die 7 dieselbe Person ist wie vorhin; dann 3 und eine neue 7, die er nicht kennt; dann dazu noch eine, von der er nur eine Hand sieht. `bodies` hat die Nummern `1`, `1 2`, `2`, `1 2`, `2 3`, `2 3`: Wer wiedererkannt ist, hat seine 1 zurück, die neue Person ist die 3 und erbt nichts, und wer keine Mitte hat, kommt nicht vor. Nach einem Neustart ist die nächste neue Person die 4.

## Was der Bau an entschiedenen Regeln ändert

- [[MOD-15]], [[SRC-01]] und [[PORT-44]] zeigen an `(Tracker kinect)`, dass das Modell an einer Art hält, die es nicht kennt. Der Bau nimmt dort eine andere Art, die noch fehlt (`Ndi`), und nennt jedes Beispiel unter „For Johannes“; ihre Sätze ändern sich nicht. [[ISLAND-37]] nennt in seinem Text die Matte aus `SZ-12` als `Tracker`; dort steht dann `OscIn`.
- [[86-devices]] bekommt eine Zeile in der Tabelle der Arten und die Regeln `TRACK-n`; der Vorsatz DEVICE ist voll.
- Im Korpus: `SZ-03-partikel-modul` (Zeilen 9, 30 und 36 und eine Funktion), `SZ-09-gpu-simulation` (Zeile 44, dazu `wand-lage` und die höhere Hand), `SZ-12-garten` (Zeile 5) und die Seiten der drei Szenarien. `17-rauch` bleibt. Der PRD nennt für die Matte `serialport`; dort kommt OSC dazu.

## Belege

Gerechnet am 24.12.2026 mit dem Probebau auf 2cdd25e1. Die Programme des Korpus nach dem Probebau:

| Programm | hält noch an |
| --- | --- |
| `17-rauch` | `divergence`, `gradient`, `to-unit-cube`, `orbit-camera`, `camera-ray`, `ray-box`, `sky` |
| `SZ-03-partikel-modul`, mit der Änderung aus F1 | `spawn-count`, `hud` (gebaut in Pull Request 661); darunter liegen `draw-points` und `draw-circles`. `SZ-07` ruft den Akt und hält an denselben |
| `SZ-09-gpu-simulation`, mit `wand-lage` | `output-size`: wie groß `(rel 0.5)` ist, bevor eine Wand da ist |
| `SZ-12-garten`, mit der Matte als `OscIn` | `draw-points`, und `signatures`: ob das `fold` im Garten Events von außen liest |
| `03-foyer` | `Presets`, `Schedule`, `StateMachine`, `run`, `approach`, `Blob`, `add` |
| `28-ledraum` | `Venue` mit `LedWall`, `walls`, `off-axis-camera` und andere |

In `SZ-09` liegt mit `(vec2 (+ 0.5 (* 0.25 h.x)) (- 0.5 (* 0.25 (- h.y 0.5))))` als `wand-lage` für eine Wand von vier Metern die erhobene Hand aus F1 bei (0.625, 0.4375).

## Nachtrag, 25.12.2026, 03:13 UTC

Aus der Durchsicht des Baus mit frischem Kontext (PR 742). Alle drei Karten waren da beantwortet; an den Antworten ändert sich nichts.

1. **N5 bekommt einen neuen Wortlaut**, weil der alte der Antwort A auf K3 widersprach. Dort steht „wenn er sie noch nie sah, die Mitte des Körpers“; nach „sonst die letzte, die dort stand“ bliebe die Hand an der Stelle, an der jemand hereinkam. Er heißt jetzt: „Sieht der Sensor den Kopf oder eine Hand nicht, steht dort die Lage, die er vermutet, sonst die letzte, die er gesehen oder vermutet hat, und wenn es noch keine gibt, `pos`.“ Läuft jemand, dessen Hand der Sensor noch nie sah, von x = 0 über 1 nach 2, ist `hand-right` 0, 1, 2 und nicht 0, 0, 0.
2. **Die Begründung von P3 war zu weit.** „Wer am längsten da ist, steht also vorn und bleibt es“ gilt nur unter denen, die nicht fort waren: Geht die 1, bleibt die 2 und kommt die 1 wieder, so steht sie wieder vorn, und ein Bild, das `first` folgt, springt zu ihr zurück. N9 bleibt, wie er ist.
3. **„Noch niemand“ in N8** meint alle Tracker des Programms. Zwei Listen lassen sich so mit `append` verbinden, ohne dass ein Schlüssel doppelt vorkommt.
4. **Offen** ist, wohin x und z bei einem Sensor zeigen, der senkrecht nach unten oder oben schaut; N3 sagt es nicht. Das wird die Frage NR-239, und das Modell hält dort an.
