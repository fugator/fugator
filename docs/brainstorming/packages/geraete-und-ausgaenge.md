# Geräte und Ausgänge: Fragen zum Entscheiden

Paket Geräte und Ausgänge, [Issue #398](https://github.com/fugator/fugator/issues/398). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei bc2cdbd. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Das Paket sagt, wie Sensor, Mikrofon, Kamera, MIDI, OSC und Tasten in ein Programm kommen und wie Bild, Ton, Licht und Nachrichten hinausgehen. An diesem Teil halten heute sechs der acht kleinen Installationen aus Pull Request 395 an; die anderen zwei brauchen dazu nur den Bild-Ausgang.
2. Eine Form für alle Geräte: Oben steht `(Art name angaben…)`, gelesen wird mit `(port name ausgang)`, ausgegeben mit `output` oder `send`. Das meiste davon ist entschieden. Neun Punkte bekommen eine Karte (K1 bis K9), bei jedem empfehle ich A.
3. Eine kleine Installation ist damit vier Zeilen lang:

   ```fuga
   (AudioIn mic   :device :default)
   (DmxOut  licht :universe 1 :in [(front Float :at 1)])
   (let [hell (min 1.0 (* 4.0 (port mic level)))]
     (output licht.front hell))
   ```

4. Ohne Karte entscheidet dein Merge 6 Wurzeln und Konflikte, 18 kleine Fragen, 3 Fragen an die Werkzeuge und 9 Folgerungen. 73 Sätze kommen neu dazu, meist einer je Verhalten; ihr Wortlaut steht unten.
5. Dateien (Daten, Bilder, Filme, Töne, Protokolle), Uhrzeit und Datum sind der zweite Teil. Er bekommt ein eigenes Dokument und eigene Karten im selben Thread, nach diesen.

## Worum es geht

**Umfang.** Die Gruppe NG aus `kern.md` 10.3, soweit sie Geräte und Ausgänge betrifft („was eine Deklaration an ihren Ports liefert“, „welche Angaben der Status einer Quelle trägt (`ok?`, `ready?`, Alter; N19.3, N37.3, N40.4)“), und aus NJ die Liste der Gerätearten. Der Maßstab ist der erste Bau, „Eine kleine Installation“ (Pull Request 395, Entwurf ADR-0120): „Kamera, Mikrofon, […] Tastatur, Sensoren, MIDI, OSC und DMX“.

**Grenze.**

| Was | Wohin |
| --- | --- |
| Daten, Bilder, Filme und Töne aus Dateien, Protokolldateien, Uhrzeit und Datum | zweiter Teil, eigenes Dokument, danach |
| Fenster, Zeichnen, Bedienoberfläche, Maus | im neuen Jahr; hier steht nur, dass `main` ein Bild annimmt |
| `:fallback`, Löcher, Baustellen, Fehler, was `system` annimmt | Paket „Löcher und Fehler“, das nebenan entsteht |
| Cues, Presets, Bindings, was `show` als Nachricht annimmt, `Fixture` mit Profil | Show-Engine (NK) |
| Tracker, NDI und Spout, Timecode, HTTP, WebSocket, Webseite, Laser, Motoren | spätere Pakete. Sie bringen neue Arten nach denselben Sätzen, keine neue Form |
| Ton erzeugen und zerlegen (`rms`, FFT, Hüllkurven), `Block` als Typ mit Operatoren | eigenes Paket zum Ton. Im ersten Bau hört Fugator und spielt Dateien ab (deine Karte vom 16.12., „Hören und abspielen, nicht erzeugen“). Hier steht nur, was `AudioIn` liefert und `AudioOut` annimmt |

**Stand.** `python model/spec.py run` hält an jeder Art außer `Pen`, an jeder Angabe eines Geräts, an `:to`, an `:on`, an einem `send` an eine Deklaration und an `output` (Kästen `library`, `sources` und `outputs`). 18 der 30 Dateien in `korpus/neu/` deklarieren ein Gerät oder eine `Venue`, 23 schreiben `output`.

**Womit ich gerechnet habe.** Das Modell kennt diese Geräte noch nicht; die Ergebnisse habe ich von Hand aus den Sätzen gerechnet. Vier davon habe ich nachgestellt, mit einer Island an der Stelle des Geräts (unter „Belege“). `main` rechnet mit 60 Hz. Im Drehbuch heißt `;; @ k`: nach k/120 Sekunden. Was dort geschieht, sieht `main` im ersten Tick danach: bei k = 2 in Tick 2, bei k = 6 in Tick 4 ([[ISLAND-03]], [[SRC-06]]). „F F W“ heißt falsch, falsch, wahr in den Ticks 0, 1, 2.

**So liest du es.** Nach ADR-0079 bekommt eine Karte, was man beim Schreiben oder auf der Bühne spürt, an einem Programm eines Szenarios oder des Korpus. Alles andere steht hier mit Empfehlung und Grund, und dein Merge entscheidet es; die Entscheidung nennt dann jeden Punkt einzeln (ADR-0047 Satz 4).

**Zusagen.** [[ZS-10]] (Noch einmal gleich): Was ein Gerät liefert und sein Status sind Eingänge des Ticks ([[ISLAND-35]] nennt „Werte und Status von Geräten und Quellen“) und stehen im Journal; ein Replay fragt kein Gerät. [[ZS-19]] (Nie im selben Tick) und [[ZS-25]] (Einmal und nie verloren): Der Status kommt an wie eine Nachricht, und was ein Gerät liefert, wird zugestellt wie bisher. Verloren geht nur, was vor dem Gerät liegt: eine Nachricht, die nicht zum Typ passt (P2), oder eine, die während eines Ausfalls hinausginge (P12); beides ist nie eine Nachricht zwischen Islands. [[ZS-26]] bis [[ZS-29]] (Swap und Neustart): Ein Gerät gehört dem Host und bleibt beim Swap offen (E18 Regel 2), also ändert sich weder sein letzter Wert noch sein Status. Die Gesetze [[ZS-20]] bis [[ZS-24]] rechnen ohne Drehbuch; dort liest `ok?` in jedem Tick dasselbe, und `age` ist eine reine Funktion der Zeit wie `now`.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Karte | Programm von der Bühne | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| F1 Wo steht, was ein Sensor liefert? | **K1** | SZ-05 `(OscIn sensor :port 9000)`, `(abstand Float :from sensor …)` | A: Ein Tippfehler im Namen ist ein Fehler im Text. B: Er ist keiner, und es kommt nie etwas an. C: eine zweite Deklaration | [[SRC-01]], [[SRC-02]]; unter B zu ändern |
| F2 Was liest man vor dem ersten Wert? | **K2** | SZ-05, `abstand` ohne `:init` | A: Fehler, bis ein Startwert dasteht. B: 0.0, also steht beim Einschalten jemand am Sensor | [[PORT-08]]; NE1 Punkt 2 |
| F3 Was sagt `(ok? sensor)`, wenn der Sensor schweigt? | **K3** | SZ-05 bei 1:00, 20 s Schweigen | A: mit `:timeout 2.0` falsch, ohne wahr. B: immer wahr. C: nach 1 s falsch, auch bei jeder Taste | NE1 Punkt 2 |
| F4 Was wird aus einer gehaltenen Taste, wenn das Gerät verschwindet? | **K4** | SZ-02, Keyboard | A: Der Ton klingt aus. B: Er steht, bis jemand das Programm neu startet | keiner |
| F5 Wie schreibt man Licht hinaus? | **K5** | SZ-07 Zeile 84 | A: `output` wie beim Bild. B: `send` wie bei einer Nachricht; zwei Stellen dürfen dieselbe Lampe steuern, und sie flackert | [[PORT-13]], 6.3 |
| F6 Wo steht, welche Lampe auf welchem Kanal liegt? | **K6** | SZ-07, 09-licht | A: oben, einmal, mit Namen. B: als Zahl an jeder Stelle. C: jede Lampe eine Deklaration | [[PORT-13]]: „der Name eines Ziels“ |
| F7 Was tut ein Bild, das nicht auf den Beamer passt? | **K7** | SZ-08 Zeile 47 | A: Balken. B: abgeschnitten. C: verzerrt | [[RASTER-27]] nennt die drei, keine Vorgabe |
| F8 Woher kommen die Werte, wenn kein Gerät da ist? | **K8** | SZ-05 zu Hause | A: Zeilen am Ende der Datei. B: ein Ausdruck an der Deklaration | ADR-0091 (nur für das Modell) |
| F9 Ein Taster schickt 1 und 0: ein Go oder zwei? | **K9** | SZ-07, 19:05 „Go“ | A: Standby. B: Standby und gleich darauf die Show | keiner |
| W1 bis W6 | keine | | Konflikte, die entschiedener Text oder die Karten beantworten, und Wurzeln, die kein Programm der Bühne trennt | jeweils genannt |
| P1 bis P18, T1 bis T3, Z1 bis Z9 | keine | | kleine Fragen, Werkzeuge, Folgerungen | |

An zwei Punkten ohne Karte zweifle ich, ob man sie spürt: P12 (Nachrichten während eines Ausfalls) und P16 (Raten beim Senden). Im Korpus sendet nur `34-protokolle` Nachrichten hinaus, und kein Szenario. Willst du für einen eine Karte, sag es.

## Was schon gilt

| Was gilt | Quelle | Regeln auf `main` |
| --- | --- | --- |
| Geräte sind Deklarationen, „sie gehören dem Host und sprechen mit Islands über Ports“ | `kern.md` 1.4 | [[SRC-01]] |
| „Ein Gerät hat benannte Ausgänge; welche und mit welchem Typ, sagt seine Art, auch mit einer Angabe, die den Typ bestimmt.“ | ADR-0090, deine Karte K1 vom 17.12. | [[SRC-01]], [[SRC-02]] |
| „Fehlt einer Geräte-Deklaration eine Angabe, die nur den Host betrifft (Adresse, Port, Pfad), ist das Gerät "nicht eingerichtet" und für das Programm ein Gerät, das nicht da ist; fehlt eine Angabe, die den Typ bestimmt, ist die Deklaration eine Baustelle.“ | `kern.md` 1.4 | keine |
| „Eine Quelle liefert immer einen Wert, nämlich den letzten, sonst ihren Ersatz (`:else` an der Deklaration oder am Lesen), sonst den neutralen ihres Typs (durchsichtiges Bild, Stille, keine Events). Daneben liefert sie ihren Status als Wert: `(ok? q)`, `(ready? q)`, `(age q)`.“ | `ne-abschluss.md` NE1 Punkt 2 | [[PORT-08]] zitiert es |
| „Eine Quelle liefert einen gültigen Wert (kein NaN, kein Inf) in ihrer deklarierten Größe und sagt Abweichungen im Status“ | `kern.md` 10.3, NG | keine |
| „Ein Event oder Wert eines Geräts trägt die Zeit, zu der das Gerät es liefert, und wird zugestellt wie eine Nachricht.“ | ADR-0090 | [[SRC-06]] |
| `(age q)` ist das Alter einer Quelle und eine `Duration` | deine Karten 2 und 3 vom 22.12. zum Paket „Operatoren mit Zustand“ (Pull Request 380, noch nicht auf `main`) | keine |
| Ein Neuöffnen „sieht für das Programm aus wie Ausfall und Wiederkehr“; „Ein fehlendes Gerät blockiert keinen Swap.“ | E18 Regeln 3 und 4 | keine |
| Ohne neuen Wert hält ein Bild sein letztes und ist vorher schwarz; Licht über DMX „weiter senden mit dem letzten Wert, ohne Ende“; „Klang hält nie“; OSC und MIDI-Befehle „nichts senden“; Laser und Motoren müssen einen sicheren Zustand nennen | `ne-abschluss.md` 6.3 | keine |
| „Mehrere Schreiber sind an einem Wert-Port ein Fehler und an einem Event-Port erlaubt.“ | ADR-0080 | [[PORT-10]], [[PORT-11]] |
| `send`, `output` und `emit` haben den Typ `Unit`; ein `output` in einem `every-when` gibt einen Hinweis | ADR-0098, ADR-0041 | [[EFFECT-19]], [[EFFECT-11]] |
| „Umgerechnet wird nur am Ausgang, mit `:fit :stretch\|:contain\|:cover`.“ | E9 Regel 12 | [[RASTER-27]] |
| Ein Drehbuch aus Zeilen `;; @ k …` ist im Modell die ganze Außenwelt | ADR-0091 | 72-sources |

Ich frage nichts davon noch einmal.

## Wurzeln und Konflikte mit Karte

### F1 Wo steht, was ein Sensor liefert? (K1)

**Warum es offen ist.** Ein Mikrofon weiß selbst, was es liefert. Ein OSC-Sender oder ein Arduino am USB-Kabel nicht: Er schickt Zahlen, und was sie heißen, weiß nur, wer das Programm schreibt. [[SRC-01]] sagt, die Art lege Namen und Typ fest, „auch mit einer Angabe, die den Typ bestimmt“. Wie diese Angabe aussieht, sagt kein Text. Der Korpus schreibt es auf zwei Arten: SZ-05 und SZ-07 nennen den Typ nur am Leser, `34-protokolle` in einer eigenen Deklaration `OscRoutes`.

**Antworten.**

- **A (Empfehlung) In der Deklaration, unter `:out`, wie im Kopf einer Island.**

  ```fuga
  (OscIn sensor :port 9000
    :out [(abstand Float :at "/abstand" :init 3.0)])
  (< (port sensor abstand) 1.0)
  ```

- **B Am Leser.** `(OscIn sensor :port 9000)` sagt nichts über den Inhalt. Wer `(abstand Float :from sensor :init 3.0)` schreibt, liest die Adresse `/abstand` als Zahl.
- **C In einer zweiten Deklaration,** wie `34-protokolle`:

  ```fuga
  (OscIn sensor :port 9000)
  (OscRoutes sensor
    (Route "/abstand" [Float] (fn [x] (Abstand x))))
  ```

**An den Programmen.**

| | A | B | C |
| --- | --- | --- | --- |
| SZ-05, wie es dasteht | `sensor` bekommt `:out`; der Eingang bleibt | läuft | bekommt ein Enum, Routen und ein `match` |
| `(port sensor abstnad)`, ein Tippfehler | `E-PORT-03`: `sensor` hat keinen Ausgang `abstnad` | kein Fehler, es kommt nie etwas an | wie A |
| `(port sensor abstand)` in `main`, ohne Kopf | liest eine Zahl | geht nicht: Es steht kein Typ da | geht |
| SZ-07, sieben Befehle vom Pult als ein Enum | ein Eintrag `(op (Events OpCmd) :at "/pult")` (N4) | geht nicht: Wie wird aus der Nachricht ein Fall? | sieben Routen |

**Grund für A.** Eine Stelle sagt, was kommt, und der Prüfer hilft beim Lesen. Die Schreibweise kennt man vom Kopf einer Island. C kann mehr: Es rechnet eine Nachricht mit einer Funktion um und liest Zahlen aus der Adresse, wie `/blob/7/pos`. Das braucht keine der acht Installationen, und es kann später an einen Eintrag dazukommen. B ist am kürzesten, ändert aber [[SRC-01]] und [[SRC-02]].

**Sätze unter A:** N1 bis N9. Unter B: „Ein Eingang `(n Typ :from g)` an einem Gerät der Art `OscIn` liest die Nachrichten mit der Adresse `/n` als `Typ`.“ Unter C: „`(OscRoutes g (Route adresse typen f) …)` macht aus jeder Nachricht von `g` mit dieser Adresse das Event, das `f` gibt.“

**Beispiel unter A**, im Drehbuch der Wert, den das Gerät liefert:

```fuga
(OscIn sensor :port 9000
  :out [(abstand Float :at "/abstand" :init 3.0)])
(< (port sensor abstand) 1.0)
;; @ 2 sensor abstand 0.8
```

F F W W W: Bis Tick 1 gilt 3.0, ab Tick 2 die gemessene 0.8. Unter B hält das Programm nichts fest, was `abstand` ist, und `port` ist ein Fehler; mit einem Eingang in einer Island ergibt es dasselbe.

### F2 Was liest man vor dem ersten Wert? (K2)

**Warum es offen ist.** Das Programm läuft, der Sensor hat sich noch nicht gemeldet. NE1 Punkt 2 nennt den „neutralen“ Wert des Typs und zählt auf: „durchsichtiges Bild, Stille, keine Events“. Eine Zahl steht nicht dabei, denn eine neutrale gibt es nicht: 0.0 heißt bei einem Abstandssensor, dass jemand direkt davor steht. [[PORT-08]] sagt dazu nur, dass der Fehler eines Ports ohne Startwert an Geräten nicht gilt.

**Antworten.**

- **A (Empfehlung) Der Startwert muss dastehen,** wie an einer Island: an `:out` oder am Leser, sonst `E-PORT-02`. Das gilt für Ausgänge, die die Deklaration selbst nennt (F1 A). Mikrofon, Tasten und Kamera bringen ihren Startwert mit: still, nichts gedrückt, durchsichtig (N23).
- **B Es gilt 0.0,** falsch, der leere Text; niemand muss etwas hinschreiben.

**Am Programm der Bühne.** SZ-05 zählt Besucher, die näher als 1 m kommen, und schreibt heute `:init 3.0` dazu. Ohne diese Angabe:

```fuga
(OscIn sensor :port 9000 :out [(abstand Float)])
(< (port sensor abstand) 1.0)
;; @ 6 sensor abstand 3.0
```

| | A | B |
| --- | --- | --- |
| dieses Programm | `E-PORT-02` in Zeile 2 | W W W W F F: Beim Einschalten steht für das Programm jemand direkt am Sensor. In SZ-05 leuchten die Funken bis zu 2 s lang voll auf, obwohl niemand da ist |
| mit `(abstand Float :init 3.0)` | F F F F F F | F F F F F F |

**Grund für A.** Der Fehler unter B kommt an jedem Morgen beim Einschalten, und zu Hause sieht man ihn nicht, weil der Sensor dort schon läuft. Unter A kostet es ein Wort, und die Regel ist die von Islands. **Gegenposition.** A nimmt [[PORT-08]] für diese Ausgänge zurück, das du am 11.12. mit ADR-0056 entschieden hast. Die Begründung dort war NE1 Punkt 2, und dessen Beispiele treffen auf Zahlen nicht zu.

**Sätze:** N11 (unter B entfällt er, und N23 bekommt „Zahlen beginnen bei 0, `Bool` bei falsch, `String` leer“).

### F3 Was sagt `(ok? sensor)`, wenn der Sensor schweigt? (K3)

**Warum es offen ist.** NE1 Punkt 2 nennt `ok?`, `ready?` und das Alter; was sie sagen, „gehört zu NG“. Bei einer Kamera merkt der Rechner, dass das Kabel ab ist. Bei OSC merkt er es nicht: Der Port ist offen, ob jemand sendet oder nicht.

**Antworten.**

- **A (Empfehlung) `ok?` sagt, ob das Gerät erreichbar ist, und mit `:timeout` auch, ob es noch spricht.** `(OscIn sensor … :timeout 2.0)` heißt: Kommt zwei Sekunden lang nichts, ist `(ok? sensor)` falsch, bis wieder etwas kommt. Ohne `:timeout` zählt nur, ob der Host das Gerät offen hat.
- **B `ok?` sagt nur, ob der Host das Gerät offen hat.** Wer Schweigen meint, rechnet mit `age`, wie SZ-05 heute.
- **C Jede Quelle, die eine Sekunde schweigt, ist nicht ok.** Wer mehr oder weniger will, schreibt es dazu.

**Am Programm der Bühne.** In SZ-05 schweigt der Sensor ab 1:00 für 20 s; „nach 2 s gilt „niemand nah“, nicht der letzte Wert“.

| | A | B | C |
| --- | --- | --- | --- |
| `(ok? sensor)` ab 1:02, ohne Angabe | wahr | wahr | falsch, seit 1:01 |
| `(ok? sensor)` ab 1:02, mit `:timeout 2.0` | falsch | die Angabe gibt es nicht | falsch |
| SZ-05 Zeile 21, `(< 2.0 (seconds (age sensor)))` | bleibt richtig | bleibt richtig | bleibt richtig |
| ein Taster oder ein Keyboard, das niemand anfasst | ok | ok | nach einer Sekunde nicht ok, bis jemand drückt |

**Beispiel**, mit einer kurzen Zeit, damit man es in wenigen Ticks sieht:

```fuga
(OscIn sensor :port 9000 :timeout 0.06
  :out [(abstand Float :init 3.0)])
(ok? sensor)
;; @ 2 sensor abstand 0.8
```

Unter A: F F W W W F F. Vor der ersten Nachricht hat der Sensor noch nie gesprochen; in Tick 5 ist die Nachricht 4/60 s alt, also älter als 0,06 s. Ohne `:timeout` unter A und B: W in jedem Tick.

**Grund für A.** Man sagt einmal oben, was „weg“ heißt, und liest überall dasselbe `ok?`. C ist bei allem falsch, das nur ab und zu spricht. B ist A ohne die Angabe; man schreibt die Zeit dann an jede Stelle, die fragt.

**Sätze:** N30 bis N36; unter B entfällt N31, unter C lautet er „Ohne `:timeout` gilt eine Sekunde.“

### F4 Was wird aus einer gehaltenen Taste, wenn das Gerät verschwindet? (K4)

**Warum es offen ist.** In SZ-02 spielt jemand eine Taste, und in diesem Moment rutscht das Kabel heraus. Das Keyboard kann das Loslassen nicht mehr melden. Für Ausgänge ist der Fall entschieden: gehaltene MIDI-Noten, „nach kurzer Zeit "alle Noten aus"“ (6.3 Punkt 7). Für Eingänge sagt es kein Text.

**Antworten.**

- **A (Empfehlung) Das Gerät lässt los.** Verschwindet es, liefert der Host für alles, was gehalten war, das Loslassen: jede MIDI-Note, Taste, Berührung und jeden Taster.
- **B Es kommt nichts.** Das Programm muss selbst auf `ok?` achten.

**Am Programm der Bühne.** SZ-02 zählt mit, wie viele Tasten offen sind, und spielt, solange es mehr als null sind. Gekürzt:

```fuga
(MidiIn tasten :device "Keystation")
(let [offen (fold (prev offen 0) (port tasten notes)
              (fn [n e] (match e
                ((NoteOn _ _) (+ n 1))
                ((NoteOff _)  (max 0 (- n 1))))))]
  offen)
;; @ 2 tasten notes (NoteOn 60 0.9)
;; @ 6 tasten :gone
```

| | `offen` in den Ticks 0 bis 6 | im Saal |
| --- | --- | --- |
| A | 0 0 1 1 0 0 0 | Der Ton klingt in 0,4 s aus |
| B | 0 0 1 1 1 1 1 | Der Ton steht. Auch nach dem Einstecken bleibt `offen` um eins zu hoch, und er steht, bis jemand das Programm neu startet |

**Grund für A.** Ein Programm, das An und Aus zählt, bleibt damit immer richtig, ohne dass es an den Ausfall denkt. Der Preis: Das Journal enthält ein Loslassen, das niemand getan hat. Wer es unterscheiden will, liest `ok?`.

**Sätze:** N28 und N29; unter B entfallen beide.

### F5 Wie schreibt man Licht hinaus? (K5)

**Warum es offen ist.** `kern.md` 1.3 nennt `send`, `output` und `Save` als Wirkungen und sagt nicht, welche wohin gehört. Der Korpus gibt Bilder mit `output` aus, den Ton einmal mit `output` und dreimal mit `:to`, und Licht viermal mit `send`: `(send (dmx-level (port ablauf licht)) -> saal)`.

**Antworten.**

- **A (Empfehlung) `output` sagt, wie ein Ausgang jetzt aussieht oder klingt: Bild, Ton, Licht. `send` schickt eine Nachricht: OSC, MIDI.** SZ-07 Zeile 84 wird `(output saal.licht (port ablauf licht))`.
- **B `output` nur für Bilder,** alles andere mit `send`, wie der Korpus.

**Am Programm der Bühne.** Schreiben ein zweiter Teil des Programms und `main` dieselbe Lampe, etwa ein Blitz zur Musik in SZ-07:

```fuga
(DmxOut saal :universe 1 :in [(licht Float :at 1)])
(defisland blitz :tick 60 (output saal.licht 1.0))
(output saal.licht 0.3)
```

| | A | B |
| --- | --- | --- |
| dieses Programm (unter B mit `send`) | `E-PORT-01`: zwei Stellen geben an dieselbe Lampe aus | gültig: Nachrichten dürfen viele senden ([[PORT-10]]). Die Lampe bekommt 60-mal je Sekunde 1.0 und 0.3; was sie zeigt, hängt daran, was zuletzt kam, und mit zwei verschiedenen Takten flackert sie |
| SZ-04, SZ-07, SZ-09, SZ-11 | je eine Zeile ändert sich | bleiben |
| `(output main bild)` und das Licht daneben | dieselbe Form | zwei Formen |

**Grund für A.** Bild und Licht sind dasselbe: ein Zustand, der gilt, bis ein neuer kommt. So steht es für Geräte schon in 6.3 („Strom mit Zustand: Bild nach außen (NDI, Spout), DMX“). Eine Nachricht wie „Go“ ist etwas anderes: Zweimal geschickt sind zwei. **Gegenposition.** B lässt vier Szenarien, wie sie sind, und [[EFFECT-11]] warnt unter A auch bei einer Lampe, die nur jeden zweiten Tick geschrieben wird. Das ist ein Hinweis, kein Fehler.

**Sätze unter A:** N42 bis N45, N51 bis N54, N67 und N68. Unter B heißt N42 „`(output a x)` legt fest, welches Bild der Ausgang `a` zeigt“, und dazu kommt „Ein Gerät der Art `DmxOut` nimmt mit `send` Werte an seinen Einträgen an“.

### F6 Wo steht, welche Lampe auf welchem Kanal liegt? (K6)

**Warum es offen ist.** DMX kennt nur Nummern: 512 Kanäle, je 0 bis 255. Der Korpus schreibt `(dmx-level hell)` und lässt offen, welche Lampe gemeint ist. `09-licht` nennt Lampen beim Namen, `par.dimmer` und `par.color`; dort erzeugt ein Profil des Herstellers diese Namen, und das bringt die Show-Engine.

**Antworten.**

- **A (Empfehlung) In der Deklaration, unter `:in`, mit Namen.** Das ist das Gegenstück zu `:out` aus F1.

  ```fuga
  (DmxOut licht :universe 1
    :in [(front Float :at 1) (wand Color :at 4)])
  (output licht.front 0.8)
  (output licht.wand (rgb 1.0 0.5 0.2))
  ```

- **B Im Programm, mit Nummern.** `(output licht (dmx {1 0.8 4 1.0 5 0.5 6 0.2}))`.
- **C Jede Lampe ist eine Deklaration.** `(DmxOut front :universe 1 :at 1 :type Float)`, dann `(output front 0.8)`.

**An den Programmen.**

| | A | B | C |
| --- | --- | --- | --- |
| Die Frontlampe hängt auf Tour an Kanal 101 | eine Zahl oben | jede Stelle im Programm | eine Zahl oben |
| `(output licht.frnt 0.8)`, ein Tippfehler | `E-PORT-04` | aus 4 wird 41: Eine andere Lampe geht an | `E-PORT-04` |
| SZ-07, eine Lampe im Saal | `(output saal.licht x)` | `(output saal (dmx {1 x}))` | `(output saal x)` |
| zwölf Lampen (`09-licht`) | zwölf Einträge an einem Gerät | zwölf Nummern an jeder Stelle | zwölf Deklarationen mit demselben Universum |

**Grund für A.** Man denkt in Lampen, nicht in Kanälen, und `licht.front` liest sich wie `par.dimmer` in `09-licht`; bringt die Show-Engine Profile, bleibt die Schreibweise. C ist bei einer Lampe am kürzesten.

**Sätze:** N55 bis N62; unter B statt ihrer „`(dmx {k x …})` legt den Kanal `k` auf `x`; Kanäle, die es nicht nennt, sind 0“, unter C „Ein Gerät der Art `DmxOut` steht für eine Lampe; `:at` nennt ihren ersten Kanal, `:type` ihren Typ.“

### F7 Was tut ein Bild, das nicht auf den Beamer passt? (K7)

**Warum es offen ist.** [[RASTER-27]] nennt `:stretch`, `:contain` und `:cover` am Ausgang, aber nicht, was ohne Angabe gilt. In SZ-08 schreibt Zeile 49 `:fit :stretch` an den dritten Beamer, Zeile 47 und 48 schreiben nichts.

**Am Programm der Bühne.** Ein Bild in 1920 × 1080 (ein Film, eine Kamera) auf einem Beamer mit 1920 × 1200, dem üblichen Format für Vorträge; in SZ-08 meldet sich so ein Beamer bei 40 s.

| | auf der Wand |
| --- | --- |
| **A (Empfehlung) `:contain`** | das ganze Bild, oben und unten je 60 Zeilen Schwarz |
| **B `:cover`** | die ganze Fläche voll, links und rechts fehlen vom Bild je 5 % |
| **C `:stretch`** | die ganze Fläche voll, alles 11 % höher: Aus einem Kreis wird ein Ei |

Ein Bild, das mit `(rel 1.0)` gerechnet ist, hat die Größe des ersten Ausgangs ([[RASTER-16]]) und passt immer; die Frage stellt sich bei Kamera, Film und beim zweiten Beamer.

**Grund für A.** Es verliert nichts und verfälscht nichts, und wer die Balken sieht, weiß, was fehlt: `:fit :cover`. B ist auf der Bühne oft das, was man will, schneidet aber still etwas ab, vielleicht eine Zeile Text.

**Satz:** N50 mit `:contain`, unter B mit `:cover`, unter C mit `:stretch`.

### F8 Woher kommen die Werte, wenn kein Gerät da ist? (K8)

**Warum es offen ist.** Man baut zu Hause, der Sensor hängt im Museum. Das Programm läuft ohne ihn: Es liest den Startwert, und `ok?` ist falsch. Man will aber sehen, was geschieht, wenn jemand kommt. In den Beispielen des Modells schreiben das die Zeilen `;; @ k …`; ADR-0091 hat sie als Werkzeug entschieden, nicht als Teil der Sprache. NE 8.2 kennt einen Trockenlauf „nach einem Drehbuch“ und lässt offen, wie man es schreibt.

**Antworten.**

- **A (Empfehlung) Dieselben Zeilen am Ende der Datei,** in der Engine wie im Modell. Die Zahl hinter `@` zählt 1/120 Sekunden:

  ```fuga
  (OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
  (< (port sensor abstand) 1.0)
  ;; @ 240 sensor abstand 0.8
  ;; @ 600 sensor abstand 2.5
  ;; @ 900 sensor :gone
  ```

  Nach 2 Sekunden steht jemand davor, nach 5 geht die Person, nach 7,5 fällt der Sensor aus. Die Engine nimmt die Zeilen nur, wenn man sie darum bittet; sonst sind sie Kommentar, und es gilt das Gerät.
- **B Ein Ersatz an der Deklaration.** `(OscIn sensor … :sim (+ 2.0 (sin (seconds now))))`: Ist das Gerät nicht da, rechnet dieser Ausdruck seinen Wert.

**An SZ-05 zu Hause.**

| | A | B |
| --- | --- | --- |
| was man schreibt | Zeilen mit Zeit und Wert | einen Ausdruck, der ohne Ende weiterläuft |
| den Ausfall proben | `;; @ 900 sensor :gone` | geht nicht: Der Ersatz läuft gerade dann |
| dieselbe Probe noch einmal, auch im Modell und über MCP | ja, Tick für Tick gleich | ja, im Modell erst mit eigenen Regeln |
| am Abend, wenn der Sensor ausfällt | der letzte Wert bleibt | die Wand zeigt erfundene Besucher, wenn jemand `:sim` stehen ließ |

**Grund für A.** Es gibt die Zeilen schon, eine Probe ist zugleich ein Test, und im Programm steht nichts, was in der Show stört. Regler zum Ziehen statt Zeilen kommen mit der Bedienoberfläche im neuen Jahr und schreiben dann solche Zeilen. **Gegenposition.** Eine Welle über zehn Minuten schreibt man mit Zeilen nicht gern; dafür nimmt man bis dahin ein `Control` mit `show`.

**Satz:** keiner der Sprache; T1 sagt, was die Werkzeuge lesen. Unter B: „`:sim x` liefert `x` in jedem Tick, in dem das Gerät nicht da ist.“

### F9 Ein Taster schickt 1 und 0: ein Go oder zwei? (K9)

**Warum es offen ist.** Taster auf einem Tablet (TouchOSC) und an vielen Pulten schicken zwei Nachrichten an dieselbe Adresse: `1` beim Drücken, `0` beim Loslassen. Ein Eintrag `(go (Events Unit) :at "/go")` hat keinen Platz für die Zahl. Zählt jede Nachricht?

**Antworten.**

- **A (Empfehlung) Die 0 zählt nicht.** Ein Druck ist ein Event.
- **B Jede Nachricht ist ein Event.** Wer nur das Drücken will, liest `(go (Events Float) :at "/go")` und prüft die Zahl.

**Am Programm der Bühne.** SZ-07, 19:05: Die Inspizienz drückt „Go“, aus „Aus“ wird „Standby“. Nach 25 ms lässt sie los.

```fuga
(defenum OpCmd (Go) (Stop))
(OscIn pult :port 8000 :out [(op (Events OpCmd) :at "/pult")])
(let [akt (fold (prev akt 0) (port pult op)
            (fn [n c] (match c ((Go) (+ n 1)) ((Stop) 0))))]
  akt)
```

Das Pult schickt `/pult/Go 1` bei k = 2 und `/pult/Go 0` bei k = 5.

| | `akt` in den Ticks 0 bis 5 | im Saal |
| --- | --- | --- |
| A | 0 0 1 1 1 1 | Standby |
| B | 0 0 1 2 2 2 | Standby, und beim Loslassen läuft die Show los, 25 Minuten zu früh |

**Grund für A.** So arbeiten Taster, und unter B merkt man es erst, wenn man mit dem echten Tablet probt. **Gegenposition.** Ein Sender, der mit „Go 0“ etwas meint, wird unter A nicht gehört; er bekommt `(Events Float)`.

**Satz:** N10; unter B: „An einem Eintrag vom Typ `(Events Unit)` ist jede Nachricht ein Event.“

## Wurzeln und Konflikte ohne Karte

**W1 `:init` oder `:else` an einer Quelle.** NE1 Punkt 2 nennt den Ersatz `:else`, „an der Deklaration oder am Lesen“. An Ports heißt derselbe Wert `:init` ([[PORT-07]], N11 in `korpus/befunde.md`), und SZ-05 schreibt `(abstand Float :from sensor :init 3.0)`. Weil eine Quelle nach dem ersten Wert immer ihren letzten behält, sagen beide dasselbe: was vorher gilt. Empfehlung: An Ausgängen, die man mit `port` oder `:from` liest, heißt es `:init`. `:else` bleibt an Operatoren, die eine Datei lesen, wie `(play film :else …)`, und kommt mit dem zweiten Teil. Kein Programm des Korpus schreibt `:else` an einem Port, also bekommt keines einen Fehler.

**W2 Ein Name, den niemand deklariert.** `(port sensr abstand)` hält heute am Kasten `sources`: „Er kann ein Gerät einer anderen Art oder eine Deklaration nennen“ ([[PORT-18]]). `nd-abschluss.md`, Zeile 379, sagt: „Liest ein Programm etwas, das es nicht gibt, ist das ein Fehler beim Übersetzen“. Mit den Arten dieses Pakets gibt es den Grund zum Warten nicht mehr. Empfehlung: `E-PORT-03`, mit `port` wie mit `:from`; kann der Name aus einem Modul kommen, das nicht im Programm steht, bleibt der Halt ([[MOD-52]]). Das trifft entschiedene Beispiele, die eine Quelle lesen, ohne sie zu deklarieren (ADR-0090, P7, zählte 16; heute halten 33 Beispiele in 24 Notizen am Kasten `sources`, auch aus anderen Gründen). Der Bau gibt ihnen eine Deklaration und nennt jedes unter „For Johannes“; ihre Sätze ändern sich nicht. `15-strich-leben` und `16-abend` lesen `tablet`, `ui` und `pult` ohne Deklaration und bekommen eine.

**W3 Ein Ziel aus zwei Teilen.** [[PORT-13]]: „Hinter `->` steht der Name eines Ziels“, und ein Punkt darin ist heute `E-FORM-03`. `licht.front` (F6 A) und `:to licht.front` brauchen ihn. Empfehlung: An den drei Stellen, die ein Ziel nennen (hinter `->`, hinter `:to`, als erstes Argument von `output`), darf auch `gerät.eintrag` stehen. Das erweitert [[PORT-13]] und nimmt nichts zurück: Kein gültiges Programm ändert sich. Ein Name verdeckt auch ein solches Ziel nicht ([[PORT-14]]).

**W4 Ein `:to` ist kein zweiter Weg.** SZ-02 schreibt `:out [(audio Stereo :to boxen)]` und sendet an `audio`; SZ-07 schreibt `(output speakers …)`. Empfehlung: Beides ist dasselbe. Ein Ausgang mit `:to a` gibt an `a` aus, was die Island an ihn sendet. [[PORT-10]] und [[PORT-11]] verbieten den zweiten Schreiber damit für beide Wege zugleich.

**W5 Was fehlt, ist kein Fehler.** Ein Sensor ohne `:out` und ein `DmxOut` ohne `:in` haben keinen Typ. `kern.md` 1.4 nennt das eine Baustelle, keinen Fehler: Was sie liest, wartet. Was eine Baustelle im Modell tut, bringt „Löcher und Fehler“. Empfehlung: Bis dahin hält das Modell an einem `OscIn` und `Serial` ohne `:out` und an einem `DmxOut` ohne `:in` an (Kasten). Ein eigener Fehler dafür widerspräche dem entschiedenen Text.

**W6 Eigene Operatoren je Gerät fallen weg.** Der Korpus liest `(texture kamera)`, `(level mic)`, und schreibt `(dmx-level x)`. Nach deiner Karte K1 vom 17.12. liest man ein Gerät über seine Ausgänge. Empfehlung: `(port kamera image)`, `(port mic level)`; `texture`, `level` und `dmx-level` kommen nicht in die Bibliothek. Im Korpus ändern sich SZ-04, SZ-06, SZ-07, SZ-09, SZ-10-konzerttour, SZ-11 und SZ-12, je ein bis zwei Zeilen; `(texture film)` in SZ-08 gehört zum zweiten Teil.

## Kleine Fragen

**P1 Welche Typen ein Eintrag haben darf.** Empfehlung: `Float`, `Int`, `Bool`, `String`, `Vec2`, `Vec3`, `Color`, ein Record oder Enum aus solchen Feldern, eine Liste davon, und `Events` von jedem davon oder von `Unit`. Was es über das Kabel nicht gibt, etwa ein Bild oder eine Kurve, ist `E-GERAET-02`. Vorbild: die Typen von OSC und einer Zeile Text. Sätze N6 und N7.

**P2 Eine Nachricht, die nicht passt.** `/abstand "kaputt"` an einem `Float`. Empfehlung: Sie zählt nicht, der letzte Wert bleibt, und `system` meldet es als Warnung an das Gerät, wie NE Abschnitt 9 es für alles vorsieht, was außerhalb schiefgeht. Eine ganze Zahl an einer Stelle für `Float` passt; viele Sender schicken `1` statt `1.0`, und an einem `Float`-Port ist die 1 nach deiner Karte zu NR-136 auch im Programm 1.0. Umgekehrt passt `1.5` nicht an `Int`. Sätze N8 und N9.

**P3 Eine Zeile vom Arduino.** Empfehlung: `Serial` liest Zeilen. Getrennt wird durch Komma, Semikolon, Tabulator oder Leerzeichen, der erste Wert gehört zum ersten Eintrag. `Serial.println` und zwei `Serial.print` mit Komma dazwischen genügen auf der anderen Seite. Eine Zeile mit zu wenigen oder zu vielen Werten passt nicht (P2). In die andere Richtung nimmt es Zeilen als Text. Sätze N5 und N66.

**P4 Was das Mikrofon liefert.** Empfehlung: `level`, die Lautstärke von 0.0 bis 1.0, und `audio`, die Samples. `level` ist die Wurzel aus dem Mittel der Quadrate der Samples, die seit dem vorigen Wert kamen; der Host liefert ihn 120-mal je Sekunde, wie `show`. Bei mehreren Kanälen zählt der lauteste. `audio` liest eine Island im Sample-Takt Sample für Sample, als `Float` bei einem Kanal und `Stereo` bei zweien; eine Island im Block-Takt liest es als `(Block Float n)`, wie `04-audio` und `i01` (Typ mit Größe: ADR-0063, F3). Geglättet wird nicht, wie bei einem Control ([[PORT-28]]). Sätze N12, N13 und N47.

**P5 Tasten, Taster, Finger: dreimal dieselben Wörter.** Der Korpus nennt sie `gedrueckt`, `down`, `unten`, `tipp`, `finger` und `touches`. Empfehlung: `pressed` und `released` als Events und `held` für das, was gerade gehalten wird, an `Keyboard`, `Touch` und `Gpio` gleich. Eine Taste ist ein `String` mit dem Namen, den Browser dafür haben (`"a"`, `"Enter"`, `"ArrowUp"`); dazu liefert `Keyboard` `text`, was man tippt, mit Umlauten und Emoji. Sätze N17 bis N20 und N25.

**P6 Wo ein Finger ist.** Empfehlung: in der Welt, die die Kamera ohne Angabe zeigt, die Mitte bei (0, 0), y nach oben, wie beim Stift (ADR-0094, Z5). So liegt, was man an `t.pos` zeichnet, unter dem Finger. `:output` nennt die Fläche, ohne Angabe ist es `main`. Satz N21.

**P7 MIDI.** Empfehlung: `notes` mit `(NoteOn note velocity)` und `(NoteOff note)` in einem Port, damit ihre Reihenfolge bleibt; `controls` mit `(ControlChange number value)`. Stärke und Reglerwert gehen von 0.0 bis 1.0, Noten von 0 bis 127. Ein `NoteOn` mit Stärke 0 ist ein `NoteOff`, wie der MIDI-Standard es meint. `:channel k` hört nur einen Kanal, ohne Angabe alle. Ein Regler, der ein `Control` bewegt, ist ein Binding und gehört zur Show-Engine. Sätze N14 bis N16, N24, N25 und N65.

**P8 Kamera.** Empfehlung: ein Ausgang `image`, ein Raster aus `Color` in der Größe, die die Kamera liefert; vor dem ersten Bild durchsichtig und so groß wie der erste Ausgang. `:size` und `:fps` sind Wünsche an das Gerät und ändern den Typ nicht. Fällt sie aus, steht ihr letztes Bild (NE 5.2b), und SZ-07 malt mit `(ok? kamera)` ohne sie weiter. Sätze N22 und N23.

**P9 `ready?`.** Empfehlung: wahr, sobald die Quelle einmal geliefert hat, und dann für immer; `ok?` kann danach wieder falsch werden. Satz N32.

**P10 `age` vor der ersten Nachricht.** Eine unendliche Dauer gibt es nicht ([[TIME-02]]), und eine Quelle liefert kein Unendlich. Empfehlung: Es zählt die Zeit, seit das Gerät im Programm steht. Wer sichergehen will, fragt dazu `ready?`; mit dem Startwert aus K2 A braucht man es selten. Sätze N33 und N34.

**P11 Status eines Ausgabegeräts.** Empfehlung: `(ok? licht)` sagt, ob der Host das Gerät offen hat. `ready?` und `age` gibt es nur an Geräten, die etwas liefern. Sätze N30 und N35.

**P12 Ein Ausgabegerät fehlt.** Empfehlung: Das Programm rechnet genau dasselbe. Kommt das Gerät wieder, bekommt es sofort den jetzigen Stand von Bild und Licht; Nachrichten aus der Zwischenzeit sind verloren und kommen nicht nach. Grund: Ein „Go“ von vor zwei Minuten, das nach dem Neustart des Tonrechners ankommt, ist schlimmer als keines. Sätze N69 bis N71.

**P13 Von 0.8 zu DMX.** Empfehlung: `Float` von 0.0 bis 1.0 wird ein Kanal, `(round-int (* 255.0 x))`, darunter 0, darüber 255. `Color` belegt drei Kanäle, rot, grün, blau, mit ihren Zahlen, wie sie sind ([[RASTER-53]]: linear). `Int` ist der rohe Wert 0 bis 255. 0.5 wird 128 ([[LIB-22]]). Lampen mit Weiß, mit 16 Bit oder einer Kurve kommen mit den Profilen. Sätze N57 bis N61.

**P14 Zwei Einträge auf einem Kanal.** Empfehlung: `E-GERAET-02`, ebenso ein Kanal außerhalb von 1 bis 512. Zwei Deklarationen, die dasselbe Gerät öffnen, sind nach E18 Regel 2 „ein Fehler beim Übersetzen“; er bekommt den Code `E-GERAET-04`. Sätze N62 und N39.

**P15 Welche Bilder ein Ausgang annimmt.** Empfehlung: ein Raster aus `Color` mit zwei Achsen; alles andere ist `E-TYP-09`. Ein Raster aus `Float` schreibt man als `(rgb v v v)`. Was durchsichtig ist, ist auf der Wand schwarz: Ein Beamer hat nichts dahinter. Wie die linearen Farben in die Werte des Beamers kommen, gehört zu den Fenstern und steht nicht hier. Sätze N46, N48 und N49.

**P16 Raten beim Senden.** `34-protokolle` schreibt `(OscOut qlab … :rate 30)` und fragt, was dann wegfällt (N34.3). Empfehlung: Jedes `send` ist eine Nachricht, keine fällt weg, und `:rate` kommt erst, wenn ein Szenario es braucht. Wer weniger senden will, schreibt `(when (changed? x) (send …))`. Bild und Licht holt sich das Gerät im eigenen Takt; dort ist nichts zu sagen. Grund: Eine Grenze, die Nachrichten streicht, streicht irgendwann ein „Go“. Sätze N63 und N64.

**P17 Angaben, die es nicht gibt, und Angaben, die fehlen.** `(OscIn sensor :prot 9000)`. Empfehlung: Eine Angabe, die die Art nicht kennt, ist `E-GERAET-01`. Fehlt eine, ohne die der Host das Gerät nicht öffnen kann, ist das Programm gültig (`kern.md` 1.4), und `check` gibt den Hinweis `W-HINWEIS-23`. Die Tabelle der Angaben steht unter N39. Sätze N37 und N38.

**P18 Was der Stift noch braucht.** Aus ADR-0094 und ADR-0105 kommen drei Reste hierher. Empfehlung: Die Lage des Stifts wird ein Satz (N72, dort als Z5 entschieden). `:fit (FitCurve :tolerance e)` heißt, dass der Host jedes Stück mit `(fit-curve xs :tolerance e)` macht (N73). Eine Zeit je Punkt, damit ein Strich in seinem Rhythmus noch einmal entsteht ([[NR-103]]), braucht keine Installation; die Frage bleibt offen, bis im neuen Jahr das Malen an der Reihe ist.

## Fragen an die Werkzeuge

**T1 Ausfall im Drehbuch.** Empfehlung: Zwei neue Zeilen, `;; @ k g :gone` und `;; @ k g :back`, für ein Gerät `g`. Ohne eine solche Zeile ist jedes eingerichtete Gerät von Anfang an da. Die Zeilen tragen Zeiten wie die anderen und kommen im ersten Tick danach an. Das ergänzt ADR-0091 und kommt in dieselbe Entscheidung wie K8. Unter K8 A liest die Engine die Zeilen mit demselben Leser wie ein Programm; der Vergleich mit dem Modell deckt sie ab (ADR-0054).

**T2 Ausgaben in Beispielen.** Empfehlung: `effects=` nennt sie wie ein `send`: `effects=0.8->saal.licht`. Ein Bild steht dort, wie `value=` es heute zeigt. Zwei `output` an denselben Ausgang stehen beide da; das Beispiel zeigt, was das Programm tut, nicht was die Wand zeigt.

**T3 Ton im Drehbuch.** `level` schreibt man wie jede Zahl. 48 000 Samples je Sekunde schreibt niemand; `audio` liefert im Modell Stille, und ein Beispiel, das Samples braucht, wartet auf das Paket zum Ton.

## Folgerungen zum Bestätigen

- **Z1** `(port g n)` und `(n Typ :from g)` lesen Geräte wie Islands ([[SRC-02]]); `:read :all` an einem Wert gibt alles, was seit dem vorigen Tick kam ([[PORT-03]]). Ein Eingang nennt den Typ noch einmal, und ein anderer ist nach deiner Karte zu NR-135 ein Typfehler (Pull Request 375).
- **Z2** Die Namen aus dem Korpus werden angepasst: `noten` zu `notes`, das eigene Enum `Note` in SZ-02 zu `NoteEvent`, `touches` und `finger` zu `held`, `bodies` bleibt für das Paket mit dem Tracker.
- **Z3** `:on` an einem Eingang (`36-bedienung`: `:from tisch :on :down`) entfällt; `pressed` ist ein eigener Ausgang. Kein anderes Programm schreibt `:on`. [[PORT-01]] zählt `:on` unter den Angaben auf, die ein Eingang kennt; der Satz bleibt, und an `:on` hält das Modell weiter an, bis ein Paket ihm eine Bedeutung gibt oder ihn streicht.
- **Z4** `(output speakers …)` in SZ-07 ist `E-PORT-04`, weil nichts `speakers` deklariert; der Bau schreibt `(AudioOut speakers …)` dazu.
- **Z5** Ein Gerät heißt nicht wie eine Island ([[MOD-15]]); Geräte stehen in der Ordnung der Sender nach ihrem Namen ([[SRC-07]]).
- **Z6** Nach einem Ausfall zählt, was das Gerät als Nächstes liefert. Was währenddessen geschah, ist verloren, auch Events (E18 Regel 3: „sieht für das Programm aus wie Ausfall und Wiederkehr“).
- **Z7** Kein Gerät hier ist im Sinn von 6.3 Punkt 7 gefährlich. An einem DMX-Kanal kann eine Nebelmaschine hängen; dann ist es Sache dessen, der sie anschließt, und `:fallback` kommt mit „Löcher und Fehler“.
- **Z8** In einem `defop` darf ein Operator an alles ausgeben und senden, was dieses Paket bringt ([[EFFECT-07]]: „an Deklarationen, die Nachrichten annehmen“). Für `output` sagt es der Satz nicht; `(output main x)` im Körper eines `defop` steht schon in [[EFFECT-22]].
- **Z9** In einem `every-when` darf man `ok?`, `ready?` und `age` lesen: Es sind Werte, keine Events ([[EVERY-09]]).

## Neuer Wortlaut

Die Sätze unter den Empfehlungen. Der Bau legt sie als Regeln ab, einen Satz je Regel: Geräte und Status ins neue Kapitel 86-devices, `output` und Ziele nach 62-effects und 61-ports, der Stift nach 72-sources. Was unter einer anderen Antwort anders lautet, steht bei der Frage.

### Was ein Gerät liefert

- **N1 (F1)** „Die Arten `OscIn` und `Serial` nennen ihre Ausgänge selbst: Hinter `:out` steht ein Vektor von Einträgen `(name Typ angaben…)`.“
- **N2 (F1)** „Ein Eintrag von `OscIn` nimmt die Nachrichten mit der Adresse hinter `:at`; ohne `:at` ist die Adresse `/` und der Name des Eintrags.“ `(abstand Float :init 3.0)` hört auf `/abstand`.
- **N3 (F1)** „Nennen zwei Einträge eines Geräts dieselbe Adresse, nehmen beide jede ihrer Nachrichten.“ So liest man einen Regler zugleich als Wert und als Events.
- **N4 (F1)** „Ein Eintrag von `OscIn` mit dem Typ `(Events E)` und einem Enum `E` nimmt die Nachrichten, deren Adresse die hinter `:at`, ein `/` und der Name eines Falls von `E` ist; die Argumente füllen die Felder dieses Falls.“ Mit `(defenum Befehl (Go) (Szene (name String)))` und `:at "/pult"` wird aus `/pult/Szene "Finale"` das Event `(Szene "Finale")`.
- **N5 (P3)** „Ein Gerät der Art `Serial` trennt jede Zeile an Komma, Semikolon, Tabulator und Leerzeichen, und sein k-ter Eintrag nimmt den k-ten Wert.“ `:out [(wert Float) (taste Bool)]` und die Zeile `0.4,1` geben 0.4 und wahr.
- **N6 (P1)** „Der Typ eines Eintrags unter `:out` ist `Float`, `Int`, `Bool`, `String`, ein Vektor, `Color`, ein Record oder Enum mit solchen Feldern, eine Liste davon oder `Events` eines dieser Typen oder von `Unit`; ein anderer ist `E-GERAET-02`.“ `(bild (Texture Color))` an `OscIn` ist `E-GERAET-02`.
- **N7 (P1)** „Die Argumente einer Nachricht füllen den Typ der Reihe nach: ein Vektor und ein Record je Feld, eine Liste, bis nichts mehr da ist.“ Mit `(defrecord Person (id Int) (pos Vec2))` und `(leute (List Person) :init (list Person))` geben die Argumente `1 0.2 0.5 2 0.7 0.4` zwei Personen.
- **N8 (P2)** „Passen die Argumente einer Nachricht nicht zum Typ des Eintrags, liefert das Gerät nichts.“
- **N9 (P2)** „Eine ganze Zahl passt an `Float`, und die Zahlen 0 und 1 passen an `Bool`.“
- **N10 (F9)** „An einem Eintrag vom Typ `(Events Unit)` und an einem Fall ohne Felder ist eine Nachricht, deren einziges Argument 0 oder falsch ist, kein Event.“ Beispiele unter F9.
- **N11 (F2)** „Trägt ein Eintrag unter `:out`, der keine Events liefert, kein `:init` und der Leser auch nicht, meldet der Prüfer `E-PORT-02`.“ Beispiele unter F2. [[PORT-08]] lautet dann: „`E-PORT-02` gilt nicht für Ports von Deklarationen und Geräten, außer für einen Eintrag unter `:out`.“
- **N12 (P4)** „Ein Gerät der Art `AudioIn` hat einen Ausgang `level` vom Typ `Float`: die Wurzel aus dem Mittel der Quadrate der Samples seit dem vorigen Wert, am lautesten Kanal.“
- **N13 (P4)** „Ein Gerät der Art `AudioIn` hat einen Ausgang `audio`: Eine Island im Sample-Takt liest ihn bei einem Kanal als `Float`, bei zweien als `Stereo`, und eine Island mit `:tick (block n :of f)` als `(Block Float n)` oder `(Block Stereo n)`.“ Ohne `:channels` ist es ein Kanal.
- **N14 (P7)** „Ein Gerät der Art `MidiIn` hat die Ausgänge `notes` vom Typ `(Events NoteEvent)` und `controls` vom Typ `(Events ControlChange)`.“
- **N15 (P7)** „Eine Note mit der Stärke 0 liefert ein Gerät der Art `MidiIn` als `NoteOff`.“
- **N16 (P7)** „Stärken und Reglerwerte von MIDI liefert das Gerät geteilt durch 127.“ Der Regler ganz oben ist 1.0.
- **N17 (P5)** „Ein Gerät der Art `Gpio` hat die Ausgänge `pressed` und `released` vom Typ `(Events Unit)` und `held` vom Typ `Bool`.“
- **N18 (P5)** „Ein Gerät der Art `Keyboard` hat die Ausgänge `pressed`, `released` und `text` vom Typ `(Events String)` und `held` vom Typ `(List String)`.“
- **N19 (P5)** „`pressed`, `released` und `held` eines `Keyboard` nennen eine Taste mit dem Namen, den der Standard des W3C ihr gibt (`KeyboardEvent.key`), und `text` liefert, was getippt ist.“ Umschalt und a zusammen: `pressed` liefert `"Shift"` und `"A"`, `text` nur `"A"`.
- **N20 (P5)** „Ein Gerät der Art `Touch` hat die Ausgänge `pressed` und `released` vom Typ `(Events TouchPoint)` und `held` vom Typ `(List TouchPoint)`.“
- **N21 (P6)** „Die Lage eines `TouchPoint` steht in der Welt, die die Kamera ohne Angabe zeigt.“
- **N22 (P8)** „Ein Gerät der Art `Camera` hat einen Ausgang `image` vom Typ `(Texture Color)`.“
- **N23 (F2)** „Vor der ersten Nachricht ist `level` 0.0, `audio` still, `held` falsch oder leer und `image` durchsichtig und so groß wie der erste Ausgang.“
- **N24 (P7)** „Das Modul `input` der Bibliothek hat das Enum `NoteEvent` mit den Fällen `(NoteOn (note Int) (velocity Float))` und `(NoteOff (note Int))`.“
- **N25 (P5, P7)** „Das Modul `input` der Bibliothek hat die Records `ControlChange` mit den Feldern `number Int` und `value Float` und `TouchPoint` mit den Feldern `id Int` und `pos Vec2`.“
- **N26 (NE1 Punkt 2)** „Ein Ausgang eines Geräts, der kein Event-Port ist, behält seinen letzten Wert, auch wenn das Gerät schweigt oder verschwindet.“ Für das, was gehalten wird, sagt N29 mehr.
- **N27 (`kern.md` 10.3)** „Ein Gerät liefert keinen Wert, in dem eine Zahl NaN oder unendlich ist.“ Der letzte Wert bleibt.

```fuga
(OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
(port sensor abstand)
;; @ 2 sensor abstand 0.8
;; @ 4 sensor :gone
```

3.0 3.0 0.8 0.8 0.8: Der Sensor ist ab Tick 3 weg, sein letzter Wert bleibt (N26).

```fuga
(Gpio knopf :pin 17)
(let [n (+ (prev n 0) (count (port knopf pressed)))] n)
;; @ 2 knopf pressed ()
;; @ 3 knopf pressed ()
;; @ 8 knopf pressed ()
```

0 0 2 2 2 3: Zwei Drücke zwischen zwei Bildern zählen beide. k = 2 und k = 3 kommen in Tick 2 an, k = 8 in Tick 5.

### Status

- **N28 (F4)** „Verschwindet ein Gerät, liefert es für jede gehaltene MIDI-Note ein `NoteOff` und für alles, was in `held` steht, ein `released`.“ Beispiel unter F4.
- **N29 (F4)** „Verschwindet ein Gerät, ist sein `held` leer oder falsch.“
- **N30 (F3)** „`(ok? g)` ist wahr, solange der Host das Gerät `g` offen hat.“
- **N31 (F3)** „Trägt ein Gerät `:timeout t`, ist `(ok? g)` auch falsch, solange seine letzte Nachricht älter als `t` Sekunden ist oder noch keine kam.“ Beispiel unter F3.
- **N32 (P9)** „`(ready? g)` ist wahr, sobald `g` einmal etwas geliefert hat.“
- **N33 (P10)** „`(age g)` ist die Zeit des Ticks minus die Sendezeit der letzten Nachricht, die ihm von `g` zugestellt ist, eine `Duration`.“
- **N34 (P10)** „Vor der ersten Nachricht ist `(age g)` die Zeit, seit das Gerät im Programm steht.“
- **N35 (P11)** „Nennt `ok?` kein Gerät des Programms oder `ready?` oder `age` keines, das etwas liefert, meldet der Prüfer `E-GERAET-03`.“ `(ok? abstand)` mit einem Namen aus einem `let` ist `E-GERAET-03`.
- **N36 (F3)** „Dass ein Gerät verschwindet oder wiederkommt, kommt in einer Island an wie eine Nachricht.“
- **N37 (P17)** „Eine Angabe, die die Art eines Geräts nicht kennt, meldet der Prüfer mit `E-GERAET-01`.“
- **N38 (P17)** „Fehlt einem Gerät eine Angabe, ohne die der Host es nicht öffnen kann, ist es nicht da, und `check` gibt den Hinweis `W-HINWEIS-23`.“
- **N39 (P14)** „Zwei Deklarationen derselben Art mit denselben Angaben für den Host meldet der Prüfer mit `E-GERAET-04`.“

```fuga
(OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
(seconds (age sensor))
;; @ 3 sensor abstand 0.8
```

In den Ticks 0 bis 3: 0, 2/120, 1/120 und 3/120 Sekunden. Die Nachricht trägt die Zeit 3/120 s und kommt in Tick 2 an, der bei 4/120 s liegt.

```fuga
(Gpio knopf :pin 17)
[(ok? knopf) (ready? knopf)]
;; @ 2 knopf pressed ()
;; @ 6 knopf :gone
```

[W F] [W F] [W W] [W W] [F W] [F W].

Die Angaben, die jede Art kennt; an jeder, die etwas liefert, dazu `:timeout`:

| Art | Angaben | ohne sie nicht eingerichtet |
| --- | --- | --- |
| `OscIn` | `:port`, `:out` | `:port` |
| `Serial` | `:device`, `:baud`, `:out` | `:device` |
| `AudioIn` | `:device`, `:channels`, `:rate` | keine; ohne `:device` das Standardgerät |
| `MidiIn` | `:device`, `:channel` | keine; ohne `:device` alle |
| `Gpio` | `:pin`, `:invert` | `:pin` |
| `Keyboard` | `:device` | keine |
| `Touch` | `:device`, `:output` | keine |
| `Camera` | `:device`, `:size`, `:fps` | keine |
| `Pen` | wie heute (P8 in ADR-0090) | keine |
| `AudioOut` | `:device`, `:channels`, `:rate` | keine |
| `DmxOut` | `:universe`, `:protocol`, `:address`, `:in` | `:universe` |
| `OscOut` | `:address`, `:port` | beide |
| `MidiOut` | `:device`, `:channel` | `:device` |

### Namen und Text

- **N40 (W2)** „Nennt `port` oder `:from` einen Namen, den im Programm weder eine Island noch eine Deklaration trägt und der nicht `main`, `show` oder `system` ist, meldet der Prüfer `E-PORT-03`.“
- **N41** „Ein Text, den ein Gerät liefert, steht in der Normalform NFC.“ Ein „ä“ kann als ein Zeichen oder als „a“ mit Punkten darüber kommen. Seit deiner Karte 5 vom 22.12. (Pull Request 374) sind Texte gleich, wenn ihre Codepunkte gleich sind; ohne diesen Satz wäre das „ä“ einer Tastatur manchmal nicht das „ä“ im Programm. Jenes Paket hat die Frage hierher gegeben.

### Was hinausgeht

- **N42 (F5)** „`(output a x)` legt fest, was der Ausgang `a` von diesem Tick an zeigt, spielt oder leuchtet.“
- **N43 (F5)** „Ein Ausgang für Bild oder Licht bleibt bei dem, was zuletzt an ihn ausgegeben wurde.“
- **N44 (F5)** „Ein Gerät der Art `AudioOut` ist in jedem Sample still, in dem nichts an es ausgegeben wird.“
- **N45 (F5)** „Gibt ein Tick mehrmals an denselben Ausgang aus, gilt das Letzte in der Folge von [[EFFECT-14]].“
- **N46 (P15)** „Ein Bild-Ausgang nimmt ein Raster aus `Color` mit zwei Achsen; anderes ist `E-TYP-09`.“
- **N47 (P4)** „Ein Gerät der Art `AudioOut` nimmt von einer Island im Sample-Takt `Float`, das auf allen Kanälen gleich klingt, und `Stereo`; anderes ist `E-TYP-09`.“ Den Ton eines Films oder einer Datei, den auch `main` ausgeben kann, bringt der zweite Teil dazu.
- **N48 (P15)** „Ein Bild-Ausgang ist vor dem ersten Bild schwarz.“
- **N49 (P15)** „Wo ein Bild durchsichtig ist, zeigt der Ausgang schwarz.“
- **N50 (F7)** „Hat ein Bild eine andere Größe als sein Ausgang, gilt ohne `:fit` `:contain`.“
- **N51 (F5)** „Ein Programm ohne `Venue` hat einen Bild-Ausgang, `main`.“
- **N52 (F5)** „Die Bild-Ausgänge eines Programms mit einer `Venue` sind die `Output`, die sie nennt.“ Mit `(Venue Foyer (Output wand :display 1))` ist `(output main bild)` also `E-PORT-04`.
- **N53 (F5, W4)** „Ein Ausgang einer Island mit `:to a` gibt an `a` aus, was die Island an ihn sendet, wie `(output a x)`.“
- **N54 (F5, W4)** „Geben zwei Islands an denselben Ausgang aus, meldet der Prüfer `E-PORT-01`.“
- **N55 (F6)** „Ein Gerät der Art `DmxOut` nennt seine Lampen selbst: Hinter `:in` steht ein Vektor von Einträgen `(name Typ :at kanal)`.“
- **N56 (F6, W3)** „`g.n` nennt als Ziel den Eintrag `n` des Geräts `g`; hat `g` keinen, meldet der Prüfer `E-PORT-04`.“
- **N57 (P13)** „Der Typ eines Eintrags unter `:in` ist `Float`, `Color` oder `Int`; ein anderer ist `E-GERAET-02`.“
- **N58 (P13)** „Ein Eintrag vom Typ `Float` setzt den Kanal hinter `:at` auf `(round-int (* 255.0 x))`, mit `x` auf 0.0 bis 1.0 begrenzt.“
- **N59 (P13)** „Ein Eintrag vom Typ `Color` setzt den Kanal hinter `:at` und die zwei danach ebenso auf `r`, `g` und `b`.“
- **N60 (P13)** „Ein Eintrag vom Typ `Int` setzt den Kanal hinter `:at` auf den Wert, auf 0 bis 255 begrenzt.“
- **N61 (P13)** „Ein Kanal, an den noch nichts ausgegeben ist, steht auf 0.“
- **N62 (P14)** „Liegt ein Kanal eines Eintrags nicht zwischen 1 und 512 oder in zwei Einträgen zugleich, meldet der Prüfer `E-GERAET-02`.“
- **N63 (P16)** „Ein Gerät der Art `OscOut` nimmt Nachrichten vom Typ `OscMessage`.“
- **N64 (P16)** „`(osc adresse x …)` ist eine `OscMessage` aus einer Adresse und Werten vom Typ `Float`, `Int`, `Bool`, `String`, eines Vektors oder `Color`.“ `(osc "/blob" 3 (vec2 0.5 0.25))` hat drei Argumente: 3, 0.5 und 0.25.
- **N65 (P7)** „Ein Gerät der Art `MidiOut` nimmt `NoteEvent` und `ControlChange`.“
- **N66 (P3)** „Ein Gerät der Art `Serial` nimmt `String`, eine Zeile je Nachricht.“
- **N67 (F5)** „Ein `send` an einen Ausgang für Bild, Ton oder Licht meldet der Prüfer mit `E-PORT-04`.“
- **N68 (F5)** „Ein `output` an einen Namen, der kein Ausgang für Bild, Ton oder Licht ist, meldet der Prüfer mit `E-PORT-04`.“
- **N69 (P12)** „Ob ein Ausgabegerät da ist, ändert außer `(ok? g)` nichts an dem, was ein Programm rechnet.“
- **N70 (P12)** „Kommt ein Gerät für Bild oder Licht wieder, bekommt es zuerst, was zuletzt an es ausgegeben wurde.“
- **N71 (P12)** „Eine Nachricht an ein Gerät, das nicht da ist, ist verloren.“

```fuga
(DmxOut licht :universe 1 :in [(front Float :at 1) (wand Color :at 4)])
(output licht.front 0.5)
(output licht.wand (rgb 1.0 0.5 0.2))
```

Kanal 1 steht auf 128, die Kanäle 4, 5 und 6 auf 255, 128 und 51; alle anderen auf 0.

```fuga
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(send 0.5 -> licht.front)
```

`E-PORT-04` in Zeile 2: Eine Lampe nimmt keine Nachrichten an, sie leuchtet; es heißt `(output licht.front 0.5)`.

```fuga
(OscOut qlab :address "10.0.0.5" :port 53000)
(Gpio knopf :pin 17)
(for-each [_ (port knopf pressed)]
  (send (osc "/cue/3/go") -> qlab))
;; @ 2 knopf pressed ()
;; @ 3 knopf pressed ()
```

Tick 2 sendet zwei Nachrichten, jeder andere keine.

```fuga
(AudioOut boxen :channels 1)
(defisland klang :tick 48000 :block 256 :out [(ton Float :to boxen)]
  (send 0.0 -> ton))
(defisland gong :tick 48000 :block 256
  (output boxen 0.5))
```

`E-PORT-01`: `klang` und `gong` geben beide an `boxen` aus.

### Der Stift

- **N72 (P18)** „Die Lage in einem `PenSample` steht in der Welt, die die Kamera ohne Angabe zeigt.“
- **N73 (P18)** „Mit `:fit (FitCurve :tolerance e)` ist die Kurve eines Stücks `(fit-curve xs :tolerance e)` über seine Punkte `xs`.“

### Codes

| Code | Wann | Reparatur |
| --- | --- | --- |
| `E-GERAET-01` | eine Angabe, die die Art nicht kennt (N37) | die Angaben der Art nennt die Meldung; ähnlich geschriebene zuerst |
| `E-GERAET-02` | ein Eintrag mit falschem Typ oder Kanal (N6, N57, N62) | Typ oder Kanal ändern |
| `E-GERAET-03` | `ok?`, `ready?` oder `age` an etwas, das kein passendes Gerät ist (N35) | den Namen der Deklaration schreiben |
| `E-GERAET-04` | zwei Deklarationen öffnen dasselbe Gerät (N39) | eine davon streichen |
| `W-HINWEIS-23` | ein Gerät ist nicht eingerichtet (N38) | die Angabe ergänzen, oder so lassen, solange das Gerät fehlt |

## Was das aus den acht Installationen macht

Unter allen Empfehlungen, zusammen mit den Paketen, die schon bereitliegen (374, 375, 380, 349, 365):

| Programm | was sich im Text ändert | was dann noch fehlt |
| --- | --- | --- |
| `i01-mikro-licht` | `(output licht.hell hell)` und `:in [(hell Float :at 1)]`; `(port mic level)` spart die Island | wie es dasteht: `rms` über einen Block |
| `i02-diashow` | nichts | Bilder aus Dateien (zweiter Teil) |
| `i03-sensor` | `:out [(wert Float :init 9.0)]` | der Film und sein Ton (zweiter Teil) |
| `i04-uhr` | nichts | Schrift, Datei, Uhrzeit (zweiter Teil; Schrift: eigenes Paket) |
| `i05-abstimmung` | nichts | `WebPage`, `bars` |
| `i06-boden` | `:out [(leute (List Person) :init (list Person))]` | `circle`; muss ohnehin umgeschrieben werden |
| `i07-sequencer` | nichts | `midi->hz` |
| `i08-exponat` | `pressed` statt `gedrueckt` | `CsvLog` (zweiter Teil) |

An Geräten und Ausgängen aus Hardware und Netz hält dann keines mehr an außer `i05`.

## Was der Bau an entschiedenen Regeln ändert

- [[PORT-08]] bekommt die Ausnahme aus N11 (K2 A). Seine Beispiele deklarieren ihre Quelle (W2).
- [[PORT-13]] lässt an einem Ziel `g.n` zu (W3); sein Beispiel mit einem Ausdruck hinter `->` bleibt `E-FORM-03`.
- [[SRC-01]]: Das zweite Beispiel, `(MidiIn midi)` mit `(port midi noten)`, bekommt `E-PORT-03`; die Art heißt den Ausgang `notes`.
- [[PORT-10]], [[PORT-11]]: Die Beispiele mit `:to mix` bekommen `E-PORT-04`, weil nichts `mix` deklariert, und je ein neues mit `:to boxen` zeigt `E-PORT-01`.
- [[PORT-33]], [[EFFECT-07]], [[EFFECT-20]], [[RASTER-27]], [[EFFECT-11]], [[EFFECT-19]], [[EFFECT-22]]: Beispiele, die heute an `library`, `sources` oder `outputs` halten, bekommen ein Ergebnis.
- 33 Beispiele in 24 Notizen, die am Kasten `sources` halten: jedes bekommt ein Ergebnis, eine Deklaration oder einen anderen Kasten. „For Johannes“ nennt jedes, dessen Regel entschieden ist.
- Die Kästen `sources` und `outputs` gehen; `builtin-targets` bleibt für `show` (Show-Engine) und `system` („Löcher und Fehler“). Neu ist ein Kasten für den Typ `Block` und für ein Gerät, dessen Einträge fehlen (W5).

## Belege

Gerechnet am 22.12.2026 mit `python model/spec.py run`, eine Island mit 120 Hz an der Stelle des Geräts; was sie in ihrem Tick k sendet, trägt die Zeit k/120 s wie eine Zeile `;; @ k`. F2 und F3 auf `main` bei bc2cdbd, F4 und F9 auf dem Zweig von Pull Request 375 (8732851), weil Events eines Enums auf `main` noch nicht über einen Port gehen.

| Beispiel | nachgestellt mit | Ergebnis |
| --- | --- | --- |
| F2 B | `:init 0.0`, `(when (= k 6) (send 3.0 -> abstand))` | W W W W F F |
| F2 A | `:init 3.0`, sonst gleich | F F F F F F |
| F3 A | ein zweiter Ausgang trägt die Sendezeit, `ok` ist `(<= (- (seconds now) zeit) 0.06)` nach der ersten Nachricht | F F W W W F F |
| F4 A und B | `NoteOn` bei k = 2, `NoteOff` bei k = 6 oder nie | 0 0 1 1 0 0 0 und 0 0 1 1 1 1 1 |
| F9 B | `(Go)` bei k = 2 und k = 5 | 0 0 1 2 2 2 |

Alle anderen Ergebnisse sind von Hand gerechnet.
