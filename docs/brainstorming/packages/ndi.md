# Bilder über NDI: Fragen zum Entscheiden

Paket NDI, [Issue #1302](https://github.com/fugator/fugator/issues/1302). Stand vor der ersten Karte: 30.12.2026, geprüft an `main` a811c2b6. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. NDI schickt Bilder über das Netzwerk von einem Programm zum anderen. Das Paket sagt, wie eine Show ein solches Bild bekommt und wie sie selbst eines schickt:

   ```fuga
   (NdiIn  regie :device "Kamera 2")
   (NdiOut sende :name "Fugator Programm")
   (output main  (port regie image))
   (output sende (port regie image))
   ```

   Der Beamer zeigt das Bild der Regie, und dasselbe Bild steht im Netzwerk als „Fugator Programm“.
2. Zwei Punkte bekommen eine Karte: wie man es schreibt (K1) und was andere sehen, wo das geschickte Bild durchsichtig ist (K2). Beide Male empfehle ich A.
3. Ohne Karte entscheidet dein Merge sechs Wurzeln und Konflikte, sieben kleine Fragen und sieben Folgerungen. Zwanzig Sätze kommen neu dazu.
4. Ton über NDI ist nicht dabei, und Spout auch nicht.

## Worum es geht

**Anlass.** Johannes, 30.12.2026, 11:57:55 UTC: „Dann TC und NDI“. Timecode hat ein eigenes Paket.

**Umfang.** Zwei Arten von Geräten. Das Paket „Geräte und Ausgänge“ hat sie hierher geschoben: „Tracker, NDI und Spout, Timecode, HTTP, WebSocket, Webseite, Laser, Motoren | spätere Pakete. Sie bringen neue Arten nach denselben Sätzen, keine neue Form“ (`packages/geraete-und-ausgaenge.md`, Grenze).

**Grenze.**

| Was | Wohin |
| --- | --- |
| Womit die Engine NDI erreicht, und woher das Paket von NDI kommt | eine eigene Entscheidung, ADR-0203 (AGENTS.md Regel 27) |
| Ton über NDI, hinein und hinaus | kommt, wenn eine Show ihn braucht: `audio` an `NdiIn` und `(output sende klang)`. Kein Satz hier steht dem im Weg |
| Spout, Bilder zwischen Programmen auf demselben Rechner | im Januar, denn prüfen lässt es sich nur unter Windows. Es sind dieselben Sätze mit anderen Namen, `SpoutIn` und `SpoutOut` |
| Eine Kamera über NDI schwenken, das rote Licht an der Kamera (Tally) | später |

**Stand.** Das Modell hält an `(NdiIn …)` und `(NdiOut …)` im Kasten `library`. Im alten Korpus steht `34-protokolle`: `(TextureIn gast :protocol :ndi :source "REGIE (Kamera 2)")` und `(TextureOut sende :protocol :ndi :name "Fugator Programm")`, mit zwei offenen Punkten: „NDI hinein ist ein Stream wie die Kamera, mit eigener Groesse und eigenem Takt“ (N34.5) und „Ausgang ohne Bildschirm: wer gibt den Takt?“ (N34.6). W1 und W3 beantworten sie.

**Womit ich gerechnet habe.** Mit einem Probebau: In einer Kopie des Modells stehen die beiden Arten nach Antwort A, dazu je eine geänderte Zeile für W3, P4 und Z2. Was unter A steht, hat das Modell gerechnet, wo nichts anderes dabeisteht; was andere im Netzwerk sehen, ist von Hand gerechnet, ebenso alles unter B. `main` rechnet mit 60 Hz; `;; @ k` heißt nach k/120 Sekunden.

**Zusagen.** Was NDI liefert, ist Eingang des Ticks wie bei jedem Gerät ([[ISLAND-35]]) und steht im Journal, von einem Bild nur, dass es kam (P6); [[ZS-10]] gilt wie bei der Kamera ([[PLUG-17]]). Was hinausgeht, ist eine Wirkung wie an jedem Bild-Ausgang ([[DEVICE-62]]). Eine weitere Zusage hängt nicht daran.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Karte | Programm von der Bühne | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| F1 Wie schreibt man es? | **K1** | `34-protokolle`: das Bild der Regie hinein, das eigene hinaus | A: zwei Zeilen dazu, der Rest bleibt. B: Dazu kommt eine `Venue`, und ohne `(Output main …)` darin ist `(output main …)` `E-PORT-04` | A: [[DEVICE-72]] und [[DEVICE-73]] (W2). B: [[LAG-21]] (W3), und `:rate` an einem solchen `Output` ([[LAG-22]]) wäre zu klären |
| F2 Was sehen andere, wo mein Bild durchsichtig ist? | **K2** | `34-protokolle`, das sein Bild an die Regie schickt, dazu ein Titel | A: Vor dem ersten Bild und unter Panic sieht die Regie, was sie dahinter hat, und ein Titel liegt über ihrer Kamera. B: Sie sieht dort Schwarz | A: [[DEVICE-69]], [[DEVICE-70]], [[DEVICE-71]] und [[CUE-49]]. B: keiner |
| W1 bis W6 | keine | | Wurzeln und Konflikte | jeweils genannt |
| P1 bis P7, Z1 bis Z7 | keine | | kleine Fragen und Folgerungen | jeweils genannt |

## Fragen mit Karte

### F1 Wie schreibt man es? (K1)

**Warum es offen ist.** Der alte Korpus schreibt `TextureIn` und `TextureOut` mit `:protocol`; das war vor den Sätzen über Geräte. Seitdem gibt es eine Kamera als Gerät und Bild-Ausgänge in einer `Venue`.

**Am Programm.** Eine Show läuft auf einem Beamer. Jetzt soll das Bild der Regie hinein und das eigene Bild zusätzlich ins Netzwerk. Vorher:

```fuga
(output main bild)
```

- **A (Empfehlung) Eigene Geräte, `NdiIn` und `NdiOut`.** Zwei Zeilen kommen dazu, und was da stand, bleibt:

  ```fuga
  (NdiIn  regie :device "Kamera 2")
  (NdiOut sende :name "Fugator Programm")
  (output main bild)
  (output sende bild)
  ```

- **B Kamera und `Output` können auch NDI.** Hinein geht es als Kamera, hinaus über die `Venue`:

  ```fuga
  (Camera regie :api :ndi :device "Kamera 2")
  (Venue halle
    (Output main  :display 1)
    (Output sende :ndi "Fugator Programm"))
  (output main bild)
  (output sende bild)
  ```

| | A | B |
| --- | --- | --- |
| Das Bild der Regie lesen | `(port regie image)` | dasselbe |
| Eine Show ohne `Venue` | bleibt, wie sie ist | braucht eine `Venue`; fehlt darin `(Output main …)`, meldet der Prüfer `E-PORT-04` an `(output main bild)` |
| Webcam gegen NDI tauschen | das Wort `Camera` wird `NdiIn`, und `:fps` fällt weg, denn die Bildrate bestimmt der Sender | `:api :ndi` kommt dazu |
| `:fallback` am Ausgang nach draußen | noch nicht; ohne Angabe bleibt das letzte Bild stehen (W4) | geht wie an jedem `Output` |
| Suche nach „NDI“ in der Liste der Nodes | findet zwei Nodes | findet nichts, man muss es wissen |

**Grund für A.** Man sieht am ersten Wort, was es ist, und eine Show, die läuft, bekommt nur Zeilen dazu. So machen es auch Ton, MIDI und OSC: `AudioIn` und `AudioOut`, `MidiIn` und `MidiOut`, `OscIn` und `OscOut`.

**Gegenposition.** Unter B gibt es kein neues Wort für die Kamera, und alles, was ein `Output` kann, gilt auch für NDI. Unter A muss jede solche Fähigkeit eigens dazukommen. Und A braucht eine Ausnahme von zwei entschiedenen Sätzen (W2).

**Sätze:** N1, N9 und N10. Unter B entfallen sie, und die übrigen Sätze sagen „eine `Camera` mit `:api :ndi`“ und „ein `Output` mit `:ndi`“.

### F2 Was sehen andere, wo mein Bild durchsichtig ist? (K2)

**Warum es offen ist.** Für die Wand ist es entschieden: „Wo ein Bild durchsichtig ist, zeigt der Ausgang schwarz“ ([[DEVICE-70]]), denn „Ein Beamer hat nichts dahinter“. Bei NDI ist etwas dahinter: das Bild, über das der Empfänger unseres legt. NDI kann zu jedem Punkt mitschicken, wie durchsichtig er ist.

**An den Programmen.** `34-protokolle` schickt sein Bild als „Fugator Programm“ an die Regie. Dort unterscheiden sich die Antworten vor dem ersten Bild und unter Panic. Deutlicher wird es an etwas, was der Korpus noch nicht hat, für das Shows NDI aber oft nehmen: Fugator malt links einen weißen Titel und lässt den Rest frei, und die Regie legt das Bild über ihre Kamera:

```fuga
(NdiOut sende :name "Titel")
(output sende
  (generate (pixels 2 1)
    (fn [p] (if (< p.uv.x 0.5) (rgb 1.0 1.0 1.0) (rgba 0.0 0.0 0.0 0.0)))))
```

An `sende` gehen in jedem Tick zwei Texel, `(1.0 1.0 1.0 1.0)` und `(0.0 0.0 0.0 0.0)`.

- **A (Empfehlung) Durchsichtig bleibt durchsichtig.** Auch vor dem ersten Bild und solange Panic an ist, kommt ein ganz durchsichtiges Bild.
- **B Schwarz, wie auf der Wand.**

| Die Regie legt „Titel“ über ihre Kamera | A | B |
| --- | --- | --- |
| rechts, wo nichts gemalt ist | ihre Kamera | Schwarz, die Kamera ist weg |
| bevor die Show ihr erstes Bild hat | ihre Kamera | Schwarz |
| Panic in Fugator | ihre Kamera, der Titel ist weg | Schwarz über allem |
| ein Bild in 4:3 auf 16:9, links und rechts bleibt etwas frei | ihre Kamera | Schwarz |
| ein Bild, das alles füllt | dasselbe | dasselbe |
| Ein Empfänger, der Durchsichtigkeit nicht kennt | was er selbst dahinter zeigt, meist Schwarz | Schwarz |
| Netzwerk und Rechenzeit | etwas mehr | |

**Grund für A.** Titel, Logos und gemalte Figuren über einem fremden Kamerabild gehen nur so. Wer Schwarz will, legt sein Bild selbst auf Schwarz: `(over (rgb 0.0 0.0 0.0) bild)`.

**Gegenposition.** Wer dasselbe Bild an die Wand und an NDI gibt, sieht unter A auf dem Kontrollmonitor womöglich ein Karomuster, wo die Wand schwarz ist. Und unter A heißt Panic nicht mehr überall Schwarz.

**Sätze:** N13 bis N17. Unter B entfallen sie, und es gelten [[DEVICE-70]], [[DEVICE-71]], [[DEVICE-69]] und [[CUE-49]].

## Wurzeln und Konflikte ohne Karte

**W1 `image` ist wie bei einer Kamera ein Raster fester Größe.** Empfehlung: `image` ist eine `(Texture Color)`, so groß, wie `:size` sagt, ohne Angabe 1920 × 1080. Schickt die Quelle eine andere Größe, füllt ihr Bild das Raster, und was übersteht, ist abgeschnitten. Das ist für die Kamera entschieden ([[DEVICE-34]] bis [[DEVICE-36]]), und eine Kamera ist die häufigste Quelle. Ein Laptop mit 1920 × 1200 verliert so oben und unten je 60 Zeilen; mit `:size [1920 1200]` sieht man alles. Verworfen: die Größe der Quelle. Dann änderte sich mitten in der Show die Größe eines Rasters, wenn drüben jemand etwas umstellt, und jede Rechnung, die es mit einem anderen Raster mischt, scheiterte in diesem Tick ([[RASTER-24]]). Eine Karte bekommt der Punkt nicht, denn kein Programm des Korpus oder der Szenarien empfängt ein Bild mit anderen Seiten; wenn du ihn für NDI anders willst als für die Kamera, sag es. Sätze N1 bis N3.

**W2 Ein Bild-Ausgang neben `main` und der `Venue`.** „Ein Programm ohne `Venue` hat einen Bild-Ausgang, `main`“ ([[DEVICE-72]]), und „Die Bild-Ausgänge eines Programms mit einer `Venue` sind die `Output`, die sie nennt“ ([[DEVICE-73]]). Unter A auf K1 kommt jeder `NdiOut` dazu. Empfehlung: Beide Sätze bleiben im Wortlaut, sie zählen die Bilder, die der eigene Rechner zeigt; N9 sagt die Ausnahme. Ein Entwurf mit neuem Wortlaut für beide änderte zwei entschiedene Regeln, ohne dass ein Programm ohne `NdiOut` etwas davon merkt.

**W3 Ein `NdiOut` gibt keinen Takt.** `main` rechnet „einen Tick für jedes Bild, das der Bildschirm des im Text ersten `Output` zeigt, an den `main` schreibt“ ([[LAG-21]]). Ein `NdiOut` ist kein `Output` und hat keinen Bildschirm. Empfehlung: Er zählt dabei nicht, auch wenn er im Text zuerst kommt; schreibt `main` nur an ihn, rechnet sie mit 60 Ticks in der Sekunde ([[ISLAND-23]]), wie wenn sie an keinen Ausgang für Bilder schreibt. Das beantwortet N34.6. Hier steht `sende` zuerst, und `main` folgt trotzdem dem Schirm mit 30 Bildern:

```fuga
(NdiOut sende)
(output sende (generate (pixels 1 1) (fn [p] 0.5)))
(output main  (generate (pixels 1 1) (fn [p] 0.5)))
(round-int (* 120.0 (seconds now)))
;; @ 0 main :shows 30
```

`0`, `4`, `8`, `12`. Die Größe ist etwas anderes: Steht `sende` zuerst, ist seine Größe die Bezugsgröße (P5). Satz N18.

**W4 Was ein `NdiOut` zeigt, wenn nichts Neues kommt.** Entschieden ist: „Andere Senken tragen dasselbe Wort `:fallback` an ihrer Deklaration“, und ohne Angabe gilt für „Bild nach außen (NDI, Spout)“ „weiter senden mit dem letzten Wert, ohne Ende“ (`ne-abschluss.md` 6.3 Punkt 7). Empfehlung: Ohne Angabe ist es so, in jedem Modus, auch in `:installation`, wo ein `Output` nach 30 Sekunden schwarz wird ([[FALLBACK-09]]). `:fallback` selbst baut dieses Paket nicht: [[FALLBACK-01]] nennt nur `Output` und `DmxOut`, und ob eine Kette von `sende` nach Schwarz oder ins Durchsichtige geht, ist eine eigene Frage. Bis dahin hält das Modell an `(NdiOut sende :fallback […])` am Kasten `fallback`. Kein neuer Satz; es gilt [[DEVICE-63]].

**W5 Die Reihenfolge der Quellen.** Eine Zahl hinter `:device` zählt „in der Reihenfolge, in der das System sie nennt“ ([[PLUG-04]]), und bei mehreren, die passen, gilt die erste ([[PLUG-02]]). Im Netzwerk hinge das davon ab, wer sich zuerst meldet, und wäre nach jedem Einschalten anders. Empfehlung: Bei NDI ist es die Folge der Namen, geordnet wie die Bilder eines Ordners ([[FILE-33]]): `CAM 2` vor `CAM 10`. Eine Ausnahme von [[PLUG-04]]. Satz N6.

**W6 Ein Finger auf einem `NdiOut`.** [[PLUG-08]] meldet `E-GERAET-02`, wo hinter `:output` eines `Touch` „kein Bild-Ausgang des Programms“ steht. Mit N9 wäre `sende` einer, und `(Touch tisch :output sende)` ginge durch, obwohl dort nie ein Finger ankommt. Empfehlung: Es ist derselbe Fehler. Satz N19.

## Kleine Fragen

**P1 Wie oft geschickt wird.** Empfehlung: `:fps` sagt es, ohne Angabe 60-mal in der Sekunde, und immer geht das neueste fertige Bild hinaus, auch wenn sich nichts geändert hat. Ein Empfänger, der sich später dazuschaltet, sieht so sofort etwas. „Strom mit Zustand“ nennt das [[DEVICE-63]]. Rechnet das Programm öfter, fallen Bilder weg; rechnet es seltener, kommt eines mehrmals. Eine Zahl mit Komma wie 29.97 geht; 0 oder weniger ist `E-GERAET-02`, wie bei `:rate` ([[LAG-22]]). Das Wort ist das der Kamera. Verworfen: `:rate` wie am `Output`, denn das bestimmt den Takt von `main`, und dieses nicht. Verworfen: ein Bild je Tick. Dann schickte eine Show an einem Schirm mit 144 Bildern 144-mal, und kaum ein Empfänger nimmt das. Satz N12.

**P2 Welche Quelle gemeint ist.** NDI nennt eine Quelle mit Rechner und Name, `REGIE (Kamera 2)`. Empfehlung: `:device`, wie an jedem Gerät. Ein Teil des Namens genügt ([[PLUG-01]]). Ein Standardgerät hat das Netzwerk nicht; ohne `:device` ist es darum die erste Quelle. Was die Show selbst schickt, zählt nie mit, auch nicht mit Namen oder Nummer; sonst nähme `(NdiIn regie :device "Kamera")` womöglich das eigene Bild, wenn der Rechner `KAMERA-PC` heißt. Wer sein letztes Bild will, hat `prev`. Verworfen: `:source` wie im alten Korpus, ein zweites Wort für dasselbe. Sätze N4 und N5.

**P3 Durchsichtige Bilder hinein.** Kommt ein Titel von einem anderen Programm, trägt er seine Durchsichtigkeit mit. Empfehlung: Sie bleibt, und `(over bild (port titel image))` legt ihn richtig darüber. Vor dem ersten Bild ist `image` durchsichtig, das sagt schon [[DEVICE-37]]. Verworfen: auf Schwarz legen; dann ginge verloren, was der Sender mitschickt. Satz N7.

**P4 Wie andere die Show sehen.** Empfehlung: `:name`, ohne Angabe der Name der Deklaration; `(NdiOut sende)` heißt im Netzwerk „sende“, davor setzt NDI den Namen des Rechners. Zwei mit demselben Namen sind dasselbe Gerät und `E-GERAET-04` ([[DEVICE-59]]): `(NdiOut a)`, `(NdiOut b)` und `(NdiOut c :name "a")` geben den Fehler an der ersten und der dritten Zeile. Satz N10.

**P5 Die Größe, die hinausgeht.** Empfehlung: `:size`, ohne Angabe 1920 × 1080, wie bei der Kamera. Hat das Bild eine andere, gilt `:fit` am `output` und ohne `:fit` `:contain` ([[DEVICE-71]]); was frei bleibt, ist unter A auf K2 durchsichtig (N15). Schreibt `main` zuerst an einen `NdiOut`, ist seine Größe die Bezugsgröße ([[RASTER-16]]); wer `(output sende …)` über `(output main …)` setzt, ändert also jedes `(rel k)`. In einer anderen Island hält das Modell wie an jedem Bild-Ausgang am Kasten `island-rasters`. Satz N11.

**P6 Eine Aufnahme.** Empfehlung: wie bei der Kamera ([[PLUG-17]]), aus demselben Grund: rund 100 GB in der Stunde schon bei 640 × 480. Satz N8.

**P7 Farben.** Empfehlung: Der Host rechnet mit der Kurve und den Grundfarben von sRGB um, hinein wie bei der Kamera ([[PLUG-05]]) und hinaus zurück; was heller als 1 oder dunkler als 0 ist, schneidet er ab. Eine `Color` trägt ihre Farbe mit der Deckung malgenommen ([[RASTER-53]]), NDI erwartet sie daneben. Der Host teilt also, bevor er die Kurve anwendet, und nimmt beim Empfangen danach wieder mal. So kommt von einem Fugator zum anderen bis auf Rundung und Kompression dasselbe Bild an, auch an den weichen Rändern einer Schrift. Sätze N14 und N20.

## Folgerungen zum Bestätigen

- **Z1** `(port g image)`, `(bild (Texture Color) :from g)`, `ok?`, `ready?`, `age` und `:timeout` gelten an `NdiIn` wie an der Kamera ([[SRC-02]], [[DEVICE-44]] bis [[DEVICE-49]]). Fällt die Quelle aus, bleibt ihr letztes Bild stehen ([[DEVICE-40]]), und `ok?` ist falsch, sobald NDI die Verbindung als getrennt meldet oder fünf Sekunden kein Bild kam, wie bei der Kamera der Engine.
- **Z2** `ok?` an einem `NdiOut` sagt, ob er schicken kann. Es ist falsch, wenn NDI auf dem Rechner fehlt, und wahr, auch wenn gerade niemand zusieht. Der Kasten `output-status` gilt nur für `main` und `Output`.
- **Z3** Ein `NdiOut` nimmt, was jeder Bild-Ausgang nimmt: `(output sende 1.0)` ist `E-TYP-09` ([[DEVICE-67]]), eine Maske aus `Float` ist grau ([[DEVICE-68]]), `(send 1.0 -> sende)` ist `E-PORT-04`.
- **Z4** Woran der Host sie kennt: `NdiIn` hat `:device`, `:size` und `:timeout` und wird an `:device` erkannt, `NdiOut` hat `:name`, `:size` und `:fps` und wird an `:name` erkannt; das sind zwei Zeilen in der Tabelle der Arten. Zwei `NdiIn` ohne `:device` oder mit demselben sind `E-GERAET-04` ([[DEVICE-59]]); wer das Bild zweimal braucht, liest es zweimal. Eine unbekannte Angabe ist `E-GERAET-01` ([[DEVICE-57]]), `(port sende image)` `E-PORT-03` ([[SRC-01]]). An einem `:size`, das nicht `[breite höhe]` ist, einem `:fps`, das keine Zahl ist, und einem `:name`, der kein Text ist, hält das Modell am Kasten `signatures`. Der Probebau prüft das noch nicht.
- **Z5** Ein Swap, der `:name`, `:size` oder `:fps` ändert, öffnet den Ausgang neu ([[DEVICE-54]]); Empfänger sehen eine kurze Lücke. Heißt nur die Deklaration anders und `:name` bleibt, ist es für das Programm ein anderes Gerät und für die Empfänger dieselbe Quelle nach einer Lücke. Ändert er `:size` eines `NdiIn`, bleibt das letzte Bild in der alten Größe, bis ein neues kommt, wie bei der Kamera.
- **Z6** Was nicht endlich ist, wird auch an einem `NdiOut` Schwarz, und zwar deckend, auch wo nur die Deckung keine endliche Zahl ist ([[DEVICE-97]]). So sieht man den Fehler.
- **Z7** `(NdiOut main)` ist `E-NAME-05` ([[PORT-52]]), und `ready?` an einem `NdiOut` ist `E-GERAET-03` ([[DEVICE-49]]).

## Neuer Wortlaut

Der Bau legt die Sätze als Regeln `NDI-01` bis `NDI-20` in [[86-devices]] ab, einen Satz je Regel. Was der Host tut, zeigt eine Funktion des Modells in einer Sitzung, wie bei den anderen Geräten.

- **N1 (F1, W1)** „Ein Gerät der Art `NdiIn` hat einen Ausgang `image` vom Typ `(Texture Color)`.“
- **N2 (W1)** „`image` eines `NdiIn` ist so groß, wie `:size` sagt, ohne Angabe 1920 × 1080.“
- **N3 (W1)** „Schickt die Quelle eines `NdiIn` eine andere Größe, füllt der Host `image` mit ihrem Bild, ohne es zu verzerren, und schneidet ab, was übersteht.“
- **N4 (P2)** „Ein `NdiIn` ohne `:device` meint die erste Quelle von NDI.“
- **N5 (P2)** „Was das Programm selbst schickt, zählt für seine `NdiIn` nicht zu den Quellen.“
- **N6 (W5)** „Die Quellen von NDI zählen in der Folge ihrer Namen, geordnet wie die Bilder eines Ordners.“
- **N7 (P3)** „Wo das Bild der Quelle durchsichtig ist, ist es auch `image`.“
- **N8 (P6)** „Eine Aufnahme hält von einem `NdiIn` fest, wann ein Bild kam, und nicht das Bild; spielt jemand sie nach, ist es dort durchsichtig.“
- **N9 (F1, W2)** „Jeder `NdiOut` ist ein Bild-Ausgang mit seinem Namen, neben `main` oder den `Output` einer `Venue`.“
- **N10 (P4)** „Andere sehen einen `NdiOut` unter dem Text hinter `:name`; fehlt `:name`, unter dem Namen der Deklaration.“
- **N11 (P5)** „Ein `NdiOut` ist so groß, wie `:size` sagt, ohne Angabe 1920 × 1080.“
- **N12 (P1)** „Ein `NdiOut` schickt so oft in der Sekunde, wie `:fps` sagt, ohne Angabe 60-mal, was er gerade zeigt, auch wenn es sich nicht geändert hat.“
- **N13 (F2)** „Ein `NdiOut` schickt zu jedem Punkt mit, wie durchsichtig das Bild dort ist.“
- **N14 (F2, P7)** „Ein `NdiOut` schickt die Farbe eines Punkts so, wie sie ohne ihre Durchsichtigkeit ist.“
- **N15 (F2)** „Was das Bild an einem `NdiOut` frei lässt, schickt er durchsichtig.“
- **N16 (F2)** „Vor dem ersten Bild schickt ein `NdiOut` ein ganz durchsichtiges.“
- **N17 (F2)** „Solange Panic an ist, schickt ein `NdiOut` ein ganz durchsichtiges Bild.“
- **N18 (W3)** „Den Takt von `main` bestimmt ein `NdiOut` nicht.“
- **N19 (W6)** „Steht hinter `:output` eines `Touch` ein `NdiOut`, meldet der Prüfer `E-GERAET-02`.“
- **N20 (P7)** „Die Farben über NDI rechnet der Host mit der Kurve und den Grundfarben von sRGB um.“

**Beispiele.**

Zu N1, N2 und N7: Das Bild der Regie kommt nach 1/60 s, halb durchsichtiges Rot, und die Quelle fällt bei k = 4 aus. In den Ticks 0 bis 3 zeigt `main` zweimal ein durchsichtiges Bild und dann zweimal `(0.25 0.0 0.0 0.5)` in beiden Texeln, denn eine `Color` trägt ihre Farbe mit der Deckung malgenommen; `ok?` sagt `true`, `true`, `true`, `false`:

```fuga
(NdiIn regie :device "Kamera 2" :size [2 1])
(output main (port regie image))
(ok? regie)
;; @ 2 regie image (generate (pixels 2 1) (fn [p] (rgba 0.5 0.0 0.0 0.5)))
;; @ 4 regie :gone
```

`(size-of (port regie image))` ohne `:size` ist `1920x1080`.

Zu N3, von Hand: Ein Laptop mit 1920 × 1200 füllt 1920 × 1080 mit seiner ganzen Breite, oben und unten fehlen je 60 Zeilen.

Zu N4 bis N6, von Hand: Im Netzwerk stehen `REGIE (Kamera 10)`, `REGIE (Kamera 2)`, `ATEM (Programm)` und, von der Show selbst, `FUGATOR (sende)`. `(NdiIn a)` nimmt `ATEM (Programm)`, `:device 0` auch, `:device 1` und `:device "Kamera"` sind `REGIE (Kamera 2)`, und mit `:device "sende"` ist das Gerät nicht da.

Zu N8, von Hand: Wer das Programm zu N1 aufnimmt und nachspielt, sieht in allen vier Ticks ein durchsichtiges Bild; `ok?` sagt wieder `true`, `true`, `true`, `false`.

Zu N9, mit einer `Venue`, und zu Z2: An `wand` geht in jedem Tick Weiß, an `sende` Grau; `ok?` sagt `true`, `true`, `true`, `false`:

```fuga
(Venue saal (Output wand :display 1))
(NdiOut sende)
(output wand  (generate (pixels 1 1) (fn [p] 1.0)))
(output sende (generate (pixels 1 1) (fn [p] 0.5)))
(ok? sende)
;; @ 4 sende :gone
```

Ohne die Zeile `(NdiOut sende)` ist `(output sende …)` `E-PORT-04`.

Zu N10, von Hand: `(NdiOut sende)` auf dem Rechner FUGATOR heißt im Netzwerk `FUGATOR (sende)`, mit `:name "Titel"` `FUGATOR (Titel)`.

Zu N11 und N15, von Hand: An `(NdiOut sende :size [1280 720])` geht ein Bild mit 1920 × 1080 als 1280 × 720 hinaus, ohne `:size` so, wie es ist. Ein Foto mit 3000 × 2000 liegt auf 1920 × 1080 in der Mitte, 1620 breit, und links und rechts sind je 150 Punkte durchsichtig.

Zu N12, von Hand: Ein Programm rechnet 60 Bilder in der Sekunde, `:fps 30` schickt jedes zweite. Steht das Programm, geht das letzte weiter 30-mal hinaus.

Zu N13, N14 und N20, von Hand: Halb durchsichtiges Rot, `(0.5 0.0 0.0 0.5)`, geht als Rot 255 mit Deckung 128 von 255 hinaus. Das Grau 0.216 geht deckend als 128 hinaus, und 128 kommt als 0.216 herein ([[PLUG-05]]).

Zu N16 und N17, von Hand: in jedem Punkt Farbe 0 und Deckung 0.

Zu N19: `(NdiOut sende)` und `(Touch tisch :output sende)` geben `E-GERAET-02` an der zweiten Zeile. Der Probebau meldet es noch nicht.

## Was der Bau an entschiedenen Regeln ändert

- Kein Wortlaut ändert sich. N6 ist eine Ausnahme von [[PLUG-04]], N9 von [[DEVICE-72]] und [[DEVICE-73]], N13 von [[DEVICE-70]], N15 von [[DEVICE-71]], N16 von [[DEVICE-69]] und N17 von [[CUE-49]]; dort kommt je ein Verweis in den erklärenden Text.
- Code ändert sich in [[LAG-21]] (`first_output` sieht nur `main` und `Output`), [[DEVICE-59]] (ein `NdiOut` ohne `:name` zählt mit seinem eigenen Namen), [[PLUG-08]] (N19), [[CUE-49]] (N17) und an `is_shown_on` in [[86-devices]] (Z2).
- Der Text von [[LAG-21]] sagt „Schreibt `main` an keinen Ausgang für Bilder, zählt sie auch keine“; dort kommt „oder nur an einen `NdiOut`“ dazu.
- Wo ein Beispiel an einer Art zeigt, dass das Modell an ihr hält, und sie `Ndi` heißt, bleibt es, denn die neuen heißen `NdiIn` und `NdiOut`.
