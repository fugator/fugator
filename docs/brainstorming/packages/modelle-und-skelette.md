# Modelle und Skelette: Fragen zum Entscheiden

Paket Modelle, [Issue #1252](https://github.com/fugator/fugator/issues/1252). Stand vor der ersten Karte: 29.12.2026, geprüft an `main` bei 789c3294d. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Eine Figur kommt aus einer Datei, mit ihren Gelenken, ihren Bewegungen und ihrer Haut. Du nennst die Datei und liest sie:

   ```fuga
   (Model puppe :file "puppe.fbx")
   (let [m (model puppe)] (count m.joints))
   ```

2. Neu in der Sprache ist nur diese eine Quelle und woraus ihr Wert besteht. Alles, was die Figur bewegt und zeichnet, ist gewöhnliches Fuga und kommt als offene Datei mit: außen wenige Griffe, innen lesbar und änderbar.
3. Ein Punkt bekommt eine Karte: wie groß eine Figur auf der Bühne steht (K1). Ich empfehle A, in Metern.
4. Ohne Karte entscheidet dein Merge zwei Wurzeln und neun kleine Fragen. 39 kurze Sätze kommen neu dazu; an entschiedenen Regeln ändert sich keine.

## Worum es geht

**Anlass.** Johannes, 29.12.2026, 22:30:27 UTC: „Import ... Model ... Fbx ... USD .. Skeletons ... Ach ja unser Marionetten Show“. Um 22:42:16 UTC auf die Frage „Welche 3D-Dateien soll Fugator direkt laden, mit Skelett und Animation?“: „FBX und glTF, USD über Blender“. Um 22:43:42 UTC im Projekt-Chat: „Am Ende geht es darum ... möglichst einfach ... komplexe Dinge tun zu können ... Man könnte es auch so formulieren ... die wichtigen Steuerkanäle zu finden“.

**Maßstab.** Die gemalte Marionette (`docs/brainstorming/marionette-ga.md`). Dort steht unter den Lücken: „Skelett und Hierarchie von Transformationen: N25.5 nennt sie „vermutlich nötig“, das Szenario braucht sie.“

**Umfang.** Was in einer Modelldatei steht und was davon im Programm ankommt: Gelenke, Bewegungen, Netze mit Haut, Farben und Bilder.

**Grenze.**

| Was | Wohin |
| --- | --- |
| Lesen von `.fbx`, `.glb` und `.gltf` in der Engine und die fremde Crate für FBX | ein Issue der Art `engine`; die Crate braucht nach ADR-0059 Satz 2 eine eigene Entscheidung (ADR-0201, noch nicht geschrieben). Johannes hat sie auf der Karte vom 29.12. gesehen: „Dafür kommt eine fremde Bibliothek dazu, ufbx mit erlaubter Lizenz.“ |
| Ruhelage, Bewegung, Biegen, Ziehen an einem Faden, Zeichnen | der offene Baustein `figure` neben den Effekten aus Issue #1251; keine Regel |
| Schwerkraft, Pendeln, Stoßen | Paket über Physik; hier folgt die Figur nur, wohin man sie zieht |
| Formen, die ineinander übergehen (Blendshapes, etwa für ein Gesicht) | später. `Corner` und `Motion` haben dafür noch kein Feld |
| Lichter, Kameras und Materialien der Datei | bleiben draußen, bis auf Farbe und Bild je Teil. Kamera und Licht macht das Programm |
| USD | über Blender als glTF, wie gewählt |

**Womit ich gerechnet habe.** Mit den Regeln von `main` und, wo ein Eckpunkt in `:vertex` seine Gelenke liest, mit dem Zweig zu #989 (INCR-43, noch nicht auf `main`). Was unten mit „in der Probe“ steht, lief mit einem Skelett aus einem `File`. Die Ergebnisse der Beispiele sind von Hand aus den Sätzen gerechnet, denn die Quelle gibt es noch nicht.

**Das Drehbuch.** Das Modell öffnet keine Datei (ADR-0133, T1). Was in einer steht, sagt eine Zeile, wie bei den anderen Quellen:

`;; @ 0 puppe (Model :joints [(Joint :name "arm" :parent -1 :rest (pose) :bind (pose))])`

Ein Feld, das fehlt, ist eine leere Liste. Hinter `:images` stehen Bilder wie `(Image :size 2 1)`; das k-te, von 0 an, ist ein Grau vom Wert k, wie bei `Images`.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Karte | Programm von der Bühne | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| F1 Wie groß steht eine Figur? | **K1** | die gemalte Marionette | A: Sie steht so groß da wie in Wirklichkeit, 1.8 für einen Menschen. B: Aus der einen Datei ist sie 100-mal zu groß, aus der anderen passt sie. C: Jede Figur ist gleich hoch, auch die Maus | keiner; CAM-08 sagt, wie viel man ohne Kamera sieht |
| W1 Offene Daten oder ein fertiger Zeichen-Operator | keine | die gemalte Marionette | Unter beiden steht dieselbe Figur da, und beim Schreiben ruft man unter beiden einen Operator auf, `show` oder `draw-model`. Der Unterschied ist, ob man ihn öffnen kann | ADR-0111, ADR-0133 |
| W2 Eine eigene Art oder `File` mit `:type Model` | keine | dieselbe | Beides läuft gleich; B schreibt zwei Angaben mehr. ADR-0133 W2 hat die Arten für Bild, Film und Ton ebenso ohne Karte entschieden | FILE-41, FILE-48, FILE-50 |
| P1 bis P9 | keine | | kleine Fragen | jeweils genannt |

## Frage mit Karte

### F1 Wie groß steht eine Figur? (K1)

**Warum es offen ist.** Kein Text sagt, was eine Einheit der Welt ist. CAM-08 sagt nur, was man ohne `:camera` sieht: „mit (0, 1, 0) als `up`, k = 1/4“ aus einem Abstand von 8, das sind 8 · 1/4 = 2 Einheiten in der Höhe, von −1 bis 1. Eine FBX-Datei rechnet meist in Zentimetern und sagt das auch, eine glTF-Datei immer in Metern.

**Antworten.**

- **A (Empfehlung) In Metern.** Eins in Fuga ist ein Meter der Datei. Ein Mensch von 1,80 m ist 1.8 hoch. Er passt damit ganz in ein Bild, das 2 hoch ist; steht er mit den Füßen bei 0, muss die Kamera auf seine Mitte blicken, denn ohne `:camera` ist die Mitte des Bildes bei 0.
- **B Die Zahlen der Datei.** Aus FBX ist derselbe Mensch 180 hoch, aus glTF 1.8.
- **C Immer gleich hoch.** Jede Figur ist in der Ruhelage 1 hoch und steht mit den Füßen bei 0.

**An der Marionette.** `puppe.fbx` ist 1,80 m hoch und in Zentimetern gezeichnet. Das Kreuz hängt bei 2.2, und die Kamera sieht aus 5 Einheiten Abstand 2,6 in der Höhe:

```fuga
(use figure :only [rest world show])
(Model puppe :file "puppe.fbx")
(defrecord Strich (curve (Curve Vec3)) (width Float) (color Color))
(let [m     (model puppe)
      blick (camera :eye (vec3 0.0 1.1 5.0) :target (vec3 0.0 1.1 0.0) :up (vec3 0.0 1.0 0.0) :fov 29.1)
      holz  (Strich :curve (curve [(vec3 -0.6 2.2 0.0) (vec3 -0.2 2.2 0.0) (vec3 0.2 2.2 0.0) (vec3 0.6 2.2 0.0)])
                    :width 0.03 :color (rgb 0.6 0.4 0.2))]
  (draw-strokes [holz] :camera blick :into (show m (world m (rest m) (pose)) blick)))
```

| | Puppe | Kreuz bei 2.2 | dieselbe Puppe später als glTF | eine Maus, 8 cm |
| --- | --- | --- | --- | --- |
| A | 1.8 hoch, ganz im Bild, das Kreuz auch | 40 cm über dem Kopf | gleich groß | 0.08, so klein wie eine Maus daneben |
| B | 180 hoch, man sieht ein Stück Fuß oder steckt darin | steckt im Fuß | 100-mal kleiner als vorher | 0.08 |
| C | 1 hoch, klein im Bild | mehr als eine Figur über dem Kopf | gleich groß | so hoch wie die Puppe |

**Grund für A.** Das Rig der Marionette im Korpus rechnet schon so: `korpus/41-marionette-rig.fuga` nimmt −9.81 als Schwerkraft, also Meter. Zwei Figuren passen zueinander, ein Export mehr ändert nichts, und mit gemessener Bühne stimmen Projektor und Figur von selbst überein. Wer eine Figur größer will, stellt sie mit `:scale` an ihre Lage.

**Gegenposition.** C spart bei der ersten Figur jede Zahl. Dafür schrumpft die Figur, sobald jemand ihr einen Hut aufsetzt. Der Baustein kann C als Griff anbieten. Eine Datei, die ihre Einheit falsch nennt, steht unter A falsch groß da; auch dann hilft `:scale`.

**Sätze:** N33; unter B „Eins im Raum des Modells ist eins der Datei.“; unter C „In der Ruhelage reicht ein Modell von y = 0 bis y = 1.“ N34 und N35 gelten unter jeder Antwort.

## Wurzeln ohne Karte

### W1 Offene Daten oder ein fertiger Zeichen-Operator

**A (Empfehlung) Offene Daten.** Die Quelle gibt einen Record aus Listen. Zeichnen, Bewegen und Ziehen sind `defop` in Fuga.

**B Ein eingebauter Operator** `(draw-model puppe :motion "Gehen" :time t)`.

**Grund für A.** Es ist in Fuga schon alles da: `compose` und `fold` für die Kette der Gelenke, `draw` mit `:vertex` für die Haut, `:depth true` mit `:into` für mehrere Teile, `draw-strokes` mit `pose` für gemalte Striche. In der Probe ist der ganze Baustein keine 90 Zeilen lang, und niemand muss warten, bis ein fertiger Operator kann, was die Show braucht: Die gemalte Marionette zeichnet gar kein Netz, sie braucht nur die Gelenke. Es folgt auch dem Leitgedanken: außen die Griffe, innen offen. Die Operatoren über ganze Bilder, die ADR-0111 aus der Bibliothek gelassen hat, kommen ebenso als offene Dateien (Issue #1251).

**Gegenposition.** B könnte auf der Karte schneller sein, solange die Engine `:vertex` über einem großen Netz langsam rechnet. Das ist Arbeit an der Engine und kein Grund für ein zweites Zeichnen in der Sprache.

So sieht die Marionette damit aus. `figure` ist der offene Baustein, sein Kern steht unter „Belege“:

```fuga
(use figure :only [rest pull world bone])
(Model puppe :file "puppe.fbx")
(let [m    (model puppe)
      hand (pull (rest m) m "Hand.L" (vec3 0.5 1.4 0.1) (vec3 0.0 -1.0 0.0))
      w    (world m hand (pose))]
  (place (bone m w "Hand.L") (vec3 0.0 0.0 0.0)))
```

### W2 Eine eigene Art oder `File` mit `:type Model`

**A (Empfehlung) Eine eigene Art `Model`**, gelesen mit `(model x)`, wie `Image` mit `texture` und `Sound` mit `audio`.

**B** `(File puppe :file "puppe.fbx" :type Model :else …)`. Es bräuchte ein geschriebenes `:else` (FILE-42: „Fehlt an einem `File` `:type` oder `:else`, meldet der Prüfer `E-FORM-03`.“), Ausnahmen in FILE-48, dessen Typen weder ein Bild noch ein Netz kennen, und in FILE-50, das nur `.json` und `.csv` liest.

**Grund für A.** B ändert zwei entschiedene Regeln, FILE-48 und FILE-50, und ist beim Schreiben länger. Dass Art und Typ gleich heißen, ist nicht neu: `Camera` ist ein Gerät und nach CAM-03 ein Typ.

**Folge.** `(Model puppe :file "…")` steht auf oberster Ebene und nennt zuerst einen Namen; `(Model :joints …)` baut den Record (N12). Wer selbst einen Record `Part`, `Motion`, `Joint` oder `Corner` hat, behält ihn: Er verdeckt in seinem Modul den der Bibliothek (MOD-30). Wer einen Record `Model` hat, schreibt die Quelle in diesem Modul mit Vorsatz, `(use media :as m)` und `(m/Model puppe …)`, wie heute bei `Image`.

## Kleine Fragen

**P1 Was gilt, wenn die Datei fehlt?** Empfehlung: ein Modell ohne Gelenke, Teile und Bewegungen. Es zeichnet nichts, und alles andere läuft weiter, wie bei einem Bild (FILE-24: „ohne `:else` ein durchsichtiges Bild“). Ein `:else` gibt es nicht; wer eine Ersatzfigur will, fragt `(ok? puppe)`. Satz N3.

**P2 Was gilt, wenn die Datei neu geschrieben wird und sich nicht lesen lässt?** Empfehlung: Die letzte Figur bleibt stehen, wie FILE-43 es für ein `File` sagt. Für den nächsten Start hebt der Host nichts auf, wie bei Bildern (MEDIA-04), anders als bei einem `File` (FILE-47). Eine Zahl, die nicht endlich ist, macht die Datei unlesbar: Eine einzige solche Ecke risse sonst in jedem Tick ein Loch, und niemand sähe, woher. Sätze N4 bis N6.

**P3 Wie kommt eine Bewegung an?** Empfehlung: als fertige Haltungen, 60 in der Sekunde. Die Kurven in FBX und glTF sind verschieden gebaut, mit Stufen, Splines und eigenen Regeln für Drehungen; der Host rechnet sie einmal beim Laden aus, und das Programm mischt zwischen zwei Haltungen linear. Eine Bewegung von einer Minute mit 52 Gelenken sind 187 252 Lagen zu 32 Byte, 6 MB. Die Alternative wäre eine `Anim` je Gelenk; sie bräuchte Drehungen als eigene Art zu mischen. Sätze N20 bis N26.

**P4 Wie viele Gelenke zieht eine Ecke?** Empfehlung: höchstens vier, die mit den größten Gewichten. Das ist, was glTF in einem Satz seiner Attribute trägt und was die meisten Werkzeuge liefern. Sätze N31, N32.

**P5 Was ist mit einem Teil ohne Haut, etwa einem Hut oder einem starren Holzglied?** Empfehlung: Jeder Knoten der Datei ist ein Gelenk, und ein starrer Teil hängt ganz an seinem. So bewegen sich ein Roboter aus einzelnen Teilen und eine Puppe mit Haut auf demselben Weg. Sätze N13, N32.

**P6 Was ist mit einer Größe, die je Achse verschieden ist, oder einem Spiegelbild?** `Pose` hat eine Größe für alle Achsen (POSE-05: „`scale` vom Typ `Float`“). An einem Knoten, unter dem nichts mehr hängt, etwa einem in Blender gestreckten Würfel, geht das verlustfrei: Die Streckung steckt dann in den Ecken. Hängt etwas darunter, geht es nicht, denn dreht sich das Kind, schert die Datei es. Empfehlung: dort eine Größe für alle Achsen, und der Host meldet den Knoten. In der Probe hatte keine der fünf Dateien so etwas. Sätze N18, N19.

**P7 Zwei Häute an denselben Gelenken**, etwa Körper und Kleid. Jede Haut darf in ihrer Datei anders zu den Gelenken liegen. Darum steht `bind` am Teil und nicht am Gelenk. Sätze N28, N36.

**P8 In welcher Folge kommt alles?** Empfehlung: in der der Datei, ein Knoten vor seinen Unterknoten. Dann ist `(at m.motions 0)` die erste Bewegung, die Blender zeigt, und die Lage der Gelenke lässt sich in einem Durchgang rechnen. Sätze N13, N14.

**P9 Bilder, die sich wiederholen.** glTF wiederholt ein Bild außerhalb von 0 bis 1, `sample` liest ohne `:edge` den Rand (RASTER-42). Empfehlung: Das Programm schreibt `:edge :wrap`, der Baustein tut es schon. Eine Datei, die ihr Bild am Rand festhalten will, bleibt dabei ohne Wirkung. Satz N37.

## Neuer Wortlaut

### Die Quelle

> N1. `(Model x :file pfad)` ist eine Quelle, deren Wert der Inhalt einer Modelldatei ist, gelesen mit `(model x)`; dazu kennt sie `:watch` und `:preload`.
>
> N2. Endet der Pfad hinter `:file` an einem `Model` nicht auf `.fbx`, `.glb` oder `.gltf`, groß oder klein geschrieben, ist es `E-DATEI-01`.
>
> N3. Bis zum ersten gelesenen Inhalt sind alle Listen von `(model x)` leer.
>
> N4. Danach gilt der letzte Inhalt, der sich seit dem Start lesen ließ.
>
> N5. Von einem `Model` hebt der Host nichts für den nächsten Start auf.
>
> N6. Eine Modelldatei mit einer Zahl, die nicht endlich ist, lässt sich nicht lesen.
>
> N7. Nennt `model` keine Deklaration der Art `Model`, meldet der Prüfer `E-DATEI-03`.

### Die Records

> N8. Die Bibliothek hat den Record `Model` mit den Feldern `joints` vom Typ `(List Joint)`, `motions` vom Typ `(List Motion)`, `parts` vom Typ `(List Part)` und `images` vom Typ `(List (Texture Color))`.
>
> N9. Die Bibliothek hat den Record `Joint` mit den Feldern `name` vom Typ `String`, `parent` vom Typ `Int` und `rest` vom Typ `Pose`.
>
> N10. Die Bibliothek hat den Record `Motion` mit den Feldern `name` vom Typ `String`, `step` vom Typ `Duration` und `poses` vom Typ `(List (List Pose))`.
>
> N11. Die Bibliothek hat den Record `Part` mit den Feldern `mesh` vom Typ `(Mesh Corner)`, `bind` vom Typ `(List Pose)`, `color` vom Typ `Color` und `image` vom Typ `Int`, und den Record `Corner` mit den Feldern `pos` und `normal` vom Typ `Vec3`, `uv` vom Typ `Vec2`, `j0`, `j1`, `j2` und `j3` vom Typ `Int` und `w0`, `w1`, `w2` und `w3` vom Typ `Float`.
>
> N12. Ein Aufruf mit dem Namen `Model`, `Joint`, `Motion`, `Part` oder `Corner` und Feldern baut diesen Record nach Feldnamen wie einen eigenen.

### Gelenke

> N13. `joints` hat ein Gelenk je Knoten der Szene, die die Datei als Vorgabe nennt, sonst ihrer ersten, erst einen Knoten und dann seine Unterknoten, in der Folge der Datei.
>
> N14. `motions`, `images` und die Teile eines Knotens stehen in der Folge der Datei, und Teile verschiedener Knoten in der Folge der Knoten.
>
> N15. `name` ist der Name in der Datei, auch wenn er mehrmals vorkommt, und ohne einen der leere Text.
>
> N16. `parent` ist der Platz des Gelenks in `joints`, an dem dieses hängt, oder −1.
>
> N17. `rest` ist die Lage des Gelenks in seinem `parent`, ohne `parent` im Raum des Modells, so wie die Datei es ohne Bewegung hinstellt, mit einem `rot`, dessen `w` nicht unter 0 liegt.
>
> N18. Hat ein Knoten ohne Unterknoten eine Größe, die je Achse verschieden oder negativ ist und die keine Bewegung ändert, steckt sie in den Ecken seiner Teile, und sein `scale` ist 1.
>
> N19. Sonst ist `scale` die dritte Wurzel aus dem Betrag des Produkts der drei Größen.

### Bewegungen

> N20. Eine Bewegung beginnt mit ihrem ersten Schlüssel in der Datei und endet mit ihrem letzten.
>
> N21. `step` ist 1/60 s, und die n-te Haltung in `poses`, von 0 an, ist die n · `step` nach dem Anfang.
>
> N22. Die Zahl der Haltungen ist die Länge der Bewegung durch `step`, zur nächsten ganzen Zahl gerundet, plus 1.
>
> N23. Vor seinem ersten Schlüssel gilt an einem Gelenk dieser, nach seinem letzten der letzte.
>
> N24. Eine Haltung ist eine Liste mit einer `Pose` je Gelenk in der Folge von `joints`, seiner Lage in seinem `parent`.
>
> N25. Ein Gelenk, das die Bewegung nicht bewegt, hat in jeder Haltung seine Lage `rest`.
>
> N26. Die Drehung in der ersten Haltung hat mit der in `rest`, und die in jeder weiteren mit der davor, über alle vier Zahlen ein Skalarprodukt, das nicht unter 0 liegt.

### Teile

> N27. Ein Teil sind die Dreiecke des Netzes an einem Knoten, die dasselbe Material haben.
>
> N28. `bind` hat eine `Pose` je Gelenk in der Folge von `joints`; sie bringt eine Ecke des Teils in den Raum dieses Gelenks und ist `(pose)`, wo die Datei keine nennt.
>
> N29. `color` ist die Grundfarbe des Materials, ohne Material Weiß, und mit einem Bild die Farbe, mit der es malgenommen wird.
>
> N30. `image` ist der Platz des Bildes zur Grundfarbe in `images`, oder −1, wenn der Teil keines hat oder es fehlt; jedes Bild hat die Größe seiner Datei.
>
> N31. `j0` bis `j3` sind die Plätze der vier Gelenke mit den größten Gewichten über 0 an der Ecke, das größte zuerst, bei Gleichstand der kleinere Platz, und `w0` bis `w3` ihre Gewichte, geteilt durch deren Summe; was übrig bleibt, ist 0.
>
> N32. Hat eine Ecke kein Gewicht über 0, ist `j0` der Platz des Knotens, an dem ihr Teil hängt, und `w0` 1.
>
> N33. Eins im Raum des Modells ist ein Meter der Datei.
>
> N34. Im Raum des Modells zeigt y nach oben, und seine Achsen sind rechtshändig.
>
> N35. Nennt die Datei eine Richtung nach vorn, ist es z.
>
> N36. Stehen die Gelenke im Raum des Modells in den Lagen W, steht eine Ecke e ihres Teils dort an der Summe der wk · `(place (compose W[jk] bind[jk]) e.pos)` über k von 0 bis 3.
>
> N37. `(sample bild e.uv :edge :wrap)` ist die Farbe, die das Bild des Teils nach der Datei an der Ecke e hat; fehlen die Stellen in der Datei, ist `uv` (0, 0).
>
> N38. `normal` ist die Normale der Ecke im selben Raum wie `pos`, mit Länge 1; nennt die Datei keine, ist es die des Dreiecks, von dessen Vorderseite seine Ecken gegen die Uhr laufen.

### Namen

> N39. Die Namen `Model`, `model`, `Joint`, `Motion`, `Part` und `Corner` liegen in `media`.

## Beispiele

**N1, N8, N9, N12, N16.** Ein Arm mit zwei Gelenken; die Hand hängt am Arm:

```fuga
(Model puppe :file "puppe.fbx")
(let [m (model puppe)] (for-each [j m.joints] j.parent))
;; @ 0 puppe (Model :joints [(Joint :name "arm" :parent -1 :rest (pose)) (Joint :name "hand" :parent 0 :rest (pose :pos (vec3 1.0 0.0 0.0)))])
```

Ergebnis in jedem Tick: `[-1 0]`.

**N2.** `(Model puppe :file "puppe.usd")` ist `E-DATEI-01`. `"PUPPE.FBX"` geht, denn manche Programme schreiben die Endung groß; der Name selbst muss auf jedem System genau stimmen (FILE-75).

**N3, N5.** Dasselbe Programm mit `(count m.joints)` ohne Zeile im Drehbuch: `0` in jedem Tick, und `(ok? puppe)` ist falsch. Mit `;; @ 0 puppe :unreadable` ebenso, auch wenn die Datei gestern noch zu lesen war.

**N4.** Mit der Zeile oben, dann `;; @ 4 puppe :unreadable`: `(count m.joints)` bleibt `2`, `(ok? puppe)` wird falsch. Mit `;; @ 4 puppe :gone` ebenso.

**N7.** `(Image fell :file "fell.png") (model fell)` ist `E-DATEI-03`.

**N13, N14.** Ein Knoten „figur“ mit den Unterknoten „arm“ und „bein“, am Arm die „hand“: `joints` heißt figur, arm, hand, bein, und `parent` ist −1, 0, 1, 0. Hat die Hand einen Teil und das Bein einen, steht der der Hand zuerst in `parts`.

**N18, N19.** Ein Würfel, in Blender auf (2, 1, 1) gestreckt, ohne etwas darunter: Seine Ecke (1, 1, 1) kommt als (2, 1, 1) an, und `scale` ist 1. Hängt eine Kugel darunter, ist `scale` die dritte Wurzel aus 2, 1.26, und der Host meldet den Knoten.

**N20 bis N22.** Eine Bewegung mit Schlüsseln von 0,5 s bis 0,55 s ist 0,05 s lang, das sind 3 Schritte, also vier Haltungen. Eine von 0,06 s hat 3,6 Schritte, gerundet 4, also fünf; die fünfte läge bei 0,0667 s und zeigt, was am Ende gilt (N23). Eine mit einem einzigen Schlüssel hat eine. Ein Drehbuch, das der ersten vier Haltungen gibt:

```fuga
(Model puppe :file "puppe.fbx")
(let [m (model puppe)]
  (match (at m.motions 0) ((Some b) (count b.poses)) ((None) 0)))
;; @ 0 puppe (Model :motions [(Motion :name "Gehen" :step (seconds (/ 1.0 60.0)) :poses [[(pose)] [(pose)] [(pose)] [(pose)]])])
```

Ergebnis in jedem Tick: `4`.

**N26.** Eine Datei dreht ein Gelenk von (1, 0, 0, 0) nach (−0.9239, 0, 0, −0.3827). Das ist dieselbe Drehung wie (0.9239, 0, 0, 0.3827), 45° um z, und so kommt sie an: Das Skalarprodukt ist 0.9239 statt −0.9239, und wer mischt, dreht 45° und nicht 315°.

**N31.** Eine Ecke mit den Gewichten 0.4, 0.3, 0.1, 0.1 und 0.1 an den Gelenken 7, 2, 3, 5 und 9 behält 7, 2, 3 und 5; die Summe ist 0.9, also sind die Gewichte 0.4444, 0.3333, 0.1111 und 0.1111. Eine Ecke, die nur am Gelenk 3 hängt, hat 3, 0, 0, 0 und 1, 0, 0, 0.

**N32.** Ein Hut am Knoten 4 hat an jeder Ecke `j0` 4, `w0` 1.0 und sonst 0; `bind` ist überall `(pose)`, denn seine Ecken stehen schon im Raum seines Knotens.

**N33, N34.** Unter A von K1: Ein Punkt in einer FBX-Datei in Zentimetern mit z nach oben, dort (0, 0, 180), kommt bei (0, 1.8, 0) an.

**N28, N36.** Am Arm von oben, mit einer Haut, deren Ecken im Raum des Modells stehen: `bind` ist `[(pose) (pose :pos (vec3 -1.0 0.0 0.0))]`. Eine Ecke bei (1.5, 0, 0) ganz an der Hand steht in der Ruhelage bei 1.5 − 1 + 1 = 1.5, also wo sie war. Dreht sich der Arm um 90° um z, ist W der Hand (0, 1, 0) mit derselben Drehung, und die Ecke steht bei (0, 1.5, 0). Ein Kleid an denselben Gelenken, dessen Ecken in der Datei um 1 verschoben stehen, hat ein eigenes `bind`, und beide bewegen sich richtig.

**N30, N37.** Ein Teil, dessen Bild fehlt, kommt mit `image` −1 an und behält seine Farbe; der Host meldet das Bild. An einem Bild aus zwei Texeln liest eine Ecke mit u = 1.25 dasselbe wie eine mit u = 0.25.

## Zusagen

- Ein Tick bleibt wiederholbar (ZS-10): Der Inhalt der Datei ist ein Eingang wie bei jeder Quelle; er ändert sich nur, wenn der Host einen neuen Inhalt nimmt (FILE-63 bis FILE-67).
- Das inkrementelle Rechnen (ZS-30) sieht eine Quelle, die fast nie etwas Neues bringt; was nur am Modell hängt, rechnet nicht in jedem Tick.
- In einem GPU-Körper gelten für `joints` und die Haltungen die Sätze für Listen (GPU-42: nur über `bounded`; für ein Feld eines Records sagt das GPU-70, noch vorgeschlagen), für `mesh` die für Geometrie. Es kommt keine Ausnahme dazu.
- Beim Swap gilt MEDIA-02, noch vorgeschlagen: Von einer Quelle, die erst die neue Fassung bringt, sieht schon ihr erster Tick, was in der Datei steht.
- An entschiedenen Regeln ändert sich keine. `FILE-72`, `FILE-73`, `FILE-74`, `FILE-69` bis `FILE-71` und `DEVICE-57` gelten für jede Quelle aus einer Datei, also auch für `Model`. FILE-68, der Hinweis ohne `:watch`, nennt `File` und `Images` und gilt für `Model` so wenig wie für `Image`.

## Belege

In der Probe vom 29.12.2026, auf der CPU eines Rechners in der Cloud:

- Ein Fuchs aus glTF mit 1 728 Ecken, 24 Gelenken und seinem Bild läuft mit Haut.
- Eine Tänzerfigur aus FBX mit 165 960 Ecken und 52 Gelenken ist in 40 ms gelesen, mit der Crate ufbx.
- Eine gemalte Marionette mit 19 Gelenken, bei der jeder Strich an einem Gelenk hängt, spielt mit drei Griffen: Kreuz kippen, gehen, heben. `pull` zieht dabei Hände und Füße an ihre Orte, Ellbogen und Knie folgen.
- Eine Figur aus mehreren Teilen, mit Haut in `:vertex`, einem Bild je Teil und gemeinsamer Tiefe, rechnet das Modell auf dem Zweig zu #989 ohne einen neuen Operator. Auf `main` hält es am Kasten `gpu-work`.

Der Kern des Bausteins:

```fuga
; Wo jedes Gelenk in der Welt steht.
(defop world [(m Model) (p (List Pose)) (root Pose)] -> (List Pose)
  (fold (list Pose) (range (count m.joints))
    (fn [done i]
      (match (at m.joints i)
        ((Some j) (let [l (or-else (at p i) j.rest)]
                    (append done [(compose (or-else (at done j.parent) root) l)])))
        ((None) done)))))
```

## Nachtrag, 29.12.2026, 23:56 UTC

Beim Bauen des Lesers für FBX und glTF fielen vier Lücken auf. Jede bekommt einen Satz, keine eine Karte: Was gilt, folgt aus den Sätzen darüber oder ist auf der Bühne kaum zu sehen.

Das Kapitel heißt `870-models`, denn Kapitel laden in der Folge ihrer Namen, und dieses braucht `87-files`.

> N40. In `images` steht jedes Bild, das wenigstens ein Teil zur Grundfarbe hat und das nicht fehlt, einmal, und kein anderes.

N14 und N30 sagen Folge und Platz, aber nicht, welche Bilder gemeint sind. Eine Figur bringt oft auch Bilder mit, die Falten oder Glanz beschreiben; kein Teil nennt sie, und sie lägen nur im Speicher.

> N41. Eine Bewegung ohne Schlüssel steht nicht in `motions`.

N20 gibt ihr weder Anfang noch Ende. Programme schreiben solche leeren Bewegungen gern mit; `(at m.motions 0)` träfe dann oft eine, die nichts tut.

> N42. Hat das Dreieck keine Fläche oder eine Normale in der Datei keine Länge, ist `normal` (0, 0, 1).

N38 verlangt die Länge 1, die es dort nicht gibt.

> N43. Die Deckkraft in `color` ist die des Materials, wenn eine Datei in glTF `BLEND` sagt, und sonst 1.

N29 nennt die Grundfarbe. In glTF gilt ihre Deckkraft nur bei `BLEND`; ohne den Satz wäre manche Figur durchsichtig, die ihr Programm voll zeigt. In FBX sagen die Programme die Deckkraft auf verschiedene Weisen, und oft steht dort versehentlich 0. Wer eine Figur durchscheinen lassen will, tut es im Programm.

### Beispiele

**N40.** Zwei Teile haben `fell.png`, einer `auge.png`, und die Datei nennt dazwischen `falten.png`: `images` hat zwei Bilder, `fell.png` und `auge.png`.

**N41.** Von drei Bewegungen hat die mittlere keinen Schlüssel: `motions` hat die erste und die dritte.

**N42.** Ein Dreieck mit zweimal derselben Ecke hat an allen dreien (0, 0, 1).

**N43.** Ein Material mit der Deckkraft 0.5 hat in `color` 0.5, wenn die Datei `BLEND` sagt, und 1.0, wenn sie nichts sagt.

## Nachtrag, 30.12.2026, 01:15 UTC

Eine Durchsicht des ganzen Pull Requests hat Stellen gezeigt, an denen ein Satz mehr oder weniger sagt, als gemeint war. Hier steht der neue Wortlaut; unter derselben Nummer gilt er statt des alten. Zwei Sätze kommen dazu, N44 und N45. Keiner davon bekommt eine Karte, und die Karte K1 ist noch offen.

**Zahlen.** In FBX stehen Zahlen mit doppelter Genauigkeit; 10^39 ist dort endlich und als `Float` nicht.

> N6. Eine Modelldatei, aus der eine Zahl in die Figur käme, die als `Float` nicht endlich ist, lässt sich nicht lesen.

**Gelenke und Namen.** Eine Datei in glTF darf ohne Szene sein. N15 meinte auch die Namen der Bewegungen.

> N13. `joints` hat ein Gelenk je Knoten der Szene, die die Datei als Vorgabe nennt, sonst ihrer ersten, und ohne Szene keines, erst einen Knoten und dann seine Unterknoten, in der Folge der Datei.

> N15. `name` an einem `Joint` und an einer `Motion` ist der Name in der Datei, auch wenn er mehrmals vorkommt, und ohne einen der leere Text.

**Größen je Achse.** Drei gleiche Größen stehen in einer Datei oft als 1 und 1.0000001. Ein Teil mit Haut hört auf seine Gelenke und nicht auf seinen eigenen Knoten, also ändert dessen Größe an seinen Ecken nichts. Und hängt an so einem Knoten eine Haut, muss die Größe irgendwo bleiben; das ist `bind`.

> N18. Hat ein Knoten ohne Unterknoten eine Größe, die negativ ist oder sich je Achse um mehr als ein Hunderttausendstel der größten unterscheidet, und ändert keine Bewegung sie, steckt sie in den Ecken seiner Teile ohne Haut und in jedem `bind` für ihn, und sein `scale` ist 1.

> N44. Kommt eine Ecke in der Datei mit einer Größe je Achse in den Raum eines Gelenks, ist `scale` in `bind` die dritte Wurzel aus dem Betrag des Produkts der drei Größen.

> N45. Von der Vorderseite eines Dreiecks gesehen laufen seine Ecken in `mesh` gegen die Uhr, auch in einem Spiegelbild.

**Bewegungen.** Ort, Drehung und Größe haben in beiden Formaten eigene Schlüssel.

> N23. Ort, Drehung und Größe eines Gelenks haben je ihre eigenen Schlüssel: Vor dem ersten gilt dieser, nach dem letzten der letzte, und was in der Bewegung keinen Schlüssel hat, bleibt wie in `rest`.

Zu P3: N26 richtet die Vorzeichen der Drehungen innerhalb einer Bewegung. Wer zwei verschiedene Bewegungen mischt, muss sie noch einmal vergleichen; der offene Baustein tut es.

**Teile und Bilder.** Nennt eine Datei dasselbe Bild an zwei Stellen ihrer Liste, sind es zwei. Manche Dateien in glTF halten ein Bild am Rand fest oder spiegeln es dort, und das kommt nicht an. Und die durchsichtigen Stellen eines Bildes bleiben durchsichtig, auch wo ein Programm für 3D die Figur voll zeigte (glTF mit `OPAQUE`) oder hart abschnitte (`MASK`).

> N27. Ein Teil sind die Dreiecke des Netzes an einem Knoten, die dasselbe Material haben, in der Folge der Datei, und die Teile eines Netzes stehen in der Folge ihrer ersten Dreiecke.

> N37. `(sample bild e.uv :edge :wrap)` ist die Farbe, die das Bild des Teils nach der Datei an der Ecke e hat, wobei sich jedes Bild außerhalb von 0 bis 1 wiederholt, auch wenn die Datei es anders sagt; fehlen die Stellen in der Datei, ist `uv` (0, 0).

> N40. In `images` steht jeder Eintrag aus der Liste der Bilder in der Datei, den wenigstens ein Teil zur Grundfarbe hat und dessen Bild nicht fehlt, einmal, und kein anderer.

> N42. Hat die Normale einer Ecke in der Datei keine Länge, oder nennt die Datei keine und das Dreieck hat keine Fläche, ist `normal` (0, 0, 1).

> N43. Die Deckkraft in `color` ist die des Materials, wenn eine Datei in glTF `BLEND` sagt, und sonst 1; das Bild behält in jedem Fall seine eigene.

**Wo oben, vorn und rechts ist.** FBX darf seinen Raum auch linkshändig nennen.

> N34. Im Raum des Modells zeigt y nach oben, und seine Achsen sind rechtshändig; aus einem linkshändigen Raum kommt die Figur an, wie sie dort steht, und nicht als ihr Spiegelbild.

**Berichtigt.** Die Zeile des Drehbuchs unter „Das Drehbuch“ hat an einem `Joint` ein `:bind`; das gibt es dort nicht (N9), `bind` steht am Teil (N11). Und dass der Host einen Knoten oder ein fehlendes Bild meldet (P6, N18, N30), steht in keinem Satz und wird keine Regel: Wie er so etwas zeigt, ist Sache des Hosts.

### Beispiele

**N6.** 3·10^38 geht, 10^39 nicht.

**N18, N45.** Ein Würfel auf (1, 1, 1.000001) gestreckt behält seine Größe am Gelenk. Ein Dreieck a, b, c kommt aus einem Knoten mit (−1, 1, 1) als a, c, b an.

**N23.** Ein Gelenk mit Schlüsseln für den Ort bei 0,5 s und 1,0 s und für die Drehung bei 0 s und 0,6 s, gefragt bei 0,75 s: Der Ort ist der von 0,75 s, die Drehung die von 0,6 s, die Größe die aus `rest`.

**N34, N35.** Nennt eine Datei x als oben und z als vorn, kommt (1.8, 0, 0) bei (0, 1.8, 0) an. Nennt sie z als oben und +y als vorn, kommt (0, 1, 0) bei (0, 0, 1) an und (1, 0, 0) bei (−1, 0, 0). In einem linkshändigen Raum mit y oben und −z vorn bleibt die rechte Hand bei (−1, 0, 0), und die Nase bei (0, 0, −1) kommt bei (0, 0, 1) an.

**N44.** Mit (2, 1, −4) ist `scale` 2.
