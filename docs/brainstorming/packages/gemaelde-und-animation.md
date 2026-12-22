# Gemälde und Animation: Fragen zum Entscheiden

Paket Gemälde und Animation, [Issue #341](https://github.com/fugator/fugator/issues/341). Stand vor der ersten Karte: 22.12.2026, nach der frischen Durchsicht; geprüft an `main` bei a08912d, wo der Zweig beginnt, und an den offenen Pull Requests 337 (Zeichnen und Raster), 339 (Beispiele in 76-camera und 77-draw) und 343 (Kern-Rest). Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Dein Bild vom 19.12.2026 hat zwei Hälften. Die erste, der Strich im Raum, ist seit [[ADR-0094]] entschieden. Dieses Paket bringt die zweite: Ein **Gemälde** sind Striche in der Ebene einer **Pose** im Raum; Gemälde stehen in **Gruppen**, Gruppen in Gruppen. Eine Pose hat einen Ort, eine Drehung und eine Größe, und Posen setzen sich zusammen. Julia malt mit schräger oder fliegender Kamera auf eine solche Ebene: Jeder Punkt des Stifts wird auf die Ebene projiziert, dann wird gefittet. **Animationen** sind Bezier-Kurven über die Zeit, von Hand gesetzt oder aus Live-Eingabe gefittet. Beim Abspielen laufen nur Kurven.
2. Dafür schreibe ich ein neues Szenario, **SZ-17 „Gemälde im Raum“**: ein Wald, ein Mond, ein Vogel, eine Kamerafahrt. Unter den Empfehlungen findet der Prüfer darin keinen Fehler; das Modell hält an den neuen Namen an und an dem, was Bibliothek Teil 2 und Geräte und Ausgänge bringen.
3. **Drei Karten**, alle drei spürt man an SZ-17: **K1**: Wie kommt ein Strich an die Pose seines Gemäldes (unter einer Antwort ist das Zittern der Striche ein Fehler)? **K2**: Wird ein Strich dicker, wenn sein Gemälde größer wird (Cue 6, der Mond wächst)? **K3**: Was gibt eine Animation vor ihrem ersten und nach ihrem letzten Schlüssel (Cues 2, 5 und 6)? Ich empfehle jedes Mal A. K1 und K2 berühren entschiedenen Text; die Karten sagen, welchen.
4. Ohne Karte entscheidet dein Merge: sechs Wurzeln (F1 Gemälde als Daten des Programms, F2 die Pose aus Ort, Quaternion und einer Größe, F5 die Projektion vor dem Fit, F6 der eigene Typ der Animation, F8 ihr Fit, F9 der Rhythmus je Strich), einen Konflikt mit entschiedenem Text (F10, eine Animation auf der GPU), das Szenario selbst (F11), 22 kleine Fragen, 9 Folgerungen, 50 neue Sätze und einen neuen Code. Bei F5, F8 und F9 bin ich nicht sicher, dass man nichts spürt; das steht bei ihnen, und willst du dort eine Karte, bekommst du sie. Damit sind [[NR-101]], [[NR-102]] und [[NR-103]] beantwortet.
5. Es hängt an zwei Nachbarn: `turn` braucht `sin` und `cos` aus Bibliothek Teil 2 (ADR-0107, dort mit einer Karte zum Bogenmaß), und das Szenario liest die Punkte eines Strichs mit `points` (Bibliothek Teil 2) und braucht einen Stift ohne `:fit` (Geräte und Ausgänge). Eine neue Frage braucht das Paket nicht.

## Worum es geht

**Umfang.** [[ADR-0094]] („Zeichnen in 3D“), unter „Folgen“: „Gemälde und Gruppen im Raum, Animationskurven, Malen mit schräger oder bewegter Kamera und eine Show, in der nur Kurven laufen, kommen in das Paket „Gemälde und Animation“ mit einem neuen Szenario (Karte über den Zuschnitt).“ Die Karte über den Zuschnitt hast du am 19.12.2026 um 13:05:09 UTC beantwortet, mit „Eigenes Paket danach“; die Folge auf der Karte lautete: „Hier: Strich im Raum (Stift in den Raum, Bezier-Fit mit Farbe und Dicke, Röhre, Kamera). Danach „Gemälde und Animation“ mit einem neuen Szenario aus deinem Bild.“ Dein Bild vom 19.12.2026, 12:46:34 UTC, im Wortlaut: „Der Tablet Input ist eine Reihe von Punkten, Farben und Dicken. Dieser wird in den Raum projiziert und dann mittels CurveFit in eine Bezier Curve gefittet .... Jeweils auch für Farbe und Dicke.  Gespeichert wird nur die Curve. Die Gemälde ... Viele Curven im Raum können dann in 3D platziert skaliert animiert werden. Eine Show enthält wiederum viele Gemälde die wiederum auch in Gruppen zusammengefasst sind und auch Über die Gruppen animiert werden. Animationen sind auch Bezierkurven. Die auch aus realtimeInput gefitted werden. Wird eine Show abgespielt laufen im Prinzip nur die Curven“. Dazu kommen die drei Fragen, die die Marionette (`brainstorming/marionette-ga.md`) aufgeworfen hat: [[NR-101]] (eine Hierarchie von Transformationen; ihre Antwort 4 nennt dieses Paket), [[NR-102]] (`cross` und Quaternionen) und [[NR-103]] (der Rhythmus eines abgespielten Strichs).

**Was es nicht bringt.** Die Bits von `sin` und `cos` ([[NR-77]]), Operatoren, die eine Kurve lesen (`points`, `length-of`), `noise2` und `smoothstep`: Bibliothek Teil 2. Was der Stift liefert, auch ohne `:fit`, und ob ein Punkt des Stifts eine Zeit trägt: Geräte und Ausgänge. Die offenen Fragen des Zeichnens [[NR-01]] bis [[NR-06]]: Zeichnen und Raster (PR 337). Dazu Skelette, deren Striche sich über Gelenke biegen, Größen je Achse, Timelines mit Spuren (SZ-11), geometrische Algebra, Bibliotheken für Gruppen, und was Cues, Bindings, `Go` und `Panic` tun. Der Abschnitt „Nicht in diesem Paket“ nennt jedes mit seinem Ort.

**Stand.** Das Modell kennt keine Pose, keine Drehung und keine Animation; an `pose`, `compose`, `project`, `anim`, `anim-at`, `fit-anim` und den Typen `Pose` und `Anim` hält es am Kasten `library` an ([[20-expressions]]). Ein Kreuzprodukt rechnet es nur innen, für die Kamera ([[CAM-06]]).

**Ein Wort.** „Lage“ heißt im entschiedenen Text eine Stelle, ein Punkt ([[CAM-02]], [[DRAW-61]], [[DRAW-74]]). Was dieses Paket bringt, Ort, Drehung und Größe zusammen, heißt hier darum **Pose**, wie der Typ `Pose`.

**So liest du es.** Nach [[ADR-0079]] bekommt eine Karte nur, was man beim Schreiben oder auf der Bühne spürt, an einem Programm eines Szenarios oder des Korpus, oder was du verlangst. Das Programm ist von der Bühne her geschrieben, vor den Karten; es steht ganz unten im Anhang, und die Zeilen, die ich nenne, zählen dort. Zu jedem Satz stehen Beispiele mit ihrem Ergebnis. Das Modell kennt nichts davon: Die Zahlen hat ein kleines Skript gerechnet, das nur die Sätze nachrechnet, in binary32 mit denselben Schritten wie die Hilfen des Modells in [[76-camera]] (es liegt nicht im Repository). Die Bilder hat das Modell gerechnet, an Strichen, die das Skript schon nach dem Satz über die Pose in die Welt gelegt hat; für die Zahlen dort (Vielfache von 1/4, Größe 2, Drehungen um 180°) gibt das genau dieselben Punkte. Ein Bild schreibe ich als Tabelle der Deckung je Texel, Zeile für Zeile, die oberste zuerst, auf 8 × 8 unter der Kamera ohne Angabe ([[CAM-08]]). Eine Zeit wie `(seconds 2)` schreibe ich kurz als 2 s.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) hält, weil Posen und Animationen an nichts hängen als an ihren Argumenten (Z1). [[AN-02]] (dieselbe Rechnung, dasselbe Bit auf der CPU) trägt die Zahlen, weil jeder Satz die Schritte seiner Rechnung in binary32 nennt (N1, N9, N11, N15, N15a, N31, N40, N41, N43); nur `turn` hängt an den Bits von `sin` und `cos` ([[NR-77]]). [[GPU-16]] und [[AN-03]] gelten unverändert: Die Pose rechnet je Instanz auf der CPU, auf der GPU wird sie nur angewandt (F3). Die fünf Gesetze [[ZS-20]] bis [[ZS-24]] berührt das Paket nicht.

## Das Szenario: Gemälde im Raum (SZ-17)

**Die Show.** Julia und Johannes spielen „Waldnacht“. In der Probe stellt Johannes im Text die Ebenen auf, auf die gemalt wird: zwei Bäume, schräg zueinander, eine Ebene flach am Boden für das Gras, weit hinten den Himmel mit einer Ebene für die Sterne und einer für den Mond, und den Vogel. Julia malt am Tablett hinein, Cue für Cue: den linken Baum, den rechten, dann das Gras. Fürs Gras lässt Johannes die Kamerafahrt laufen, und Julia malt aus der fliegenden Kamera auf den Boden; für Sterne und Mond steht die Kamera wieder vorn. Dann nimmt Johannes zwei Bewegungen auf: am Fader, wie der Wald sich im Wind wiegt, 20 Sekunden lang, und am XY-Pad den Flug des Vogels. Beide werden gefittet und gespeichert, wie die Gemälde.

In der Show:

- **Cue 1 „Wald“:** Die Bäume und das Gras entstehen Strich für Strich, in dem Rhythmus, in dem Julia sie in der Probe gemalt hat, vom ersten Strich des linken Baums an.
- **Cue 2 „Wind“:** Der Wald wiegt sich, wie am Fader aufgenommen, und bleibt am Ende stehen, wo der Fader stand (K3).
- **Cue 3 „Vogel“:** Der Vogel fliegt seinen Weg, und Julia malt ihn, während er fliegt; was sie malt, bleibt auf ihm und fliegt mit.
- **Cue 4 „Mond“:** Sterne und Mond erscheinen Strich für Strich.
- **Cue 5 „Fahrt“:** Die Kamera fliegt in zwölf Sekunden um den Wald herum; Julia malt weiter Gras, auf die Ebene am Boden, die unter ihr wegdreht.
- **Cue 6 „Vollmond“:** Der Mond wächst in drei Sekunden auf das Doppelte (K2).
- **Cue 7 „Ruhe“:** Alle Bewegungen bleiben stehen, wo sie gerade sind; was gemalt ist, bleibt.
- Nach einem Neustart des Hosts ist alles wieder da, was gemalt und aufgenommen wurde. Dieselben Eingaben zu denselben Zeiten geben dasselbe Bild, auf das Bit.

**Was das Programm dafür tut** (Anhang, Zeilen in Klammern):

- Ein Strich ist ein Record des Programms mit Kurve, Farbe, Breite und `born`, der Zeit seit dem Cue, der die oberste Gruppe seines Bilds zeigte (Zeile 8). Ein Bild hat einen Namen, eine Pose und seine Striche, eine Gruppe einen Namen, eine Pose, ihre Bilder und ihre Gruppen (Zeilen 10 und 12; [[TYPE-11]]).
- Die Ebenen stellt `aufbau` auf (Zeilen 47 bis 62), etwa `(Bild :name "baum-links" :pose (pose :pos (vec3 -1.5 0.0 0.0) :rot (turn (vec3 0.0 1.0 0.0) 0.4)) :striche (leer))`. Was gemalt ist, liegt in `(Stored gemalt …)`, die beiden Bewegungen in `(Stored wind-anim :type (Anim Schwung) …)` und `(Stored flug-anim :type (Anim Flug) …)` (Zeilen 64 bis 66).
- Jede Bewegung hat einen Start, den ein Cue setzt, und „Ruhe“ hält sie an, indem sie sich merkt, wann (Zeilen 25, 82 bis 98, 187 bis 193). Was zu einer Zeit gilt, rechnet `ab` aus dem Start und dieser Zeit.
- Kommt ein Stück vom Stift, rechnet die Island `buehne` die Pose des Bilds, in das Julia gerade malt, in der Welt, zur Zeit dieses Ticks: die Posen der Gruppen darüber, ihre Bewegungen und die Pose des Bilds, mit `compose` zusammengesetzt (Zeilen 121, 122 und 137 bis 154). Jeden Punkt des Stücks projiziert sie mit `(project p.pos o.pose :camera kam)` auf dessen Ebene, nimmt die Dicke mit, die `project` umrechnet, und fittet dann mit `fit-curve` (Zeilen 166 bis 179). So entsteht der Strich in den Einheiten seines Bilds und fliegt mit dem Vogel mit.
- Die Kamerafahrt und das Wachsen des Mondes sind von Hand gesetzte Animationen, Anker, Griff, Griff, Anker (Zeilen 69 bis 79). Die Island `probe` sammelt in der Probe jeden Tick einen Schlüssel aus Zeit und Wert des Faders oder Pads und speichert am Ende `(fit-anim wind :tolerance 0.01)` (Zeilen 203 bis 218).
- `main` rechnet in jedem Tick aus der Zeit, den Starts und dem Gespeicherten die Pose jedes Strichs in der Welt (Zeilen 125 bis 134, 221 bis 227) und gibt die Liste `draw-strokes`, das die Pose jedes Elements liest; `:offset` lässt die Striche zittern, so stark, wie der Regler `zittern` steht (Zeilen 228 bis 230).

**Was das Modell heute sagt.** `python model/spec.py run` auf das Programm, an a08912d: kein Befund. Es hält an: `pose` (20 Stellen), `Pose` als Typ (10), `anim` und `anim-at` (je 4), `compose` (3), `fit-anim` (2), `project` (1), die vier Typen `(Anim …)`; außerhalb dieses Pakets an `points` (Zeile 170), `noise2` (230), `Venue`, `pen-overlay`, `output`, `Cues`, `Bindings`, `PenStroke`, `Committed`, an den Angaben des Stifts und am Kasten `rates` für `:range [-0.3 0.3]`, wie bei SZ-16. Der Prüfer meldet jeweils nur die äußerste Form, die er nicht kennt; an `turn` hält er darum erst, wenn er `pose` kennt.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Art | Karte | warum |
| --- | --- | --- | --- |
| F1 Gemälde und Gruppen sind Daten des Programms | Wurzel; beantwortet [[NR-101]] | keine | SZ-17 schreibt seine Records unter jeder Antwort selbst und läuft gleich (ADR-0079 Satz 4) |
| F2 Eine Pose: Ort, Quaternion, eine Größe | Wurzel; beantwortet [[NR-102]] | keine | kein Programm sieht unter einer anderen Darstellung der Drehung anders aus oder bekommt einen Fehler (Satz 4) |
| F3 Die Pose am Strich | Wurzel und Konflikt: erweitert [[DRAW-56]] und [[DRAW-59]], macht eine Ausnahme zu [[CAM-02]] | **K1** | an SZ-17, Zeile 230: unter B ist das Zittern der Striche `E-ZEICHNEN-06` ([[DRAW-64]]), unter A und C nicht |
| F4 Die Breite unter der Größe einer Pose | Wurzel; unter A Konflikt mit [[DRAW-14]] und [[DRAW-70]] | **K2** | auf der Wand von SZ-17 in Cue 6: der Mond wächst mit seinen Linien, oder seine Linien bleiben dünn |
| F5 Malen auf eine Ebene im Raum | Wurzel | keine, mit Zweifel | die Gegenposition legt Striche um einen Bruchteil der Toleranz anders (Satz 2); der Zweifel steht dort |
| F6 Eine Animation ist eine Kurve über die Zeit | Wurzel | keine | die Animationen von SZ-17 laufen unter jeder Antwort gleich, bis auf die Bits (Satz 2) |
| F7 Vor dem ersten und nach dem letzten Schlüssel | Wurzel | **K3** | auf der Wand von SZ-17 nach Cue 2, 5 und 6: stehen bleiben, von vorn beginnen oder zurückspringen |
| F8 Eine Animation aus Live-Eingabe fitten | Wurzel | keine, mit Zweifel | die Antworten unterscheiden sich innerhalb der Toleranz (Satz 2); der Zweifel steht dort |
| F9 Der Rhythmus eines vorbereiteten Bilds | Wurzel; beantwortet [[NR-103]] | keine, mit Zweifel | die andere Antwort lässt sich unter entschiedenem Text nicht schreiben: ein Punkt des Stifts hat keine Zeit ([[SRC-04]]) |
| F10 Eine Animation auf der GPU | Konflikt: erweitert [[GPU-41]] und [[GPU-28]] | keine | kein Programm liest eine Animation auf der GPU (Satz 4) |
| F11 Das Szenario SZ-17 | neues Szenario mit Seite und Programm | keine | dein Merge nimmt es auf; die Karten zeigen, was es unter jeder Antwort tut |
| P1 bis P22 | kleine Fragen | keine | folgen entschiedenem Text oder einem Vorbild; kein Programm trennt ihre Antworten |
| Z1 bis Z9 | Folgerungen | keine | folgen aus entschiedenem Text und den Antworten |

Die Karten kämen in dieser Folge: K1, K2, K3. K2 setzt K1 A voraus, die Beispiele von K1 und K2 setzen K3 A voraus; wo eine Karte anders ausgeht, sage ich bei der nächsten, was sich ändert. Willst du zu einem Punkt ohne Karte eine, bekommt er eine (ADR-0079 Satz 5).

## Was schon gilt

| Was gilt | Quelle | Was es hier heißt |
| --- | --- | --- |
| „Eine Lage `Vec2` (x, y) beim Zeichnen ist der Punkt (x, y, 0) der Welt.“ | [[CAM-02]] | gilt für jedes Element ohne Pose wie bisher; mit einer Pose ist (x, y, 0) ein Punkt der Ebene des Bilds, den die Pose erst in die Welt legt (F3, Konflikt) |
| „Eine Kamera bildet einen Punkt q der Welt in den Raum des Ziels ab: Mit f, der Richtung von `eye` zu `target`, r = f × `up` und o = r × f, alle drei mit Länge 1, v = q − `eye` und k = 2 tan(`fov`/2) liegt er bei x = 1/2 + (v·r) / ((v·f)·k·B/H) und y = 1/2 − (v·o) / ((v·f)·k), für ein Ziel mit B × H Texeln.“ | [[CAM-06]] | rechnet das Kreuzprodukt schon (F2) und gibt den Strahl der Projektion (F5) |
| „Die Tiefe eines Punkts ist v·f.“ | [[CAM-07]] | die Tiefe des Treffpunkts misst die Dicke (F5) |
| „Ohne `:camera` zeichnet `draw` mit der Kamera, die aus (0, 0, 8) auf (0, 0, 0) blickt, mit (0, 1, 0) als `up`, k = 1/4, `near` 0.01 und `far` 1000.0.“ | [[CAM-08]] | in ihrer Welt liefert der Stift seine Lagen (Z5 von [[ADR-0094]]) |
| „Damit ein Strich unter dem Stift liegt, liefert der Stift Lagen in der Welt, die die Kamera ohne Angabe zeigt: die Mitte der Fläche bei (0, 0), y nach oben. Was ein Gerät liefert, sagt das Paket Geräte und Ausgänge.“ | [[ADR-0094]], Z5 | ein Punkt des Stifts ist eine Stelle des Bildes, nicht der Welt einer anderen Kamera (F5) |
| „Ein Dreieck deckt, von der Kamera abgebildet, die Probepunkte in seinem Inneren und auf seinen oberen und linken Kanten; was davon eine Tiefe unter `near` oder über `far` hat, deckt nichts.“ | [[DRAW-41]] | `near` und `far` gehören dazu, auch für `project` (N16) |
| „Die Eckpunkte einer Kurve wechseln als Anker und Griffe, A G G A G G A …, und je zwei Anker mit den zwei Griffen zwischen ihnen sind ein kubisches Bezier-Stück.“ | [[DRAW-08]] | Vorbild für die Schlüssel einer Animation (F6) |
| „Ein Stück aus den Ankern a und d und den Griffen b und c geht durch die Punkte (1 − t)³·a + 3(1 − t)²t·b + 3(1 − t)t²·c + t³·d für t von 0 bis 1.“ | [[DRAW-09]] | dieselbe Formel über die Zeit (F6) |
| „Felder des Eckpunkts aus `Float`, Vektoren und `Color` gehen entlang eines Stücks nach der Formel von N52.“; „Die übrigen Felder nimmt ein Punkt vom Anker am Anfang seines Stücks.“ | [[DRAW-12]], [[DRAW-13]] | ebenso die Felder eines Schlüssels (F6) |
| „Hat der Eckpunkt einer Kurve das Feld `width` oder `color`, ist die Breite oder Farbe des Strichs an einem Punkt die des Elements mal der des Feldes dort, je Kanal, und hat das Element keine, die des Feldes.“ | [[DRAW-14]] | Dicke und Farbe je Punkt, wie du schreibst („Jeweils auch für Farbe und Dicke“); unter K2 A mit einer Pose mal ihrer Größe (Konflikt) |
| „Ein Zeichen-Operator der Bibliothek liest von einem Element die Felder, die seine Signatur nennt, und ein Slot gleichen Namens ersetzt das Feld.“ | [[DRAW-55]] | trägt `pose` und `:pose` (F3) |
| „`draw-strokes` liest von einem Element `curve`, eine Kurve, `width`, eine `Float`, `color`, eine `Color`, und, wenn es das gibt, `id`.“ | [[DRAW-56]] | bekommt `pose` dazu (F3, Konflikt) |
| „`:width (fn [s] …)`, `:color (fn [s] …)` und `:grow (fn [s] …)` rechnen je Instanz auf der CPU, `:offset (fn [s p u] …)` je Eckpunkt und `:fragment (fn [f s] …)` je Pixel.“ | [[DRAW-59]] | bekommt `:pose` je Instanz auf der CPU dazu (F3, Konflikt) |
| „Ein Slot je Instanz auf der GPU, je Eckpunkt oder je Pixel ist ein GPU-Slot im Sinn von [[GPU-05]]; ein Slot je Instanz auf der CPU ist kein GPU-Körper.“ | [[DRAW-31]] | `:pose` darf eine Animation lesen, ein Slot je Eckpunkt nicht (F3 C, F10) |
| „`:offset` gibt `d`, und jeder Punkt der zerlegten Kurve rückt um `d` entlang der Normalen der Kurve an ihm; `p` ist seine Lage, `u` sein Anteil an der Länge, und ohne `:offset` ist `d` 0.“ | [[DRAW-61]] | mit einer Pose ist `p` die Lage in der Ebene des Bilds, und die Normale ([[DRAW-62]]) liegt in ihr (F3, Konflikt) |
| „`:grow` schneidet, bevor `:offset` schiebt.“; „`:offset` an einer Kurve mit Eckpunkten aus `Vec3` ist `E-ZEICHNEN-06`.“ | [[DRAW-63]], [[DRAW-64]] | die Pose legt erst danach (F3); an einer schon gelegten Kurve aus `Vec3` gibt es kein Zittern (K1 B) |
| „Elemente mit gleichem `id` sind ein Strich: …“ | [[DRAW-58]] | die Stücke eines Strichs bleiben ein Strich, auch projiziert |
| „Die Breite eines Strichs ist der Durchmesser seiner Röhre in Einheiten der Welt.“ | [[DRAW-70]] | Ausgang von K2; unter K2 A mit einer Pose in Einheiten des Bilds (Konflikt) |
| „`(fit-curve xs :tolerance e)` ergibt eine Kurve aus Bezier-Stücken, deren Anker Eckpunkte von `xs` sind, der erste und der letzte eingeschlossen.“ und [[DRAW-74]] bis [[DRAW-81]] | [[DRAW-73]] | fittet die projizierten Punkte (F5); Vorbild für `fit-anim` (F8) |
| „Während der Stift zeichnet, liefert `Pen` jedes fest gewordene Stück eines Strichs als `(Committed s)`, alle Stücke eines Strichs mit derselben `StrokeId`.“ | [[SRC-05]] | der Rhythmus zwischen den Stücken (F9) |
| „Ein Event oder Wert eines Geräts trägt die Zeit, zu der das Gerät es liefert, und wird zugestellt wie eine Nachricht.“ | [[SRC-06]] | jedes Stück hat seinen Tick (F9) |
| „Das Modul `input` der Bibliothek hat die Records `PenSample` mit `pos`, `pressure` und `tilt`, `PenStroke` mit `id`, `curve` und `width` und das Enum `PenEvent` mit dem Fall `Committed`, wie F2 sie schreibt.“ | [[SRC-04]] | ein Punkt des Stifts hat keine Zeit (F9) |
| „Zwei `ShowTime` voneinander abgezogen ergeben eine `Duration`, …“ | [[TIME-05]] | die Zeit seit einem Cue |
| „`(seconds t)` einer `Duration` oder `ShowTime` ist die Zahl ihrer Sekunden als `Float`, aus dem genauen Bruch einmal gerundet zur nächsten Zahl und bei Gleichstand zu der mit gerader letzter Stelle.“ | [[TIME-10]] | Vorbild für den Anteil u einer Animation (N31) |
| „`(cycle t d)` ist der Anteil, den `t` seit dem letzten ganzzahligen Vielfachen von `d` erreicht hat, als `Float` von 0 bis unter 1, aus dem genauen Bruch einmal gerundet.“; „In `(cycle t d)` darf `t` auch eine `Duration` sein.“ | [[TIME-12]], [[TIME-19]] | eine Schleife kann ein Programm selbst schreiben (K3) |
| „Ein `Stored` hält jeden Wert, der auf der CPU liegt, außer `Events`; …“ | [[STORE-07]] | Gemälde und Animationen werden gespeichert (Z2) |
| „Ein Typ enthält sich selbst nur in einer Liste.“ | [[TYPE-11]] | eine Gruppe enthält Gruppen (F1) |
| „Ein Record, ein Enum, ein Fall oder ein Interface, das wie ein Name der Bibliothek heißt, verdeckt diesen in seinem Modul und dort, wohin `use` es bringt.“; „Heißt ein `defop` wie ein Name aus kern 1.3 oder der Bibliothek, meint dieser Name im ganzen Programm den `defop`.“ | [[MOD-30]], [[DEFOP-08]] | eigene `Quat`, `cross` und `project` im Korpus laufen weiter (Z9) |
| „`(dot a b)` ist die Summe der Produkte je Komponente, von `x` an addiert, jedes Produkt und jede Summe einzeln gerundet.“; „`(normalize v)` teilt jede Komponente von `v` durch `(length v)`.“ | [[LIB-36]], [[LIB-39]] | Vorbild für die Rundung (P6) |
| „`(Option T)` ist das eingebaute Enum mit den Fällen `(Some x)`, mit `x` vom Typ `T`, und `(None)`.“ | [[LIB-44]] | Ergebnis von `project` und `anim-at` |
| „Was in einem GPU-Körper nicht lesbar ist (Listen, Geometrie; `kern.md` 9.2), ist auch eingefangen ein Fehler.“; „Ein Feld wechselnder Größe im GPU-Delegate zu lesen ist ein Fehler.“; „Strings, Maps und Listen wechselnder Länge im GPU-Körper sind ein Fehler.“ | [[GPU-24]], [[GPU-28]], [[GPU-41]] | eine Animation gehört dazu (F10) |
| „Von den Namen, die Teil 1 der Bibliothek gibt, liegen `seconds`, `cycle`, `ShowTime` und `Duration` in `time`, `StrokeId` in `input` und alle anderen in `core`.“ | [[LIB-02]] | Vorbild für N20 (P1) |
| „Nicht in diesem Paket, wie das Dokument sagt: … Operatoren, die eine Kurve lesen oder verlängern (`points`, `length-of`, `extend`); `:offset` an Kurven aus `Vec3`.“ | [[ADR-0094]], Folgen | `points` bringt Bibliothek Teil 2 |

## Wurzeln und Konflikte

### F1 Gemälde und Gruppen sind Daten des Programms (Wurzel, keine Karte)

**Frage.** Bringt die Bibliothek Typen für ein Gemälde und eine Gruppe und einen Operator, der eine ganze Gruppe zeichnet, oder schreibt ein Programm sie als eigene Records, und die Bibliothek bringt nur die Posen? Das ist [[NR-101]]: „Ob die Bibliothek eine Hierarchie von Transformationen bringt, einen Baum aus Gliedern, von denen jedes seine Lage relativ zu seinem Elternglied hat (ein Skelett), sagt kein Text.“

**Antworten.**

- **A: Daten des Programms, Posen aus der Bibliothek (Empfehlung).** Die Bibliothek bringt `Pose`, `compose` und die Pose am Strich (F2, F3). Ein Programm schreibt seine Gemälde und Gruppen als Records, eine Gruppe mit einer Liste von Gruppen ([[TYPE-11]]), und läuft den Baum mit einem `defop` ab, das sich selbst aufruft. In SZ-17 sind das vier kurze Operatoren: `platziere` (alle Striche einer Gruppe mit ihrer Pose in der Welt), `pose-des-bilds`, `ort-des-bilds` und `male-in` (Anhang, Zeilen 125 bis 163).
- **B: Typen und ein Operator der Bibliothek.** Etwa `Painting` und `Group` mit festen Feldern und `draw-group`. Kostet: Jede Show hängt anderes an eine Gruppe (welcher Cue sie zeigt, welche Animation sie bewegt, einen Namen, unter dem Julia hineinmalt); die Bibliothek müsste alles vorsehen, oder ein Programm kopiert doch in eigene Records.
- **C: Eine flache Liste mit Eltern-Index**, wie das Rig in 41 seine Gelenke, als `fold` in topologischer Reihenfolge. Kostet: `at!` gibt es noch nicht ([[NR-101]], „Wo es auffiel“), und ein Kind vor seinem Eltern bemerkt kein Prüfer.

**Beispiel unter A.** Aus dem Programm (Zeile 132): `(compose hier b.pose)` ist die Pose eines Bilds in der Welt, wenn `hier` die seiner Gruppe ist. Sitzt eine Gruppe bei (0, 0, −2) und ihr Bild mit Größe 0.5 bei (1, 0, 0) in ihr, liegt der Punkt (2, 0, 0) des Bilds bei (2, 0, −2) in der Welt (N10).

**Empfehlung: A.** Die Bits legt `compose` fest; den Baum legt das Programm fest, wie es ihn braucht. In der Sache ist das Antwort 1 von [[NR-101]] („Keine eigene Form“), nur mit einem Baum statt einer Liste in topologischer Reihenfolge, sodass ihre Kosten, ein Kind vor seinem Elternglied, nicht entstehen; Antwort 4 sagt, wo es entschieden wird, hier. Antwort 2, ein Baum der Bibliothek, kommt nicht. Ein Skelett ist dann eine Gruppe aus Gruppen, deren Posen sich bewegen. Eine Bibliothek in Fuga für häufige Bäume kann später kommen, ohne dass sich an der Sprache etwas ändert.

### F2 Eine Pose: Ort, Quaternion, eine Größe (Wurzel, keine Karte)

**Frage.** Womit beschreibt Fuga eine Pose im Raum? Das trägt [[NR-102]]: „Ob die Bibliothek ein Kreuzprodukt `cross` für `Vec3` und einen Typ für Drehungen wie Quaternionen hat, sagt kein Text.“

**Antworten.**

- **A: `Pose` aus Ort, Quaternion und einer Größe (Empfehlung).** `(pose :pos p :rot q :scale s)`, mit `(turn achse winkel)` für eine Drehung, `place`, `compose` und `invert`; dazu `cross`. Die Drehung ist ein Record `Quat` mit `w`, `x`, `y`, `z`, wie ihn deine klassische Marionette (41b) schreibt.
- **B: Eulerwinkel**, wie 28-ledraum `(Pose :pos (vec3 -1.5 1.2 0.0) :yaw 90.0)` schreibt. Kostet: Zwei Drehungen setzen sich nicht wieder zu drei Winkeln zusammen, ohne `atan2` und eine Reihenfolge der Achsen; bei 90° Neigung fallen zwei Achsen zusammen.
- **C: Eine Matrix 4 × 4.** Kostet: 16 Zahlen statt 8, Scherung und Größe je Achse kommen mit, und eine Matrix, die keine Pose mehr ist, bemerkt niemand.
- **D: Motoren der geometrischen Algebra**, wie 41a. Kostet: eigene Zahlentypen und `*` für sie (Gruppe NJ); dein Material schlägt vor, GA „als Bibliothek, nicht als Voraussetzung der Sprache“ (`marionette-ga.md`, Abschnitt 3).

**Eine Größe, nicht drei.** Mit einer Größe für alle Achsen ist `compose` zweier Posen wieder eine Pose, ein Strich bleibt rund, `.u` bleibt der Anteil der Länge, und die Breite unter K2 ist eine Zahl mal einer Zahl. Größen je Achse kommen, wenn ein Programm sie braucht.

**Was A kostet.** `Quat` ist ein gewöhnlicher Record; wer eine von Hand schreibt, ist für ihre Länge verantwortlich. Eine `Quat`, deren Länge nicht 1 ist, gibt mit N9 keine Drehung: (2, 0, 0, 0) lässt jeden Punkt, wo er ist, (0, 0, 0, 2) legt (1, 0, 0) nach (−7, 0, 0) und (0, 1, 0) nach (0, −7, 0) und lässt (0, 0, 1), wo es ist. Das streckt je Achse, und dann gilt nicht mehr, was der Absatz davor verspricht. `turn` und `compose` geben die Länge 1, bis auf die Rundung (P8).

**Beispiel unter A.** Eine Drehung um 180° um z ist `(Quat :w 0.0 :x 0.0 :y 0.0 :z 1.0)`, genau. `(place (pose :rot dreh) (vec3 1.0 2.0 0.0))` ist (−1, −2, 0). Die Reihenfolge zählt: `(compose dreh schieb)` mit `schieb` = `(pose :pos (vec3 1.0 0.0 0.0))` hat `pos` (−1, 0, 0), `(compose schieb dreh)` hat (1, 0, 0) (N9, N10).

**Empfehlung: A.** Quaternionen setzen sich ohne Verlust zusammen, kennen keinen Zusammenfall der Achsen und sind mit acht Zahlen je Pose klein; deine klassische Fassung der Marionette hatte damit 0 Schreibfehler, die PGA-Fassung 4 (`korpus/41-befunde.md`). `cross` kommt in dieses Paket, nicht in Teil 2, weil `compose` und `project` es brauchen; die Bits sind die, mit denen [[CAM-06]] schon rechnet. [[NR-102]] ist damit beantwortet wie in Antwort 1, nur in diesem Paket statt in Teil 2 (Bibliothek Teil 2 hat `cross` diesem Paket am 22.12.2026 überlassen). [[NR-102]] hatte die Drehungen an die Frage geknüpft, ob geometrische Algebra in die Bibliothek kommt; A entscheidet sie vorher. Kommt GA später als Bibliothek, gibt es zwei Wege zu drehen, wie Antwort 1 als Kosten nennt.

### F3 Die Pose am Strich (Wurzel und Konflikt, Karte K1)

**Frage.** Wie kommt ein Strich an die Pose seines Gemäldes?

**Programm von der Bühne.** SZ-17, Zeilen 14, 132 und 228 bis 230: Jedes Element der Liste trägt seine Pose in der Welt im Feld `pose`, und `:offset` lässt die Striche zittern, so stark, wie der Regler `zittern` steht.

**Antworten.**

- **A: `draw-strokes` liest `pose` (Empfehlung).** Hat ein Element ein Feld `pose`, oder steht ein Slot `:pose (fn [s] …)`, legt `draw-strokes` jeden Punkt der zerlegten Kurve, nachdem `:grow` geschnitten und `:offset` geschoben hat, mit `place` in die Welt (N21, N21a, N22). Der Slot rechnet je Instanz auf der CPU, wie `:width` ([[DRAW-59]]); er darf darum eine Animation und ein `Stored` lesen.
  - SZ-17: läuft, wie es geschrieben ist. Die Striche zittern in der Ebene ihres Bilds und drehen sich mit ihm.
- **B: Das Programm legt die Kurven selbst.** `draw-strokes` bleibt, wie es ist; ein Programm baut aus jeder Kurve eine neue aus `Vec3`, in jedem Tick, in dem sich eine Pose bewegt.
  - SZ-17: `platziere` braucht einen Operator, der die Eckpunkte einer Kurve gibt (Bibliothek Teil 2), einen Record mit `pos` aus `Vec3` und für jeden Strich `(curve …)` über die gelegten Eckpunkte, jeden Tick neu. Zeile 230 ist dann `E-ZEICHNEN-06` ([[DRAW-64]]): An einer Kurve aus `Vec3` gibt es kein `:offset`, die Striche zittern nicht mehr. Jede bewegte Kurve ist ein neuer Wert, der neu hochgeladen wird (`kern.md` 6.4 Nr. 1).
- **C: Ein Slot je Eckpunkt**, etwa `:transform (fn [s p u] …)`, wie 25-szene3d ihn schreibt: Er gibt je Punkt der zerlegten Kurve, nachdem `:offset` geschoben hat, den Punkt der Welt.
  - SZ-17: eine Zeile mehr, `:transform (fn [s p u] (place s.pose p))`; dann sieht es aus wie unter A. Der Slot ist ein GPU-Körper ([[DRAW-31]]); `s.pose` darf er lesen, eine Animation nicht (F10), also rechnet ein Programm die Pose doch je Instanz vorher, wie SZ-17 es tut. Was `:transform` mit der Breite, `.u` und `.normal` tut, müsste ein eigener Satz sagen; dafür kann er biegen, was eine Haut über Gelenken einmal braucht.

**Beispiel unter jeder Antwort.** Ein waagrechter Strich von (−4, 0) nach (4, 0) mit Breite 0.5 und `:offset (fn [s p u] 0.25)` deckt ohne Pose die Zeilen 2 und 3 ganz, die übrigen 0. Steht sein Bild auf dem Kopf, mit der Pose `(pose :rot (Quat :w 0.0 :x 1.0 :y 0.0 :z 0.0))`, 180° um x:

- A: Er rückt in seiner Ebene nach oben und liegt in der Welt unten: Zeilen 4 und 5 ganz, die übrigen 0.
- B: Mit dem `:offset` ist es `E-ZEICHNEN-06`; ohne liegt der Strich auf y = 0: Zeilen 3 und 4 ganz, die übrigen 0.
- C: wie A, Zeilen 4 und 5. Schöbe `:offset` erst nach dem Legen, in der Welt, läge er in den Zeilen 2 und 3, als hätte sich das Bild nicht gedreht.

**Konflikt.** [[DRAW-56]] zählt auf, was `draw-strokes` liest, und [[DRAW-59]], wo seine Slots rechnen; beide sind entschieden ([[ADR-0094]] ist versiegelt). A ändert ihren Wortlaut nicht, bringt aber Sätze dazu, die über sie hinausgehen (N21, N21a). [[CAM-02]] sagt: „Eine Lage `Vec2` (x, y) beim Zeichnen ist der Punkt (x, y, 0) der Welt.“ Mit einer Pose ist (x, y, 0) unter A ein Punkt der Ebene des Bilds, und erst `place` legt ihn in die Welt (N22); das ist eine Ausnahme zu [[CAM-02]], für Elemente mit einer Pose. Ebenso ist `p` in [[DRAW-61]] („`p` ist seine Lage“) dann die Lage in der Ebene des Bilds, und die Normale von [[DRAW-62]] liegt in ihr. Für jedes Element ohne Feld `pose` und ohne Slot `:pose` bleibt alles, wie es ist; ein Programm wie SZ-16 merkt nichts. Ein Programm mit einem Feld `pose` anderer Art an einem Strich bekäme `E-TYP-09`, wie heute ein Feld `width` aus `Int`; unter `korpus/`, `korpus/neu/` und in den Beispielen unter `docs/spec/` hat kein Element von `draw-strokes` ein Feld `pose` (22-pga hat `(defrecord Body (pose Motor) …)`, zeichnet aber mit `:position`). C bräuchte einen eigenen Slot und berührte [[DRAW-59]] ebenso.

**Empfehlung: A.** Die Kurve bleibt derselbe Wert, und je Tick ändert sich nur die Pose, acht Zahlen je Strich. Das ist „laufen im Prinzip nur die Curven“ in der Form, in der es billig ist (Z4). `:offset` zittert in der Ebene des Bilds und dreht sich mit ihm (Z5). C kann später dazukommen, wenn Striche sich biegen sollen.

### F4 Die Breite unter der Größe einer Pose (Wurzel, Karte K2; unter A ein Konflikt)

**Frage.** Wird ein Strich dicker, wenn die Pose seines Gemäldes ihn größer macht?

**Programm von der Bühne.** SZ-17, Cue 6 „Vollmond“: `bewegung` gibt der Gruppe `mond` in drei Sekunden die Größe 2 (Zeilen 114 bis 117, mit `wuchs` aus den Zeilen 75 bis 79). Julia hat den Mond mit dem Stift gemalt; seine Linien haben die Dicke, die sie beim Malen sah. K2 setzt K1 A voraus: Unter K1 B rechnet ein Programm die Breite selbst, unter K1 C sagt `:transform` nichts über sie, und es gilt B.

**Antworten.**

- **A: Der Strich wächst mit (Empfehlung).** Die Breite ist die, die der Strich ohne Pose hätte, mal dem Betrag der Größe der Pose (N23). Ein Gemälde ist ein Ding im Raum; doppelt so groß ist es ganz doppelt so groß. Doppelt so groß und doppelt so weit weg sieht es aus wie vorher.
  - SZ-17: Der Vollmond ist doppelt so groß, mit doppelt so dicken Linien; er sieht aus wie Julias Mond, nur größer.
- **B: Die Breite bleibt in Einheiten der Welt.** Die Größe legt nur die Punkte der Kurve; die Röhre bleibt so dick, wie [[DRAW-14]] und [[DRAW-70]] sagen.
  - SZ-17: Der Vollmond ist doppelt so groß, seine Linien so dünn wie vorher; er sieht feiner gezeichnet aus als der, den Julia malte.

Beim Malen sieht Julia unter beiden Antworten die Dicke, die sie malt: `project` rechnet die Größe unter A heraus und unter B nicht (N18).

**Beispiel unter jeder Antwort.** Ein Bild mit einem Strich von (−0.5, 0) nach (0.5, 0), Breite 0.25, ohne Pose: Zeilen 3 und 4 sind 0, 0.188, 0.5, 0.5, 0.5, 0.5, 0.188, 0; die übrigen 0. Dasselbe Bild mit `(pose :scale 2.0)`:

- A: Zeilen 3 und 4 ganz, achtmal 1; die übrigen 0. Mit `(pose :pos (vec3 0.0 0.0 -8.0) :scale 2.0)`, doppelt so weit weg, wieder genau das Bild ohne Pose.
- B: Zeilen 3 und 4 achtmal 0.5; die übrigen 0. Doppelt so weit weg: Zeilen 3 und 4 sind 0, 0.0625, 0.25, 0.25, 0.25, 0.25, 0.0625, 0.

**Konflikt unter A.** [[DRAW-14]] sagt, was die Breite eines Strichs an einem Punkt ist („die des Elements mal der des Feldes dort“), und [[DRAW-70]]: „Die Breite eines Strichs ist der Durchmesser seiner Röhre in Einheiten der Welt.“ Unter A ist die Breite eines Elements mit einer Pose dagegen eine in Einheiten seines Bilds, und N23 nimmt sie mal der Größe; das ist eine Ausnahme zu beiden, für Elemente mit einer Pose. B berührt keinen entschiedenen Text.

**Empfehlung: A.** Unter A rechnet sich alles in der Ebene des Bilds, und ein Programm, das doch gleich dicke Linien will, teilt in `:width` durch die Größe, die es kennt. Unter B müsste jedes Programm, das ein Gemälde als Ding behandelt, die Breite selbst mit der Größe jeder Gruppe darüber malnehmen.

### F5 Malen auf eine Ebene im Raum (Wurzel, keine Karte, mit Zweifel)

**Frage.** Julia sieht am Display das Bild einer Kamera, die schräg steht oder fliegt, und malt auf eine Ebene im Raum. Wie wird aus einem Punkt des Stifts ein Punkt der Ebene, und wann wird gefittet?

**Was gilt.** Der Stift liefert Lagen in der Welt der Kamera ohne Angabe (Z5 von [[ADR-0094]]); das ist eine Stelle des Bildes: Die Kamera ohne Angabe zeigt die Lage (x, y) dort, wo das Display sie hat. Deine Worte geben die Folge: „in den Raum projiziert und dann mittels CurveFit in eine Bezier Curve gefittet“.

**Vorschlag.** `(project p e :camera c)` sucht den Punkt der Ebene z = 0 der Pose `e`, an dem `c` zeigt, was die Kamera ohne Angabe bei `p` zeigt (N14). Der Strahl dorthin beginnt bei `eye` und hat die Richtung d = f + r·(p.x·k/2) + o·(p.y·k/2), mit f, r, o und k von `c` nach [[CAM-06]] (N15); das ist der Strahl, den P9 von [[ADR-0094]] für die Stelle des Ziels angibt, an der [[CAM-08]] `p` zeigt, auf jedem Seitenverhältnis. Der Treffpunkt ist q = eye + λ·d mit n = R(e.rot, (0, 0, 1)) und λ = ((e.pos − eye)·n) / (d·n), in dieser Folge gerundet (N15a). Das Ergebnis ist `(Some h)` mit dem Punkt in den Einheiten von `e` als `h.pos` und dem Faktor `h.scale`, mit dem eine Dicke vom Display zur Dicke in diesen Einheiten wird, oder `(None)`, wenn der Strahl die Ebene nicht in einer Tiefe von `near` bis `far` trifft (N16 bis N18). Gefittet wird danach, in der Ebene: `(fit-curve punkte :tolerance 0.005)` über die projizierten Punkte, mit Dicke und Farbe als Feldern ([[DRAW-80]]).

**Beispiele.** Unter der Kamera ohne Angabe, `p` = (0.5, 0.25):

- auf die Ebene z = 0, `(pose)`: `(Some (Hit :pos (vec2 0.5 0.25) :scale 1.0))`. Ohne Kamera und ohne Pose ist alles wie in SZ-16.
- auf `(pose :pos (vec3 0.0 0.0 -8.0))`, doppelt so weit weg: `h.pos` (1.0, 0.5), `h.scale` 2.0: Der Punkt rückt doppelt so weit nach außen, und die Dicke wird doppelt, damit sie gleich aussieht.
- auf `(pose :scale 2.0)`: (0.25, 0.125) und 0.5, unter K2 B 1.0.
- auf `(pose :rot (Quat :w 0.0 :x 0.0 :y 1.0 :z 0.0))`, die Ebene von hinten gesehen: (−0.5, 0.25) und 1.0; von hinten gemalt ist das Bild gespiegelt, wie es sein muss.
- auf eine Ebene hinter dem Auge, `(pose :pos (vec3 0.0 0.0 10.0))`, oder hinter `far`, `(pose :pos (vec3 0.0 0.0 -2000.0))`: `(None)`.
- auf den Boden, `(pose :pos (vec3 0.0 -1.0 0.0) :rot (Quat :w 0.70710677 :x -0.70710677 :y 0.0 :z 0.0))`, bei `p` = (0, −0.5): n = (0.0, 0.99999994, 0.00000006), d = (0, −0.0625, −1), λ = 15.999992, der Treffpunkt in der Welt q = (0.0, −0.99999952, −7.9999924), `h.pos` (0.0, 7.9999924), `h.scale` 1.999999. Bei `p` = (0.5, −0.5): `h.pos` (0.9999995, 7.9999924). Die Zahlen sind nicht rund, weil 0.70710677 die Wurzel aus 1/2 nur in binary32 ist; rechnete man den Treffpunkt im Raum von `(invert e)`, kämen andere Bits heraus (0.0, 7.9999919), darum nennt N15a den Weg.

**Gegenposition: erst fitten, dann legen.** Der Stift fittet wie in SZ-16 (`:fit (FitCurve …)`), und das Programm legt die Anker und Griffe der fertigen Kurve auf die Ebene. Unter einer Kamera mit Perspektive bleibt eine Bezier-Kurve dabei keine Bezier-Kurve: Was auf dem Display rund war, liegt auf einer schrägen Ebene ein wenig anders, und deine Worte nennen die Folge andersherum.

**Zweifel.** Ob man den Unterschied sieht, habe ich nicht gemessen. Der Stift liefert ein Stück alle zwölf Ticks ([[SRC-05]]), ein Stück ist darum kurz, und auf einem kurzen Stück weicht die gelegte Kurve kaum ab; auf einer stark schrägen Ebene wie dem Boden in Cue 5 wird es mehr. Ich gebe F5 keine Karte, weil ich keinen Unterschied über der Toleranz zeigen kann; willst du eine, bekommst du sie.

**Empfehlung.** Der Vorschlag. Er braucht zwei Dinge von anderswo: einen Stift, der ohne `:fit` die rohen Punkte liefert (Geräte und Ausgänge), und `points`, das die Punkte einer Kurve als Liste gibt (Bibliothek Teil 2). Welche Kamera `project` nimmt, wählt das Programm; SZ-17 nimmt die des Ticks, in dem das Stück ankommt (P21).

### F6 Eine Animation ist eine Kurve über die Zeit (Wurzel, keine Karte)

**Frage.** „Animationen sind auch Bezierkurven.“ Was ist eine Animation für Fuga, und wie liest man sie zu einer Zeit?

**Antworten.**

- **A: Ein eigener Typ `(Anim S)`, die Zeit läuft je Stück gleichmäßig (Empfehlung).** Ein Schlüssel ist ein Record mit dem Feld `t` vom Typ `Duration` und beliebigen anderen Feldern. Die Schlüssel wechseln wie die Eckpunkte einer Kurve als Anker und Griffe ([[DRAW-08]]). Zur Zeit x liegt in einem Stück von Anker a bis Anker d der Anteil u = (x − a.t)/(d.t − a.t), und die Felder aus `Float`, Vektoren und `Color` gehen nach [[DRAW-09]] mit u; die Zeiten der Griffe zählen nicht. Langsam an und langsam aus schreibt man mit Griffen gleich den Ankern: `(Wuchs :t 0 s :scale 1.0)`, `(Wuchs :t 1 s :scale 1.0)`, `(Wuchs :t 2 s :scale 2.0)`, `(Wuchs :t 3 s :scale 2.0)` (Anhang, Zeilen 75 bis 79).
- **B: `Curve` mit der Zeit als Koordinate.** Eine Kurve, deren Eckpunkte die Zeit als x tragen und die Werte als Felder. Kostet: Die Zeit ist dann eine `Float` statt einer `Duration` und rundet bei jeder Rechnung; `fit-curve` misst Abstände in der Ebene aus Zeit und Wert, als wären Sekunden und Werte dieselbe Einheit; und zur Zeit x muss man den Parameter der Kurve erst suchen, wie unter C.
- **C: Wie A, aber die Zeiten der Griffe zählen** (eine „F-Curve“, wie in Blender oder After Effects). Kostet: Zur Zeit x muss `anim-at` eine Gleichung dritten Grades nach u lösen, und welche Bits dabei herauskommen, hängt am Verfahren; ein Griff, dessen Zeit vor seinem Anker liegt, lässt die Zeit rückwärts laufen und muss verboten werden.

**Was A kostet.** Jeder Schlüssel braucht ein `t` (N25), auch ein Griff, und dort zählt es nicht. Wer es liest, könnte meinen, es zähle. `fit-anim` gibt einem Griff das `t` seines Ankers (N44); von Hand schreibt man es am besten auf die Drittel des Stücks, wie SZ-17, denn dort meint es unter A und C dasselbe (P22).

**Beispiel unter A.** Schlüssel (0 s, 0.0), (1 s, 0.0), (2 s, 1.0), (3 s, 1.0): zu 0.75 s 0.15625, zu 1.5 s 0.5, zu 3 s und danach 1.0; zu 1 s, u = 1/3 einmal gerundet, 0.25925925. Hier liegen die Griffe auf den Dritteln des Stücks, bei 1 s und 2 s; dann ist unter C die Zeit dasselbe Polynom in u wie unter A, und die Werte sind dieselben bis auf die Bits, die das Lösen gibt. Lägen die Griffe anderswo, etwa beide bei 0 s, liefe unter C auch die Zeit langsam an, und die Werte wären andere.

**Warum keine Karte.** In SZ-17 liegen die Griffe der von Hand gesetzten Animationen auf den Dritteln (`fahrt` bei 4 s und 8 s eines Stücks bis 12 s, `wuchs` bei 1 s und 2 s eines Stücks bis 3 s), und ein Fit legte sie unter C auch dorthin. Auf der Bühne laufen beide Animationen unter A, B und C gleich, bis auf die Bits (ADR-0079 Satz 2).

**Empfehlung: A.** Sie rechnet mit der Formel, die Fuga für Kurven schon hat, ohne ein Verfahren zum Suchen, und jeder Record mit einem `t` kann Schlüssel sein, auch einer mit einem Ort, einer Farbe und einem Winkel zugleich.

### F7 Vor dem ersten und nach dem letzten Schlüssel (Wurzel, Karte K3)

**Frage.** Was gibt `(anim-at a x)`, wenn x in keinem Stück liegt: vor dem ersten Anker, ab dem letzten, oder bei einer Animation aus einem Schlüssel?

**Programm von der Bühne.** SZ-17 liest seine Animationen in den Zeilen 101, 107, 111 und 115, jeweils zur Zeit seit ihrem Start, und dort, wo `anim-at` `(None)` gibt, nimmt es die Ruhelage, `(pose)`, und die Kamera von vorn. Johannes hat den Fader 20 Sekunden bewegt und ihn am Ende nicht ganz auf 0 zurückgebracht; der letzte Schlüssel neigt den Wald um 0.1 (knapp 6°). Die Kamerafahrt endet nach 12 Sekunden hinter dem Wald, das Wachsen des Mondes nach 3 Sekunden bei der Größe 2.

**Antworten.**

- **A: Halten (Empfehlung).** Vor dem ersten Anker gilt der erste, ab dem letzten der letzte.
  - Cue 2: Der Wald bleibt nach dem Wind um 0.1 geneigt stehen, ohne Sprung. Cue 5: Die Kamera bleibt hinter dem Wald stehen. Cue 6: Der Mond bleibt voll. Vor Cue 2 rechnet `ab` die Zeit 0 und hält den ersten Schlüssel, die Ruhelage.
- **B: Wiederholen.** Ab dem letzten Anker beginnt die Animation von vorn, mit der Spanne vom ersten bis zum letzten Anker.
  - Cue 2: Der Wald wiegt sich nach 20 Sekunden von vorn, mit einem Sprung von 0.1 zurück auf den Anfang, immer wieder. Cue 5: Die Kamera springt alle 12 Sekunden zurück nach vorn und fliegt wieder. Cue 6: Der Mond springt alle 3 Sekunden auf die Größe 1 zurück und wächst von neuem. So bis Cue 7.
- **C: Nichts.** In keinem Stück ist es `(None)`; das Programm sagt, was dann gilt.
  - Cue 2: Der Wald springt nach dem Wind von 0.1 in die Ruhelage. Cue 5: Die Kamera springt nach 12 Sekunden nach vorn. Cue 6: Der Mond springt nach 3 Sekunden auf die Größe 1 zurück.

**Beispiel unter jeder Antwort.** Schlüssel (0 s, 0.0), (1 s, 0.2), (2 s, 0.2), (3 s, 0.1), ein Stück:

- A: zu 2 s 0.16296296, zu 2.5 s 0.1412037, zu 3 s 0.1, zu 5 s 0.1; zu −1 s 0.0.
- B: zu 3 s 0.0 (der Anfang des nächsten Durchlaufs), zu 5 s dasselbe wie zu 2 s, 0.16296296; zu −1 s 0.0, wie unter A.
- C: zu 2.5 s 0.1412037; zu 3 s, zu 5 s und zu −1 s `(None)`.

Wer unter A eine Schleife will, rechnet die Zeit selbst, etwa `(seconds (* (cycle x spanne) (seconds spanne)))` ([[TIME-12]], [[TIME-19]]); wer unter B halten will, begrenzt x selbst. Beide brauchen dafür die Spanne der Animation, die kein Operator gibt.

**Empfehlung: A.** Halten springt nie; eine aufgenommene Bewegung endet dort, wo der Mensch am Fader sie enden ließ. Eine Angabe wie `(anim xs :after :loop)` kann später kommen, wenn eine Show sie braucht.

### F8 Eine Animation aus Live-Eingabe fitten (Wurzel, keine Karte, mit Zweifel)

**Frage.** „Die auch aus realtimeInput gefitted werden.“ Wie wird aus vielen Schlüsseln, einer je Tick, eine Animation mit wenigen?

**Antworten.**

- **A: Steigungen aus den Nachbarn (Empfehlung).** Jeder Anker ist ein aufgenommener Schlüssel. An jedem Schlüssel ist die Steigung (v⁺ − v⁻)/(t⁺ − t⁻) mit seinen Nachbarn davor und danach; der Griff nach einem Anker liegt um ein Drittel der Spanne mal seiner Steigung weiter, der vor einem Anker um ebenso viel zurück. Weicht ein Schlüssel um mehr als `e` ab, teilt der mit der größten Abweichung, wie bei `fit-curve` ([[DRAW-78]]). Zwei Stücke an einem Anker haben dieselbe Steigung: Die Bewegung ruckt dort nicht.
- **B: Griffe nach kleinsten Quadraten**, je Stück frei, wie δ in [[DRAW-80]]. Kostet: An jedem Anker kann die Geschwindigkeit springen.
- **C: Das Verfahren von `fit-curve` in der Ebene aus Zeit und Wert** ([[DRAW-76]]). Kostet: Es braucht die Zeiten der Griffe (F6 C) und gibt an den Ankern nur gleiche Richtungen, nicht gleiche Geschwindigkeiten.

**Beispiel unter A.** Schlüssel (0 s, 0), (1 s, 1), (2 s, 2), (3 s, 3) mit `e` = 0.1: ein Stück, Griffe 1.0 und 2.0. Schlüssel (0 s, 0), (1 s, 1), (2 s, 0), (3 s, 0) mit `e` = 0.1: Anker bei 0, 1, 2 und 3 s, Griffe 0.33333334 und 1.0, 1.0 und 0.16666667, −0.16666667 und 0.0. Zwischen 2 s und 3 s schwingt der Wert ein wenig unter 0, am tiefsten bei 2⅓ s mit −0.074074067, weil er bei 2 s noch fällt. Mit `e` = 1.0 bleibt es ein Stück, Griffe 1.0 und 0.0.

**Zweifel.** Ich empfehle A, weil B an den Ankern rucken kann; zugleich gebe ich F8 keine Karte, weil alle drei Antworten innerhalb von `e` an der Aufnahme bleiben. Beides zusammen heißt: Ich glaube, dass man den Ruck sieht, wenn eine Bewegung schnell ist und `e` groß, aber ich kann es an SZ-17 nicht zeigen; dort bewegt sich der Wald um höchstens 0.01 im Bogenmaß neben der Aufnahme. Willst du eine Karte, bekommst du sie.

**Empfehlung: A.** Sie ist kurz zu sagen, läuft ohne Gleichungssystem und ruckt nicht.

### F9 Der Rhythmus eines vorbereiteten Bilds (Wurzel, keine Karte, mit Zweifel)

**Frage.** Das ist [[NR-103]]: „Woher ein vorbereiteter Strich beim Abspielen den Rhythmus nimmt, in dem er gezeichnet wurde, sagt kein Text: Ein Eckpunkt der Kurve eines Strichs trägt keine Zeit.“

**Programm von der Bühne.** SZ-17, Cue 1 „Wald“ und Cue 4 „Mond“: Jeder Strich trägt `born`, die Zeit seit dem Cue, der die oberste Gruppe seines Bilds zeigte (Zeilen 147 bis 154 und 177), und `:grow` zeigt `(/ (seconds (- auf s.born)) 0.4)` davon (Zeilen 133 und 229): Ab seiner Zeit wächst ein Strich in 0.4 s zu ganzer Länge. Eine Uhr zählt beides, `born` und `auf`, darum entsteht das Gras in Cue 1 nach den Bäumen, wie in der Probe.

**Antworten.**

- **A: Je Strich (Empfehlung).** Ein Gemälde trägt die Zeit je Strich, und ein Strich wächst nach seiner Länge, so schnell, wie das Programm es mit `:grow` sagt. Neu ist dafür nichts: Jedes Stück eines Strichs kommt in seinem Tick ([[SRC-05]], [[SRC-06]]) und wird im Programm ein eigener Strich mit eigenem `born` und derselben Id ([[DRAW-58]]); so erscheinen auch die Stücke eines langen Strichs nacheinander. Das sind die Antworten 2 und 3 von [[NR-103]] zusammen.
- **B: Je Punkt.** Jeder Punkt trägt die Zeit seit dem Anfang seines Strichs, im eigenen Record des Programms (`fit-curve` führt sie mit, [[DRAW-80]]), und ein neuer Slot zeigt einen Strich bis zu dem Punkt, an dem diese Zeit erreicht ist, etwa so: „`:until (fn [s] x)` zeigt von einem Strich die Punkte, deren Feld `t` höchstens x ist.“ Das ist Antwort 1 von [[NR-103]].

**Beispiel unter jeder Antwort.** Julia hat einen Strich des Mondes in 0.6 s gemalt: neun Zehntel seiner Länge in einem Schwung in 0.1 s, das letzte Zehntel langsam in 0.5 s.

- A: 0.1 s nach seinem `born` zeigt er ein Viertel seiner Länge, nach 0.4 s die ganze; er wächst gleichmäßig.
- B: 0.1 s danach zeigt er neun Zehntel, nach 0.4 s 0.96, nach 0.6 s die ganze; er schießt heraus und schleicht dann, wie Julias Hand.

**Warum keine Karte.** B lässt sich unter entschiedenem Text nicht schreiben: Ein Punkt des Stifts hat keine Zeit ([[SRC-04]]), und alle Punkte eines Stücks kommen in einem Tick ([[SRC-05]]); woher die Zeit je Punkt käme, entscheidet Geräte und Ausgänge. Dazu wäre `:until` ein neuer Slot, der [[DRAW-56]] und [[DRAW-59]] erweitert wie `:pose`. Heute ist darum nur A zu haben, und B ersetzte A nicht, es käme dazu: Ein Programm, das unter A geschrieben ist, bliebe unter B, wie es ist.

**Zweifel.** Auf der Bühne sieht man den Unterschied, sobald B geht. Ich schlage vor, dass dein Merge A entscheidet und [[NR-103]] damit beantwortet ist, und dass B mit Geräte und Ausgänge kommt, wenn der Stift dort eine Zeit je Punkt bekommt; dann bekäme `:until` dort eine Karte. Willst du es schon hier auf einer Karte, bekommst du sie, mit B als „erst nach Geräte und Ausgänge“.

**Empfehlung: A.** Sie braucht nichts Neues und gibt den Rhythmus zwischen den Strichen und ihren Stücken, den man auf der Bühne am meisten sieht.

### F10 Eine Animation auf der GPU (Konflikt mit [[GPU-41]] und [[GPU-28]], keine Karte)

Eine Animation ist ein Wert wechselnder Größe wie eine Liste. [[GPU-41]] nennt „Strings, Maps und Listen wechselnder Länge“ (`E-GPU-04`), [[GPU-28]] „Ein Feld wechselnder Größe“ (`E-GPU-03`), [[GPU-24]] das, was eingefangen ist; eine Animation nennt keiner wörtlich. Vorschlag: Im GPU-Körper gilt eine Animation wie eine Liste wechselnder Länge (N45); eingefangen oder im GPU-Körper ist sie dann `E-GPU-04` wie eine Liste, als Feld im Delegate `E-GPU-03` wie ein Feld wechselnder Größe. Das erweitert entschiedene Regeln um einen Typ, ohne ihren Wortlaut zu ändern. Kein Programm liest eine Animation auf der GPU; SZ-17 liest sie in Operatoren, die `main` und `buehne` auf der CPU rechnen, und hängt das Ergebnis als Pose an jedes Element (F3).

### F11 Das Szenario SZ-17 (neues Szenario, keine Karte)

Dein Merge nimmt SZ-17 auf: eine Seite `product/SZ-17.md` mit der Show, wie sie oben steht, und das Programm im Anhang als `brainstorming/korpus/neu/SZ-17-gemaelde-im-raum.fuga`. Der Treiber des Korpus liest es dann, und es darf keinen Fehler haben. Was es unter jeder Antwort der drei Karten tut, zeigen die Karten. Es nimmt an, was SZ-16 auch annimmt und kein entschiedener Text sagt: was `Venue`, `Output`, `Pen`, `Cues`, `Bindings`, `Go` und `Panic` tun.

## Kleine Fragen

- **P1 Module.** Wie [[LIB-02]]: `Anim`, `anim`, `anim-at` und `fit-anim` liegen in `time`, wo `Duration` liegt; alle anderen Namen dieses Pakets in `core` (N20). Ohne Vorsatz sieht jedes Modul sie ohnehin ([[MOD-05]]).
- **P2 Namen.** Englisch wie die Bibliothek. `place` und nicht `rotate`, denn `rotate` behält Bibliothek Teil 2 für die Drehung einer `Vec2` um einen Winkel; `compose` und nicht `*`, denn Fuga überlädt nicht ([[DEFOP-28]]); `turn` für eine Drehung um eine Achse.
- **P3 Der Winkel von `turn`** ist im Bogenmaß, wie `sin` und `cos` nach der Empfehlung von Bibliothek Teil 2; entscheidest du dort Grad, nimmt `turn` Grad. `:fov` an `camera` bleibt in Grad ([[CAM-04]]).
- **P4 Eine Achse der Länge 0** gibt die Drehung um nichts, (1, 0, 0, 0), wie eine Richtung der Länge 0 bei [[DRAW-82]] (0, 0, 0) ist.
- **P5 Die Felder von `Quat`** heißen `w`, `x`, `y`, `z`, in dieser Folge, wie in 41b.
- **P6 Rundung.** Jedes Produkt und jede Summe einzeln, von links, in der Folge, in der der Satz sie schreibt, wie [[LIB-36]] und P22 von [[ADR-0094]].
- **P7 Eine negative Größe** spiegelt durch den Ort der Pose; die Breite nimmt unter K2 A den Betrag. Eine Größe 0 legt jeden Punkt auf den Ort der Pose: Unter K2 A ist das Bild dann weg, unter K2 B ein runder Punkt so breit wie der Strich. `project` gibt bei der Größe 0 `(None)`, `invert` eine Pose mit unendlicher Größe.
- **P8 Länge einer `Quat`.** `place`, `compose` und `invert` meinen eine Drehung der Länge 1; für eine andere rechnen sie nach denselben Sätzen und geben, was F2 unter „Was A kostet“ zeigt, ohne Warnung. `turn` gibt immer Länge 1, bis auf die Rundung, `compose` zweier solcher auch.
- **P9 `project`** gibt `(None)`, wenn der Strahl parallel zur Ebene läuft oder sie nicht in einer Tiefe von `near` bis `far` trifft, beide eingeschlossen wie bei [[DRAW-41]].
- **P10 `project` ohne `:camera`** nimmt die Kamera ohne Angabe ([[CAM-08]]), wie `draw`.
- **P11 Ein Record `Hit`** mit `pos` und `scale` als Ergebnis von `project`, statt zweier Operatoren, die denselben Strahl zweimal rechnen.
- **P12 Das `t` des Ergebnisses** von `anim-at` ist x, nicht das eines Ankers.
- **P13 Ein Schlüssel allein** ist ein Anker ohne Stück; was `anim-at` dann gibt, sagt K3 (unter A zu jeder Zeit ihn). Ein oder zwei Schlüssel nach dem letzten vollen Stück zählen nicht und geben eine Warnung zur Laufzeit, wie bei einer Kurve ([[DRAW-11]]).
- **P14 Wächst die Zeit** von einem Anker zum nächsten nicht, gibt `anim` eine Warnung zur Laufzeit, und `anim-at` nimmt das erste Stück, in dem x liegt; liegt x in keinem, sagt K3, was gilt.
- **P15 Die übrigen Felder eines Griffs** von `fit-anim`, auch `t`, sind die des Ankers am Anfang seines Stücks, wie bei `fit-curve` ([[DRAW-81]]).
- **P16 Der Abstand zweier Schlüssel** für `fit-anim` nimmt alle Zahlen ihrer Felder aus `Float`, Vektoren und `Color` zusammen. Mischt ein Schlüssel Einheiten, etwa Meter und Bogenmaß, gilt `e` für beide; ein Programm, das das nicht will, fittet zwei Animationen.
- **P17 Ein Schlüssel mit einer Zeit**, die nicht größer ist als die des letzten gezählten, zählt für `fit-anim` nicht, wie ein Punkt mit derselben Lage bei `fit-curve` ([[DRAW-74]]).
- **P18 Ein Feld `pose` anderer Art** an einem Element von `draw-strokes` ist `E-TYP-09`, wie heute ein Feld `width` aus `Int`.
- **P19 Der Slot `:pose`** rechnet je Instanz auf der CPU, damit er Animationen und `Stored` lesen darf.
- **P20 Felder eines Schlüssels**, die nicht `Float`, Vektor oder `Color` sind (`Int`, `Bool`, `String`, ein Enum, eine `Quat`), nimmt `anim-at` vom Anker am Anfang des Stücks. Eine Drehung animiert man darum über einen Winkel und `turn`, wie SZ-17 den Wind.
- **P21 Die Kamera von `project`** wählt das Programm. Die Punkte eines Stücks entstehen über einige Millisekunden, die Kamera fliegt dabei weiter; SZ-17 nimmt für das ganze Stück die Kamera seines Ticks. Genauer ginge es erst mit einer Zeit je Punkt (F9 B).
- **P22 Das `t` eines Griffs** zählt unter F6 A nicht. Eine Warnung, wenn es nicht zwischen den Zeiten seiner Anker liegt, schlage ich nicht vor: `fit-anim` gibt ihm das seines Ankers, und das läge dann schon am Rand.

## Folgerungen zum Bestätigen

- **Z1 Nur Kurven laufen.** Unter den Empfehlungen ist das Bild von SZ-17 zu jeder Zeit eine Funktion der Zeit, der Starts im Ausgang `starts` und des Gespeicherten. Dieselben Eingaben zu denselben Zeiten geben dasselbe Bild ([[ZS-10]]). Was ein Sprung zu einem Cue tut, sagt kein entschiedener Text; ein Sprung, der die Starts der Cues davor so setzte, wie sie in der Show lägen, gäbe dasselbe Bild wie die Show, die bis dahin lief.
- **Z2 Gespeichert wird nur die Kurve.** Gemälde und Animationen liegen in `Stored` ([[STORE-07]]) und sind nach einem Neustart bitgleich da ([[STORE-20]]). Gespeichert sind gefittete Kurven, Posen und Schlüssel, keine Punkte des Stifts.
- **Z3 Malen auf Bewegtes.** Ein Strich liegt in den Einheiten seines Bilds; malt Julia auf den fliegenden Vogel, fliegt der Strich danach mit.
- **Z4 Hochladen.** Die Kurven ändern sich nur, wenn Julia malt; je Tick ändert sich nur die Pose je Strich. Unter [[ADR-0085]] (inkrementelles Rechnen) gehen je Tick nur die Posen zur GPU.
- **Z5 `:offset` in der Ebene des Bilds.** [[DRAW-64]] bleibt: An einer Kurve aus `Vec3` gibt es kein `:offset`; an der Kurve eines Gemäldes aus `Vec2` zittert der Strich in der Ebene seines Bilds und dreht sich mit ihm.
- **Z6 `.u` und `.normal`.** Mit einer Größe für alle Achsen bleibt `.u` der Anteil der Länge ([[DRAW-66]]); `.normal` ([[DRAW-67]]) ist eine Richtung der Welt, nach dem Legen.
- **Z7 Wer oben liegt.** Ohne `:depth` liegt der spätere Strich oben ([[DRAW-42]]); SZ-17 zeichnet mit `:depth true`, so verdecken nahe Bilder ferne. Die Folge der Liste ist die Folge, in der `platziere` den Baum abläuft.
- **Z8 Ohne Kamera und ohne Pose** gibt `project` den Punkt des Stifts selbst und die Dicke 1; ein Programm wie SZ-16 bleibt, wie es ist.
- **Z9 Eigene Namen im Korpus.** 41b definiert `Quat` und `cross` selbst; nach [[MOD-30]] und [[DEFOP-08]] verdecken sie die der Bibliothek, und 41b läuft wie vorher. Ebenso `17-rauch` (in `korpus/` und `korpus/neu/`), das ein eigenes `(defop project …)` über `Volume` hat: Der Name meint dort den `defop` ([[DEFOP-08]]). 28-ledraum in `korpus/` schreibt `(Pose :pos (vec3 -1.5 1.2 0.0) :yaw 90.0)` in einem `LedWall`; heute hält das Modell schon an `Venue` an. Liest es `Venue` einmal, ist das der Record `Pose` von N5 ohne Feld `yaw` und ein Fehler; das ist ein Treffpunkt mit Geräte und Ausgänge (dort, oder 28-ledraum schreibt `(pose :pos … :rot (turn (vec3 0.0 1.0 0.0) …))`).

## Neuer Wortlaut

Unter den empfohlenen Antworten. Wo eine Karte anders ausgeht, steht dabei, was sich ändert. Die Nummern gelten in diesem Dokument; ein Satz ist eine Regel.

**Posen im Raum** (neues Kapitel 79-poses, Präfix `POSE`)

- N1: „`(cross a b)` zweier `Vec3` ist (a.y·b.z − a.z·b.y, a.z·b.x − a.x·b.z, a.x·b.y − a.y·b.x), jedes Produkt und jede Differenz einzeln gerundet.“
- N2: „Die Bibliothek hat den Record `Quat`, eine Drehung, mit den Feldern `w`, `x`, `y` und `z` vom Typ `Float`.“
- N3: „`(turn achse w)` ist die Drehung um die `Vec3` `achse` um den Winkel `w` im Bogenmaß: (cos(w/2), n.x·sin(w/2), n.y·sin(w/2), n.z·sin(w/2)) mit n = `(normalize achse)`.“
- N4: „Hat die Achse die Länge 0, ist `(turn achse w)` die `Quat` (1, 0, 0, 0).“
- N5: „Die Bibliothek hat den Record `Pose` mit den Feldern `pos` vom Typ `Vec3`, `rot` vom Typ `Quat` und `scale` vom Typ `Float`.“
- N6: „`(pose :pos p :rot q :scale s)` ist die Pose mit diesen Feldern.“
- N6a: „Ohne `:pos` ist `pos` (0, 0, 0), ohne `:rot` ist `rot` (1, 0, 0, 0), ohne `:scale` ist `scale` 1.0.“
- N7: „`(place e v)` ist der Punkt e.pos + R(e.rot, e.scale·v): der Punkt `v` der Pose `e` in dem Raum, in dem `e` liegt.“
- N8: „Ist `v` eine `Vec2` (x, y), nimmt `place` den Punkt (x, y, 0).“
- N9: „Die Drehung R(q, m) eines `Vec3` m ist m + q.w·t + u × t, mit u = (q.x, q.y, q.z) und t = 2·(u × m), jeder Schritt je Komponente einzeln gerundet.“
- N10: „`(compose a b)` ist die Pose mit `pos` = `(place a b.pos)`, `rot` = a.rot ⊗ b.rot und `scale` = a.scale·b.scale: erst wie `b`, dann wie `a`.“
- N11: „Das Produkt a ⊗ b zweier `Quat` ist (a.w·b.w − a.x·b.x − a.y·b.y − a.z·b.z, a.w·b.x + a.x·b.w + a.y·b.z − a.z·b.y, a.w·b.y − a.x·b.z + a.y·b.w + a.z·b.x, a.w·b.z + a.x·b.y − a.y·b.x + a.z·b.w), jedes Produkt einzeln gerundet und von links summiert.“
- N12: „`(invert e)` ist die Pose mit `scale` = 1/e.scale, `rot` = (e.rot.w, −e.rot.x, −e.rot.y, −e.rot.z) und `pos` = `(place (pose :rot rot :scale scale) (- e.pos))`.“
- N13: „Die Bibliothek hat den Record `Hit` mit den Feldern `pos` vom Typ `Vec2` und `scale` vom Typ `Float`.“
- N14: „`(project p e :camera c)` sucht den Punkt der Ebene z = 0 der Pose `e`, an dem die Kamera `c` zeigt, was die Kamera ohne Angabe bei der `Vec2` `p` zeigt.“
- N15: „Der Strahl von `project` beginnt bei `eye` und hat die Richtung d = (f + r·((p.x·k)/2)) + o·((p.y·k)/2), mit f, r, o und k von `c` nach [[CAM-06]], jeder Schritt je Komponente einzeln gerundet.“
- N15a: „Der Treffpunkt ist q = eye + λ·d mit n = R(e.rot, (0, 0, 1)) und λ = ((e.pos − eye)·n) / (d·n), wobei `·` zweier Vektoren rechnet wie `dot` ([[LIB-36]]) und jeder andere Schritt je Komponente einzeln gerundet ist.“
- N16: „Ist d·n nicht 0, liegt die Tiefe s von q ([[CAM-07]]) von `near` bis `far` und ist e.scale nicht 0, ist das Ergebnis `(Some h)`, sonst `(None)`.“
- N17: „`h.pos` sind x und y von `(place (invert e) q)`.“
- N18 (K2): „`h.scale` ist (s·k) / (2·|e.scale|).“ Unter K2 B: „… ist (s·k) / 2.“
- N19: „Ohne `:camera` ist `c` die Kamera ohne Angabe ([[CAM-08]]).“
- N20: „Von den Namen dieses Pakets liegen `Anim`, `anim`, `anim-at` und `fit-anim` in `time` und alle anderen in `core`.“

**Die Pose am Strich** (Kapitel 77-draw, Präfix `DRAW`, Nummern beim Bau; unter K1 B entfallen N21 bis N23)

- N21: „`draw-strokes` liest von einem Element auch `pose`, eine `Pose`, wenn es das gibt.“
- N21a: „`:pose (fn [s] …)` rechnet je Instanz auf der CPU.“
- N22: „Mit einer Pose e liegt jeder Punkt q der zerlegten Kurve, nachdem `:grow` geschnitten und `:offset` geschoben hat, in der Welt bei `(place e q)`.“
- N23 (K2 A): „Mit einer Pose e ist die Breite eines Strichs an einem Punkt die, die er ohne Pose hätte ([[DRAW-14]], [[DRAW-56]]), mal |e.scale|.“ Unter K2 B entfällt N23.

Unter K1 C stünde statt N21 bis N22: „`:transform (fn [s p u] …)` gibt je Punkt der zerlegten Kurve, nachdem `:offset` geschoben hat, den Punkt der Welt, an dem er liegt.“

**Animation** (neues Kapitel 81-animation, Präfix `ANIM`)

- N24: „Eine Animation ist ein unveränderlicher Wert wechselnder Größe.“
- N24a: „Der Typ einer Animation nennt ihren Schlüssel: `(Anim S)`.“
- N25: „Der Schlüssel einer Animation ist ein Record mit dem Feld `t` vom Typ `Duration`.“
- N26: „Eine Animation, deren Schlüssel kein solcher Record ist, und `Anim` ohne Schlüssel sind `E-ANIMATION-01`.“
- N27: „`(anim xs)` ist die Animation aus den Schlüsseln der Liste `xs` in ihrer Reihenfolge.“
- N28: „Die Schlüssel einer Animation wechseln als Anker und Griffe, A G G A G G A …, und je zwei Anker mit den zwei Griffen zwischen ihnen sind ein Stück.“
- N29: „`(anim-at a x)` ist der Schlüssel der Animation `a` zur `Duration` `x` als `(Some k)`, und `(None)`, wenn `a` keinen Schlüssel hat.“
- N30: „x liegt im ersten Stück, für dessen Anker a und d a.t ≤ x < d.t gilt.“
- N31: „In einem Stück von Anker a bis Anker d ist der Anteil u = (x − a.t)/(d.t − a.t), aus dem genauen Bruch einmal gerundet zur nächsten `Float`, bei Gleichstand zu der mit gerader letzter Stelle.“
- N32: „Die Felder aus `Float`, Vektoren und `Color` gehen nach der Formel von [[DRAW-09]] mit u statt t.“
- N33: „Die übrigen Felder nimmt der Schlüssel vom Anker a, und sein `t` ist x.“
- N34 (K3 A): „Liegt x in keinem Stück, ist der Schlüssel der erste Anker, wenn x vor ihm liegt, und sonst der letzte, jeweils mit `t` = x.“ Unter K3 B: „Liegt x in keinem Stück und nicht vor dem ersten Anker, und ist die Spanne s vom ersten bis zum letzten Anker größer als 0, ist der Schlüssel der, den `anim-at` unter A zur Zeit x − n·s gibt, mit der kleinsten ganzen Zahl n, für die diese Zeit vor dem letzten Anker liegt, und mit `t` = x; sonst gilt N34 unter A.“ Unter K3 C: „Liegt x in keinem Stück, ist `(anim-at a x)` `(None)`.“
- N35: „Ein Schlüssel allein ist ein Anker ohne Stück.“
- N35a: „Ein oder zwei Schlüssel nach dem letzten vollen Stück zählen nicht und geben eine Warnung zur Laufzeit.“
- N36: „Ist die Zeit eines Ankers nicht größer als die des vorigen, gibt `anim` eine Warnung zur Laufzeit.“
- N37: „`(fit-anim xs :tolerance e)` ergibt eine Animation, deren Anker Schlüssel von `xs` sind, der erste und der letzte eingeschlossen.“
- N38: „Ein Schlüssel, dessen `t` nicht größer ist als das des letzten gezählten, zählt für `fit-anim` nicht.“
- N39: „Bleibt kein Schlüssel, ergibt `fit-anim` die leere Animation, bleibt einer, die Animation aus ihm allein.“
- N40: „Ein Abschnitt von Schlüssel a bis Schlüssel d wird ein Stück mit den Griffen b = a + m_a·(Δ/3) und c = d − m_d·(Δ/3), je Feld aus `Float`, Vektoren und `Color` und je Komponente einzeln gerundet, mit Δ = `(seconds (- d.t a.t))` und den Steigungen m_a und m_d.“
- N41: „Die Steigung an einem gezählten Schlüssel ist (v⁺ − v⁻) / `(seconds (- t⁺ t⁻))` mit den gezählten Schlüsseln davor und danach, am ersten mit ihm selbst statt dem davor und am letzten mit ihm selbst statt dem danach.“
- N42: „Ist ein gezählter Schlüssel im Innern des Abschnitts weiter als `e` von dem entfernt, den das Stück zu seiner Zeit gibt, teilt der erste mit dem größten Abstand den Abschnitt, und beide Teile werden so gefittet, der vordere zuerst.“
- N43: „Der Abstand zweier Schlüssel ist die Wurzel aus der Summe der Quadrate der Unterschiede aller Zahlen ihrer Felder aus `Float`, Vektoren und `Color`, in der Folge der Felder und Komponenten, jeder Schritt einzeln gerundet.“
- N44: „Die übrigen Felder eines Griffs, auch `t`, sind die des Ankers am Anfang seines Stücks.“
- N45: „Im GPU-Körper gilt eine Animation wie eine Liste wechselnder Länge.“

## Beispiele zu den Sätzen

Gerechnet wie unter „So liest du es“. Eine `-0.0` ist die Null mit Vorzeichen, die gleich 0.0 ist, wie in [[CAM-06]].

- N1: `(cross (vec3 1.0 0.0 0.0) (vec3 0.0 1.0 0.0))` gibt (0.0, 0.0, 1.0), andersherum (0.0, 0.0, −1.0). `(cross (vec3 0.0 0.0 -1.0) (vec3 0.0 1.0 0.0))` gibt (1.0, −0.0, 0.0), dieselben Bits wie r in [[CAM-06]]. `(cross (vec3 0.1 0.2 0.3) (vec3 0.4 0.5 0.6))` gibt (−0.030000001, 0.060000002, −0.030000005). `(cross (vec2 1.0 0.0) (vec2 0.0 1.0))` ist `E-TYP-09`.
- N2, N6, N6a: `(pose)` hat `rot` = `(Quat :w 1.0 :x 0.0 :y 0.0 :z 0.0)`, `pos` (0, 0, 0) und `scale` 1.0; `(pose :scale 2.0)` hat `pos` (0, 0, 0) und `scale` 2.0. `(pose :pos (vec2 1.0 0.0))` ist `E-TYP-09`.
- N3: `(turn (vec3 0.0 0.0 1.0) 1.5707964)` ist die Vierteldrehung um z; das Modell hält an [[NR-77]] an. Mit korrekt gerundetem `sin` und `cos` wäre sie (0.70710677, 0, 0, 0.70710677), und `place` damit legt (1, 0, 0) bei (0.00000006, 0.99999994, 0): x dreht zu y, rechtshändig ([[CAM-01]]).
- N4: `(turn (vec3 0.0 0.0 0.0) 1.0)` ist `(Quat :w 1.0 :x 0.0 :y 0.0 :z 0.0)`, ohne `sin` und `cos`; hier hält das Modell nicht an.
- N7, N8: `(place (pose :pos (vec3 1.0 2.0 3.0) :scale 2.0) (vec3 1.0 0.0 0.0))` gibt (3.0, 2.0, 3.0). Mit `dreh` = `(Quat :w 0.0 :x 0.0 :y 0.0 :z 1.0)`: `(place (pose :rot dreh) (vec3 1.0 2.0 0.0))` und `(place (pose :rot dreh) (vec2 1.0 2.0))` geben beide (−1.0, −2.0, 0.0).
- N9: Für `dreh` und m = (1, 2, 0): t = 2·(u × m) = (−4, 2, 0), m + q.w·t = (1, 2, 0), u × t = (−2, −4, 0), zusammen (−1, −2, 0). Für die `Quat` (0, 0, 0, 2), die nicht die Länge 1 hat: (1, 0, 0) wird (−7, 0, 0).
- N10: Mit a = `(pose :pos (vec3 0.0 0.0 -2.0))` und b = `(pose :pos (vec3 1.0 0.0 0.0) :scale 0.5)` ist `(compose a b)` die Pose mit `pos` (1, 0, −2), `rot` (1, 0, 0, 0), `scale` 0.5; `(place (compose a b) (vec3 2.0 0.0 0.0))` und `(place a (place b (vec3 2.0 0.0 0.0)))` geben beide (2.0, 0.0, −2.0). `(compose (pose :rot dreh) (pose :pos (vec3 1.0 0.0 0.0)))` hat `pos` (−1, 0, 0), andersherum (1, 0, 0).
- N11: Die Vierteldrehung um z mit 0.70710677 zweimal: (0.0, 0.0, 0.0, 0.99999994), fast genau `dreh`.
- N12: `(invert (pose :pos (vec3 1.0 2.0 3.0) :scale 2.0))` hat `pos` (−0.5, −1.0, −1.5), `rot` (1, −0, −0, −0), `scale` 0.5, und `compose` mit der Pose selbst gibt `pos` (0, 0, 0), `rot` (1, 0, 0, 0), `scale` 1.0. `(invert (pose :rot (Quat :w 0.0 :x 0.0 :y 1.0 :z 0.0)))` hat `rot` (0, −0, −1, −0).
- N13 bis N19, N15a: die Beispiele unter F5. Dazu: `(project (vec2 0.5 0.25) (pose :scale 0.0))` ist `(None)`, und `(project (vec2 0.5 0.25) (pose :rot (Quat :w 0.70710677 :x 0.70710677 :y 0.0 :z 0.0)))`, eine Ebene, in der das Auge liegt, trifft der Strahl am Auge, in einer Tiefe von etwa 0.000015, unter `near`: `(None)`.
- N20: In `(use core :as c)` ist `(c/anim (list Wuchs))` `E-NAME-07` ([[MOD-23]]); in `(use time :as t)` ist `(t/anim (list Wuchs))` die leere Animation.
- N21, N21a, N22: das Beispiel unter F3. `(defrecord S (curve (Curve Vec2)) (width Float) (color Color) (pose Float))` als Element von `draw-strokes` ist `E-TYP-09`. `:pose (fn [s] (pose :pos (vec3 0.0 0.0 -8.0)))` an demselben Strich wie unter F4 legt ihn doppelt so weit weg, halb so lang und halb so breit zu sehen: Zeilen 3 und 4 sind 0, 0, 0.0625, 0.25, 0.25, 0.0625, 0, 0; die übrigen 0. Ohne Größe trennen K2 A und B nichts.
- N23: die Beispiele unter F4.
- N24 bis N26: `(Anim Float)`, `(Anim (List Schwung))` und `Anim` allein sind `E-ANIMATION-01`; ebenso `(Anim Z)` mit `(defrecord Z (t ShowTime) (v Float))` und mit `(defrecord Z (zeit Duration) (v Float))`, und `(anim (list 1.0 2.0))`, dessen Animation `Float` als Schlüssel hätte.
- N27 bis N33: die Beispiele unter F6. Dazu, mit Vektoren: Schlüssel (0 s, (0, 0, 0)), (1 s, (1, 1, 0)), (2 s, (2, 1, 0)), (3 s, (3, 0, 0)) geben zu 1.5 s (1.5, 0.75, 0.0). Ein Feld `(n Int)` hat zu 1.5 s das `n` des Ankers bei 0 s. `(anim-at a now)` ist `E-TYP-09`, denn `now` ist eine `ShowTime`. `wuchs` aus SZ-17 gibt zu 0.5 s 1.074074, zu 1 s 1.2592591, zu 1.5 s 1.5 und ab 3 s 2.0.
- N29: `(anim-at (anim (list Schwung)) (seconds 1))` ist `(None)`.
- N34: die Beispiele unter F7.
- N35, N35a: Aus einem Schlüssel (2 s, 3.0) gibt `anim-at` unter K3 A und B zu jeder Zeit 3.0 (unter B ist die Spanne 0), unter K3 C zu jeder Zeit `(None)`. Aus fünf Schlüsseln zählt der fünfte nicht, und `anim` gibt eine Warnung.
- N36: Schlüssel (0 s, 0), (1 s, 0), (2 s, 1), (0 s, 1): eine Warnung; x liegt in keinem Stück, und unter K3 A gibt `anim-at` vor 0 s den ersten Anker, ab 0 s den letzten, mit dem Wert 1.
- N37 bis N44: die Beispiele unter F8. Dazu: (0 s, 0), (0 s, 5), (1 s, 1) geben ein Stück von (0 s, 0) bis (1 s, 1) mit den Griffen 0.33333334 und 0.6666666; der zweite Schlüssel zählt nicht. Aus einem Schlüssel wird die Animation aus ihm, aus keinem die leere.
- N45: `(let [wind (anim (list (Schwung :t (seconds 0) :winkel 0.1))) f (fn [x] (match (anim-at wind (seconds 0)) ((Some k) (+ x k.winkel)) (_ x)))] (generate (rel 1.0) (fn [p] (f p.uv.x))))` ist `E-GPU-04` am Aufruf, wie die Liste im Beispiel von [[GPU-24]]; auf der CPU aufgerufen, `(f 0.25)`, gibt es 0.35 in binary32.

## Was der Bau an entschiedenen Regeln ändert

- [[DRAW-56]] und [[DRAW-59]]: Wortlaut bleibt; N21 und N21a kommen als eigene Regeln daneben, und beide verweisen darauf (F3).
- [[CAM-02]]: Wortlaut bleibt; seine Erklärung sagt, dass für ein Element mit einer Pose N22 gilt (F3).
- [[DRAW-61]] und [[DRAW-62]]: Wortlaut bleibt; ihre Erklärung sagt, dass `p` und die Normale mit einer Pose in der Ebene des Bilds liegen (F3).
- [[DRAW-14]] und [[DRAW-70]]: unter K2 A bleibt der Wortlaut; ihre Erklärung verweist auf N23 (F4).
- [[DRAW-55]]: bekommt ein Beispiel mit `:pose`.
- [[GPU-41]] und [[GPU-28]]: Wortlaut bleibt; N45 kommt daneben, mit einem Beispiel (F10).
- [[CAM-06]]: Die Erklärung verweist auf `cross` (N1), das dieselben Bits gibt; der Code des Modells nimmt dieselbe Hilfe.
- [[NR-101]], [[NR-102]] und [[NR-103]] werden mit dem Merge beantwortet (`status: answered`), mit Verweis auf ADR-0105.
- Neu: die Seite `product/SZ-17.md` und das Programm `brainstorming/korpus/neu/SZ-17-gemaelde-im-raum.fuga` (der Anhang), beide mit dem Merge (F11).
- `docs/index.md`: die Kapitel 79-poses und 81-animation in der Folge des Lesens.

Jede dieser Änderungen nennt der Bau einzeln in „For Johannes“.

## Neue Codes

| Code | Wann | Satz |
| --- | --- | --- |
| `E-ANIMATION-01` | eine Animation, deren Schlüssel kein Record mit `t` vom Typ `Duration` ist, und `Anim` ohne Schlüssel | N26 |

Das Präfix `E-LAGE` habe ich im Issue reserviert und brauche es nicht: Falsche Argumente sind `E-TYP-09` wie überall. Es geht zurück.

## Antworten auf die drei offenen Fragen

- [[NR-101]]: in der Sache Antwort 1, mit einem Baum statt einer Liste in topologischer Reihenfolge, entschieden hier, wie Antwort 4 vorschlägt (F1 A): Die Bibliothek bringt `Pose` und `compose`, den Baum schreibt das Programm.
- [[NR-102]]: Antwort 1, in diesem Paket statt in Teil 2: `cross` mit den Bits von [[CAM-06]], `Quat` mit `turn`, Produkt (in `compose`) und Drehung eines Vektors (in `place`). Die Drehungen entscheidet das Paket, bevor über geometrische Algebra entschieden ist (F2).
- [[NR-103]]: die Antworten 2 und 3 zusammen (F9 A); Antwort 1 bleibt für Geräte und Ausgänge.

## Nicht in diesem Paket

| Was | Wohin | Warum |
| --- | --- | --- |
| `sin`, `cos` mit festen Bits; Bogenmaß oder Grad | Bibliothek Teil 2 (ADR-0107), [[NR-77]] | `turn` nimmt ihre Bits und ihre Einheit (P3) |
| `points`, `length-of`: die Punkte und die Länge einer Kurve; die Eckpunkte einer Kurve | Bibliothek Teil 2 | [[ADR-0094]], Folgen; SZ-17 braucht `points` (F5), K1 B bräuchte die Eckpunkte |
| `noise2`, `smoothstep`, `rotate` einer `Vec2` | Bibliothek Teil 2 | SZ-17 zittert mit `noise2` |
| Was der Stift ohne `:fit` liefert; eine Zeit je Punkt und `:until` | Geräte und Ausgänge | Z5 von [[ADR-0094]]; F9 B |
| `Pose` in `LedWall` (28-ledraum) | Geräte und Ausgänge | Z9 |
| Was `Venue`, `Output`, `Pen`, `Cues`, `Bindings`, `Go`, `Panic` und ein Sprung zu einem Cue tun | Geräte und Ausgänge, ein Paket Show | SZ-17 nimmt sie wie SZ-16 (F11, Z1) |
| `camera-ray`, `orbit-camera` | Bibliothek Teil 2 oder ein Paket Szenen ([[ADR-0094]], Folgen) | `project` rechnet seinen Strahl selbst (N15); kommt `camera-ray`, ist es derselbe |
| Striche, die sich über Gelenke biegen (eine Marionette mit Haut), `:transform` | wenn ein Programm es braucht | je Eckpunkt mehrere Posen; heute hat jeder Strich eine (F3 C) |
| Größe je Achse | wenn ein Programm sie braucht | F2 |
| Zwischen zwei `Quat` mischen (slerp) | wenn ein Programm es braucht | P20: Drehungen animiert man über Winkel |
| `(anim xs :after :loop)`, die Spanne einer Animation | nach K3, wenn eine Show es braucht | F7 |
| Timelines mit Spuren und Schlüsseln (SZ-11, `Track`, `Key`, `:ease`) | ein Paket Timeline | dort sind Spuren Deklarationen; eine Spur kann später eine `Anim` tragen |
| Bibliotheken für Gruppen und Skelette | später, in Fuga geschrieben | F1 |
| Geometrische Algebra | Gruppe NJ | `marionette-ga.md`, Abschnitt 3 |
| Der Treffertest (auf ein Gemälde zeigen) | mit dem Szenario, das ihn braucht | wie bei [[ADR-0094]] |
| [[NR-01]] bis [[NR-06]] | Zeichnen und Raster (PR 337) | Thread „Fragen zu Zeichnen und Rastern vorbereiten“ |

## Überschneidungen mit offenen Pull Requests

- **Zeichnen und Raster (PR 337, ADR-0104).** Beide bringen Regeln in 77-draw; wer zuerst gebaut wird, nimmt die nächsten Nummern, der zweite nummeriert neu. Dieses Paket wird nach PR 337 gebaut.
- **Bibliothek Teil 2 (ADR-0107, noch ohne Pull Request).** Bringt Kapitel 78-math mit `sin` und `cos`; weil das Modell die Kapitel nach ihrem Namen lädt, liegt `turn` in 79 dahinter, die Animation in 81. Dort bleiben `rotate`, `rotate-uv`, `smoothstep`, `step`, `noise2` und die Namen der Kurven fürs Ease; hier `cross` und die Quaternionen.
- **Beispiele in 76-camera und 77-draw (PR 339).** Ändert Beispiele der Kapitel, in die N21 bis N23 kommen und deren Erklärungen der Bau ergänzt ([[CAM-02]], [[CAM-06]], [[DRAW-61]]); der Bau nimmt `main` einmal, wenn sie dort sind.
- **Kern-Rest (PR 343, ADR-0106).** Kein Satz der beiden berührt den anderen.
- Der Bau nimmt `main` einmal, kurz vor seinem Merge, und prüft die Ids dann noch einmal.

## Belege

- Korpus: `grep` über `korpus/`, `korpus/neu/` und die Beispiele unter `docs/spec/` nach `pose`, `Pose`, `Quat`, `cross`, `turn`, `place`, `compose`, `invert`, `project`, `Hit`, `anim`, `Timeline` und `Key`: `Pose` nur in 28-ledraum (unter `LedWall`); ein Feld `pose` nur in 22-pga (`Motor`, ohne `draw-strokes`); `Quat` und `cross` nur in `marionette-ga/41b` (außerhalb des Korpus); ein `defop project` in `17-rauch` (beide Fassungen); Schlüssel mit `:ease` in SZ-05, SZ-10, SZ-11 und 29 als Teil von `Timeline`.
- Das Szenario: `python model/spec.py run` am Anhang, an a08912d, in 5 s; kein Befund, die Halte wie unter „Was das Modell heute sagt“. Ein erster Entwurf mit `:init (stored gemalt)` am Ausgang bekam `E-FREI-01` ([[PORT-22]]); der Ausgang beginnt darum leer.
- Die Zahlen unter F2, F5, F6, F7, F8 und in den Beispielen hat ein Skript gerechnet, das N1, N7 bis N12, N15 bis N18, N29 bis N34 und N37 bis N43 umsetzt, in binary32 mit den Hilfen `single`, `f_add`, `f_mul`, `v_cross` und `v_dot` aus [[76-camera]]; die Bilder unter F3 und F4 hat das Modell an schon gelegten Strichen gerechnet. Die frische Durchsicht hat sie mit eigenen Skripten nachgerechnet und denselben Wert gefunden, außer am Boden unter F5, wo der Weg der Rechnung fehlte; dafür steht jetzt N15a.
- Ids geprüft am 22.12.2026 an `main` a08912d und an den Zweigen der offenen Pull Requests: ADR-0105, die Kapitel 79 und 81, die Präfixe `POSE` und `ANIM`, `E-ANIMATION-01` und SZ-17 sind frei. Abgestimmt mit den Threads von Zeichnen und Raster (ADR-0104, NR-104 bis NR-109) und Bibliothek Teil 2 (ADR-0107, NR-120 bis NR-129, Kapitel 78, 82, 83). NR-110 bis NR-119 bleiben für den Bau reserviert und gehen zurück, wenn er keine braucht.

## Was danach passiert

Eine frische Durchsicht hat jeden Punkt gegen den entschiedenen Text gehalten, bevor eine Karte kam; was sie fand, steht schon hier, und der Pull Request nennt jeden Einwand mit dem, was daraus wurde. Die Karten warten, bis du sagst, dass du bereit bist, eine nach der anderen, in der Folge K1, K2, K3. Gebaut wird erst, wenn du den Bau freigibst, nach PR 337; der Bau nimmt `main` einmal, bekommt eine Durchsicht und wartet auf „merge PR <n>“. Die Entscheidung wird ADR-0105.

## Anhang: das Programm von SZ-17

Unter den Empfehlungen geschrieben, von der Bühne her, vor den Karten. Die Zeilennummern oben zählen in diesem Block.

```fuga
(module szenario.gemaelde-im-raum)   ; Szenario SZ-17: Gemälde im Raum (Entwurf im Paket „Gemälde und Animation“)
(use core input stage show time)

;; ---------- Daten ----------
;; Ein Punkt eines Strichs, in der Ebene seines Bilds; Farbe und Dicke gehen mit (DRAW-14, DRAW-80).
(defrecord Punkt (pos Vec2) (color Color) (width Float))
;; Ein Strich und wann er entstand, gezählt ab dem Cue, der seine oberste Gruppe zeigte.
(defrecord Strich (id StrokeId) (curve (Curve Punkt)) (color Color) (width Float) (born Duration))
;; Ein Bild: Striche in der Ebene z = 0 seiner Pose.
(defrecord Bild (name String) (pose Pose) (striche (List Strich)))
;; Eine Gruppe: ihre Pose in der Gruppe darüber, ihre Bilder und ihre Gruppen.
(defrecord Gruppe (name String) (pose Pose) (bilder (List Bild)) (gruppen (List Gruppe)))
;; Was gezeichnet wird: ein Strich mit seiner Pose in der Welt und wie weit er schon zu sehen ist.
(defrecord Platziert (id StrokeId) (curve (Curve Punkt)) (color Color) (width Float) (pose Pose) (zeigt Float))
;; Wo das Bild liegt, in das Julia malt, und wie lange seine oberste Gruppe schon zu sehen ist.
(defrecord Ort (pose Pose) (auf Duration))

;; Schlüssel der Animationen
(defrecord Schwung (t Duration) (winkel Float))          ; Wind: Neigung des Walds, am Fader aufgenommen
(defrecord Flug    (t Duration) (pos Vec3))               ; Vogel: sein Weg, am XY-Pad aufgenommen
(defrecord Fahrt   (t Duration) (eye Vec3) (target Vec3)) ; Kamera: von Hand gesetzt
(defrecord Wuchs   (t Duration) (scale Float))            ; Mond: von Hand gesetzt

;; Wann ein Cue etwas angestoßen hat und wann „Ruhe“ es angehalten hat.
(defrecord Start (name String) (at ShowTime) (halt (Option ShowTime)))
(defrecord Ziel  (gruppe String) (bild String))
(defenum Befehl (Los (name String)) (Stopp (name String)) (Male (gruppe String) (bild String)) (Ruhe))
(defenum Aufnahme (Nimm (spur String)) (Ende))

;; ---------- Ort und Geräte ----------
(Venue Theater
  (Output julia :display "Huion"     :role :performer)
  (Output wall  :display "Projektor"))

(Pen huion :api :windows-ink)    ; ohne :fit: die Punkte kommen roh; erst projizieren, dann fitten

(Control farbe   :default (rgb 1.0 1.0 1.0) :owner :painter)
(Control schwung :default 0.0  :range [-0.3 0.3])         ; Fader: Neigung im Wind, im Bogenmaß
(Control flug-x  :default -3.0 :range [-4.0 4.0])         ; XY-Pad: wohin der Vogel fliegt
(Control flug-y  :default 1.5  :range [0.0 3.0])
(Control zittern :default 0.0  :range [0.0 1.0] :slew 0.2)

;; ---------- Die Bühne, wie Johannes sie aufstellt; Julia malt hinein ----------
(defop leer [] -> (List Strich) (list Strich))
(defop keine [] -> (List Gruppe) (list Gruppe))

(defop aufbau [] -> (List Gruppe)
  (list
    (Gruppe :name "wald" :pose (pose :pos (vec3 0.0 -1.0 -2.0))
            :bilder (list (Bild :name "baum-links"  :pose (pose :pos (vec3 -1.5 0.0 0.0)  :rot (turn (vec3 0.0 1.0 0.0) 0.4))  :striche (leer))
                          (Bild :name "baum-rechts" :pose (pose :pos (vec3 1.5 0.0 -1.0)  :rot (turn (vec3 0.0 1.0 0.0) -0.4)) :striche (leer)))
            :gruppen (list (Gruppe :name "gras" :pose (pose :rot (turn (vec3 1.0 0.0 0.0) -1.5707964))   ; flach am Boden
                                   :bilder (list (Bild :name "gras" :pose (pose) :striche (leer)))
                                   :gruppen (keine))))
    (Gruppe :name "himmel" :pose (pose :pos (vec3 0.0 2.0 -6.0) :scale 2.0)
            :bilder (list (Bild :name "sterne" :pose (pose) :striche (leer)))
            :gruppen (list (Gruppe :name "mond" :pose (pose :pos (vec3 1.0 0.5 0.1))
                                   :bilder (list (Bild :name "mond" :pose (pose) :striche (leer)))
                                   :gruppen (keine))))
    (Gruppe :name "vogel" :pose (pose :pos (vec3 0.0 0.0 -1.0) :scale 0.5)
            :bilder (list (Bild :name "vogel" :pose (pose) :striche (leer)))
            :gruppen (keine))))

(Stored gemalt    :type (List Gruppe)  :else (aufbau))
(Stored wind-anim :type (Anim Schwung) :else (anim (list Schwung)))
(Stored flug-anim :type (Anim Flug)    :else (anim (list Flug)))

;; ---------- Von Hand gesetzte Animationen: Anker, Griff, Griff, Anker; die Griffe auf den Dritteln ----------
(defop fahrt [] -> (Anim Fahrt)
  (anim (list (Fahrt :t (seconds 0)  :eye (vec3 0.0 1.0 8.0)  :target (vec3 0.0 1.0 0.0))
              (Fahrt :t (seconds 4)  :eye (vec3 4.0 1.5 7.0)  :target (vec3 0.0 1.0 0.0))
              (Fahrt :t (seconds 8)  :eye (vec3 7.0 2.0 3.0)  :target (vec3 0.0 0.5 -1.0))
              (Fahrt :t (seconds 12) :eye (vec3 7.0 1.5 -2.0) :target (vec3 0.0 0.0 -2.0)))))

(defop wuchs [] -> (Anim Wuchs)
  (anim (list (Wuchs :t (seconds 0) :scale 1.0)
              (Wuchs :t (seconds 1) :scale 1.0)      ; Griffe gleich den Ankern: langsam an, langsam aus
              (Wuchs :t (seconds 2) :scale 2.0)
              (Wuchs :t (seconds 3) :scale 2.0))))

;; ---------- Was zu einer Zeit gilt: nur Kurven, Startzeiten und Gespeichertes ----------
(defop seit [(starts (List Start)) (name String) (t ShowTime)] -> (Option Duration)
  (match (find-last starts (fn [s] (= s.name name)))
    ((Some s) (match s.halt
                ((Some h) (Some (- h s.at)))
                (_ (Some (- t s.at)))))
    (_ (None))))

(defop ab [(starts (List Start)) (name String) (t ShowTime)] -> Duration
  (or-else (seit starts name t) (seconds 0)))

(defop bewegt [(name String)] -> Bool
  (or (= name "wind") (= name "flug") (= name "fahrt") (= name "wachsen")))

(defop halte [(s Start) (t ShowTime)] -> Start
  (match s.halt
    ((Some h) s)
    (_ (if (bewegt s.name) (with s :halt (Some t)) s))))

(defop kamera-bei [(starts (List Start)) (t ShowTime)] -> Camera
  (let [k (or-else (anim-at (fahrt) (ab starts "fahrt" t))
                   (Fahrt :t (seconds 0) :eye (vec3 0.0 1.0 8.0) :target (vec3 0.0 1.0 0.0)))]
    (camera :eye k.eye :target k.target :up (vec3 0.0 1.0 0.0) :fov 40.0)))

(defop bewegung [(name String) (starts (List Start)) (t ShowTime)] -> Pose
  (if (= name "wald")
    (match (anim-at (stored wind-anim) (ab starts "wind" t))
      ((Some k) (pose :rot (turn (vec3 0.0 0.0 1.0) k.winkel)))
      (_ (pose)))
    (if (= name "vogel")
      (match (anim-at (stored flug-anim) (ab starts "flug" t))
        ((Some k) (pose :pos k.pos))
        (_ (pose)))
      (if (= name "mond")
        (match (anim-at (wuchs) (ab starts "wachsen" t))
          ((Some k) (pose :scale k.scale))
          (_ (pose)))
        (pose)))))

;; Die Pose einer Gruppe in der Welt: oben, dann ihre eigene, dann ihre Bewegung.
(defop pose-der-gruppe [(oben Pose) (g Gruppe) (starts (List Start)) (t ShowTime)] -> Pose
  (compose oben (compose g.pose (bewegung g.name starts t))))

;; Alle Striche einer Gruppe mit ihren Posen in der Welt; auf ist, wie lange die oberste Gruppe zu sehen ist.
(defop platziere [(oben Pose) (g Gruppe) (starts (List Start)) (t ShowTime) (auf Duration)] -> (List Platziert)
  (let [hier (pose-der-gruppe oben g starts t)]
    (flatten
      (append
        (for-each [b g.bilder]
          (for-each [s b.striche]
            (Platziert :id s.id :curve s.curve :color s.color :width s.width
                       :pose (compose hier b.pose)
                       :zeigt (/ (seconds (- auf s.born)) 0.4))))
        (for-each [k g.gruppen] (platziere hier k starts t auf))))))

;; Die Pose des Bilds, in das Julia gerade malt, in der Welt.
(defop pose-des-bilds [(oben Pose) (g Gruppe) (ziel Ziel) (starts (List Start)) (t ShowTime)] -> (Option Pose)
  (let [hier (pose-der-gruppe oben g starts t)]
    (if (= g.name ziel.gruppe)
      (match (find g.bilder (fn [b] (= b.name ziel.bild)))
        ((Some b) (Some (compose hier b.pose)))
        (_ (None)))
      (fold (None) g.gruppen
            (fn [acc k] (match acc ((Some x) acc) (_ (pose-des-bilds hier k ziel starts t))))))))

;; Dazu, wie lange die oberste Gruppe des Bilds schon zu sehen ist: die eine Uhr für born und zeigt.
(defop ort-des-bilds [(szene (List Gruppe)) (ziel Ziel) (starts (List Start)) (t ShowTime)] -> (Option Ort)
  (fold (None) szene
        (fn [acc g]
          (match acc
            ((Some x) acc)
            (_ (match (pose-des-bilds (pose) g ziel starts t)
                 ((Some e) (Some (Ort :pose e :auf (ab starts g.name t))))
                 (_ (None))))))))

;; Ein neuer Strich kommt in das Bild ziel.bild der Gruppe ziel.gruppe, wo immer sie im Baum steht.
(defop male-in [(g Gruppe) (ziel Ziel) (s Strich)] -> Gruppe
  (with g
    :bilder  (if (= g.name ziel.gruppe)
               (update-where g.bilder (fn [b] (= b.name ziel.bild))
                             (fn [b] (with b :striche (append b.striche (list s)))))
               g.bilder)
    :gruppen (for-each [k g.gruppen] (male-in k ziel s))))

;; Ein Stück vom Stift: jeden Punkt in die Ebene des Bilds projizieren, dann fitten (Johannes, 19.12.).
(defop male [(szene (List Gruppe)) (ziel Ziel) (starts (List Start)) (t ShowTime) (s PenStroke)] -> (List Gruppe)
  (match (ort-des-bilds szene ziel starts t)
    ((Some o)
     (let [kam    (kamera-bei starts t)
           punkte (fold (list Punkt) (points s.curve)
                    (fn [acc p]
                      (match (project p.pos o.pose :camera kam)
                        ((Some h) (append acc (list (Punkt :pos h.pos :color (control farbe)
                                                           :width (* p.pressure h.scale)))))
                        (_ acc))))
           strich (Strich :id s.id :curve (fit-curve punkte :tolerance 0.005)
                          :color (rgb 1.0 1.0 1.0) :width s.width :born o.auf)]
       (for-each [g szene] (male-in g ziel strich))))
    (_ szene)))

;; ---------- Bühne: Cues, Stift, die gemalte Szene ----------
(defisland buehne :tick 120
  :in  [(pen (Events PenEvent) :from huion)
        (cmd (Events Befehl))]
  :out [(starts (List Start) :init (list Start))
        (szene (List Gruppe) :init (list Gruppe))]
  (let [starts (fold (prev starts (list Start)) cmd
                 (fn [acc c]
                   (match c
                     ((Los name)   (append acc (list (Start :name name :at now :halt (None)))))
                     ((Stopp name) (remove-where acc (fn [s] (= s.name name))))
                     ((Ruhe)       (for-each [s acc] (halte s now)))
                     (_ acc))))
        ziel   (fold (prev ziel (Ziel :gruppe "wald" :bild "baum-links")) cmd
                 (fn [z c] (match c ((Male g b) (Ziel :gruppe g :bild b)) (_ z))))
        szene  (fold (prev szene (stored gemalt)) pen
                 (fn [sz e] (match e ((Committed s) (male sz ziel starts now s)) (_ sz))))]
    (when (< 0 (count pen)) (Save gemalt szene))
    (send starts -> starts)
    (send szene -> szene)))

;; ---------- Probe: Bewegung am Fader und am Pad aufnehmen, fitten, speichern ----------
(defisland probe :tick 60
  :in  [(rec (Events Aufnahme))]
  (let [spur   (fold (prev spur "") rec (fn [_ a] (match a ((Nimm n) n) ((Ende) ""))))
        vorher (prev spur "")
        beginn (if (= spur vorher) (prev beginn now) now)
        dt     (- now beginn)
        wind   (if (= spur "wind")
                 (append (if (= vorher "wind") (prev wind (list Schwung)) (list Schwung))
                         (list (Schwung :t dt :winkel (control schwung))))
                 (prev wind (list Schwung)))
        flug   (if (= spur "flug")
                 (append (if (= vorher "flug") (prev flug (list Flug)) (list Flug))
                         (list (Flug :t dt :pos (vec3 (control flug-x) (control flug-y) -1.0))))
                 (prev flug (list Flug)))]
    (when (and (= vorher "wind") (not (= spur "wind"))) (Save wind-anim (fit-anim wind :tolerance 0.01)))
    (when (and (= vorher "flug") (not (= spur "flug"))) (Save flug-anim (fit-anim flug :tolerance 0.05)))))

;; ---------- Bild: implizite Island main ----------
(let [starts  (port buehne starts)
      szene   (port buehne szene)
      kam     (kamera-bei starts now)
      striche (flatten (for-each [g szene]
                         (match (seit starts g.name now)
                           ((Some auf) (platziere (pose) g starts now auf))
                           (_ (list Platziert)))))
      bild    (draw-strokes striche :camera kam :depth true
                :grow   (fn [s] s.zeigt)
                :offset (fn [s p u] (* 0.01 (control zittern) (noise2 (+ (* p 4.0) (seconds now))))))]
  (output wall  bild.color)
  (output julia (over bild.color (pen-overlay huion))))

;; ---------- Show ----------
(Cues Probe
  (Cue 1 "Linker Baum"    :then [(Send buehne cmd (Los "wald")) (Send buehne cmd (Male "wald" "baum-links"))])
  (Cue 2 "Rechter Baum"   :then [(Send buehne cmd (Male "wald" "baum-rechts"))])
  (Cue 3 "Gras malen"     :then [(Send buehne cmd (Los "fahrt")) (Send buehne cmd (Male "gras" "gras"))])
  (Cue 4 "Sterne malen"   :then [(Send buehne cmd (Stopp "fahrt")) (Send buehne cmd (Los "himmel"))
                                 (Send buehne cmd (Male "himmel" "sterne"))])
  (Cue 5 "Mond malen"     :then [(Send buehne cmd (Male "mond" "mond"))])
  (Cue 6 "Wind aufnehmen" :then [(Send probe rec (Nimm "wind"))])
  (Cue 7 "Flug aufnehmen" :then [(Send probe rec (Nimm "flug"))])
  (Cue 8 "Aufnahme Ende"  :then [(Send probe rec (Ende))]))

(Cues Show
  (Cue 1 "Wald"     :then [(Send buehne cmd (Los "wald"))])
  (Cue 2 "Wind"     :then [(Send buehne cmd (Los "wind"))])
  (Cue 3 "Vogel"    :then [(Send buehne cmd (Los "vogel")) (Send buehne cmd (Los "flug"))
                           (Send buehne cmd (Male "vogel" "vogel"))])
  (Cue 4 "Mond"     :then [(Send buehne cmd (Los "himmel"))])
  (Cue 5 "Fahrt"    :then [(Send buehne cmd (Los "fahrt")) (Send buehne cmd (Male "gras" "gras"))])
  (Cue 6 "Vollmond" :then [(Send buehne cmd (Los "wachsen"))])
  (Cue 7 "Ruhe"     :then [(Send buehne cmd (Ruhe))]))

(Bindings Pult
  (Bind (midi-cc 1)   schwung)
  (Bind (midi-cc 2)   zittern)
  (Bind (key :space)  (Go Show))
  (Bind (key :escape) (Panic)))
```
