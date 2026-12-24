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

4. Ohne Karte entscheidet dein Merge 8 Wurzeln und Konflikte, 19 kleine Fragen, 3 Fragen an die Werkzeuge und 9 Folgerungen. 104 Sätze kommen neu dazu, meist einer je Verhalten; ihr Wortlaut steht unten.
5. Dateien (Daten, Bilder, Filme, Töne, Protokolle), Uhrzeit und Datum sind der zweite Teil. Er bekommt ein eigenes Dokument und eigene Karten im selben Thread, nach diesen.

## Worum es geht

**Umfang.** Die Gruppe NG aus `kern.md` 10.3, soweit sie Geräte und Ausgänge betrifft („was eine Deklaration an ihren Ports liefert“, „welche Angaben der Status einer Quelle trägt (`ok?`, `ready?`, Alter; N19.3, N37.3, N40.4)“), und aus NJ die Liste der Gerätearten. Der Maßstab ist der erste Bau, „Eine kleine Installation“ (Pull Request 395, Entwurf ADR-0120): „Kamera, Mikrofon, […] Tastatur, Sensoren, MIDI, OSC und DMX“.

**Grenze.**

| Was | Wohin |
| --- | --- |
| Daten, Bilder, Filme und Töne aus Dateien, Protokolldateien, Uhrzeit und Datum | zweiter Teil, eigenes Dokument, danach |
| Fenster, Zeichnen, Bedienoberfläche, Maus | im neuen Jahr; hier steht nur, dass `main` ein Bild annimmt. Wie groß ein Beamer ist, der noch fehlt, und was `ok?` an einem `Output` sagt, gehört zu den Fenstern |
| `:fallback`, Löcher, Baustellen, Fehler, was `system` annimmt | Paket „Löcher und Fehler“, das nebenan entsteht |
| Cues, Presets, Bindings, was `show` als Nachricht annimmt, `Fixture` mit Profil, Geräte in einer `Venue` | Show-Engine (NK) |
| Tracker, NDI und Spout, Timecode, HTTP, WebSocket, Webseite, Laser, Motoren | spätere Pakete. Sie bringen neue Arten nach denselben Sätzen, keine neue Form |
| Ton erzeugen und zerlegen (`rms`, FFT, Hüllkurven), `Block` als Typ mit Operatoren | eigenes Paket zum Ton. Im ersten Bau hört Fugator und spielt Dateien ab (deine Karte vom 16.12., „Hören und abspielen, nicht erzeugen“). Hier steht nur, was `AudioIn` liefert und `AudioOut` annimmt |

**Stand.** `python model/spec.py run` hält an jeder Art außer `Pen`, an jeder Angabe eines Geräts, an `:to`, an `:on`, an einem `send` an eine Deklaration und an `output` (Kästen `library`, `sources` und `outputs`). 18 der 30 Dateien in `korpus/neu/` deklarieren ein Gerät oder eine `Venue`, 23 schreiben `output`.

**Womit ich gerechnet habe.** Das Modell kennt diese Geräte noch nicht; die Ergebnisse habe ich von Hand aus den Sätzen gerechnet. Vier davon habe ich nachgestellt, mit einer Island an der Stelle des Geräts (unter „Belege“). `main` rechnet mit 60 Hz. Im Drehbuch heißt `;; @ k`: nach k/120 Sekunden. Was dort geschieht, sieht `main` im ersten Tick danach: bei k = 2 in Tick 2, bei k = 6 in Tick 4 ([[ISLAND-03]], [[SRC-06]]). „F F W“ heißt falsch, falsch, wahr in den Ticks 0, 1, 2.

**So liest du es.** Nach ADR-0079 bekommt eine Karte, was man beim Schreiben oder auf der Bühne spürt, an einem Programm eines Szenarios oder des Korpus. Alles andere steht hier mit Empfehlung und Grund, und dein Merge entscheidet es; die Entscheidung nennt dann jeden Punkt einzeln (ADR-0047 Satz 4).

**Zusagen.** [[ZS-10]] (Noch einmal gleich): Was ein Gerät liefert und sein Status sind Eingänge des Ticks ([[ISLAND-35]] nennt „Werte und Status von Geräten und Quellen“) und stehen im Journal; ein Replay fragt kein Gerät. [[ZS-19]] (Nie im selben Tick) und [[ZS-25]] (Einmal und nie verloren): Der Status kommt an wie eine Nachricht, und was ein Gerät liefert, wird zugestellt wie bisher. Verloren geht nur, was vor dem Gerät liegt: eine Nachricht, die nicht zum Typ passt (P2), oder eine, die während eines Ausfalls hinausginge (P12); beides ist nie eine Nachricht zwischen Islands. [[ZS-26]] bis [[ZS-29]] (Swap und Neustart): Ein Gerät gehört dem Host und bleibt beim Swap offen (E18 Regel 2). Ändert der Swap an ihm nichts, bleiben sein letzter Wert und sein Status (N53); ändert er etwas, das der Host nur durch Neuöffnen erreicht, ist es Ausfall und Wiederkehr (N54). Die Gesetze [[ZS-20]] bis [[ZS-24]] rechnen ohne Drehbuch; dort liest `ok?` in jedem Tick dasselbe, und `age` ist eine reine Funktion der Zeit wie `now`.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Karte | Programm von der Bühne | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| F1 Wo steht, was ein Sensor liefert? | **K1** | SZ-05 `(OscIn sensor :port 9000)`, `(abstand Float :from sensor …)` | A: Ein Tippfehler im Namen ist ein Fehler im Text. B: Er ist keiner, und es kommt nie etwas an. C: eine zweite Deklaration | [[SRC-01]], [[SRC-02]]; unter B zu ändern |
| F2 Was liest man vor dem ersten Wert? | **K2** | SZ-05, `abstand` ohne `:init` | A: Fehler, bis ein Startwert dasteht. B: 0.0, also steht beim Einschalten jemand am Sensor | [[PORT-08]]; NE1 Punkt 2 |
| F3 Was misst `level` am Mikrofon? | **K3** | SZ-12, Wind im Mikrofon; `i01` | derselbe Ton gibt 0.35 (A), 0.5 (B) oder 0.85 (C): in SZ-12 fliegen Pollen oder nicht, in `i01` leuchtet die Lampe schwach oder ganz | keiner |
| F4 Was wird aus einer gehaltenen Taste, wenn das Gerät verschwindet? | **K4** | SZ-02, Keyboard | A: Der Ton klingt aus. B: Er steht, bis jemand das Programm neu startet | keiner |
| F5 Wie schreibt man Licht hinaus? | **K5** | SZ-07 Zeile 84, ein `send` ans Saallicht | A: ein Fehler, es heißt `output` wie beim Bild. B: gültig, und Licht schreibt man anders als ein Bild | [[PORT-13]], 6.3 |
| F6 Wo steht, welche Lampe auf welchem Kanal liegt? | **K6** | SZ-07, 09-licht | A: oben, einmal, mit Namen. B: als Zahl an jeder Stelle. C: jede Lampe eine Deklaration | [[PORT-13]]: „der Name eines Ziels“ |
| F7 Was tut ein Bild, das nicht auf den Bildschirm passt? | **K7** | `i02`, die Diashow | A: Balken. B: abgeschnitten. C: verzerrt | [[RASTER-27]] nennt die drei, keine Vorgabe |
| F8 Woher kommen die Werte, wenn kein Gerät da ist? | **K8** | SZ-05 zu Hause | A: Zeilen am Ende der Datei. B: ein Ausdruck an der Deklaration | ADR-0091 (nur für das Modell) |
| F9 Ein Taster schickt 1 und 0: ein Go oder zwei? | **K9** | SZ-07, 19:05 „Go“ | A: Standby. B: Standby und gleich darauf die Show | keiner |
| W1 bis W8 | keine | | Konflikte, die entschiedener Text oder die Karten beantworten, und Wurzeln, die kein Programm der Bühne trennt | jeweils genannt |
| P1 bis P19, T1 bis T3, Z1 bis Z9 | keine | | kleine Fragen, Werkzeuge, Folgerungen | |

K7 steht an `i02`, einer der acht kleinen Installationen aus Pull Request 395, weil kein Szenario ein Bild in eigener Größe geradewegs an einen Ausgang gibt; diese acht sind das Maß des ersten Baus.

An drei Punkten ohne Karte zweifle ich, ob man sie spürt: P19 (was `ok?` sagt, wenn ein Sensor schweigt), P12 (Nachrichten während eines Ausfalls) und P16 (Raten beim Senden). An P19 trennt kein Programm die Antworten, weil SZ-05 das Schweigen mit `age` misst; Nachrichten sendet im Korpus nur `34-protokolle` hinaus und kein Szenario. Willst du für einen eine Karte, sag es.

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
| Ohne neuen Wert hält ein Bild-Ausgang sein letztes Bild und ist vorher schwarz; in `:installation` hält er 30 Sekunden und „blendet dann langsam nach Schwarz“. Licht über DMX: „weiter senden mit dem letzten Wert, ohne Ende“. „Klang hält nie. Ohne neuen Wert blendet der Ausgang in wenigen Millisekunden aus, höchstens über einen Block“. OSC und MIDI-Befehle: „nichts senden“ | `ne-abschluss.md` 6.3 Punkte 2, 6 und 7 | keine; die Kette `:fallback` bringt „Löcher und Fehler“ |
| „Am Bildausgang wird, was nicht endlich ist, Schwarz […]. Am Klangausgang wird es Stille, mit kurzem Aus- und Einblenden. An jeder anderen Senke fehlt der Wert für diese Sendung, und es gilt 6.3: Ein Strom hält seinen letzten Wert, ein Ereignis wird nicht gesendet.“ | `ne-abschluss.md` 6.5 Punkt 6 | keine |
| „Eine Quelle liefert in der deklarierten Größe; weicht das Gerät ab, passt der Host an und sagt es im Status“ | `ne-abschluss.md` 6.2, Tabelle | keine |
| Zustand aus Nachrichten von außen steht „auf oberster Ebene einer Island auf dem Raster“; in einem Zweig und in `main` gibt `check` einen Hinweis | W5 Regel 5; `W-HINWEIS-20` im Paket Kern-Rest (Pull Request 343, noch nicht auf `main`) | keine |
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
| SZ-07, sieben Befehle vom Pult als ein Enum | ein Eintrag `(op (Events OpCmd) :at "/pult")`; das Pult schickt `/pult/Go` (N4) | geht nicht: Wie wird aus der Nachricht ein Fall? | sieben Routen |

**Grund für A.** Eine Stelle sagt, was kommt, und der Prüfer hilft beim Lesen. Die Schreibweise kennt man vom Kopf einer Island. C kann mehr: Es rechnet eine Nachricht mit einer Funktion um und liest Zahlen aus der Adresse, wie `/blob/7/pos`. Das braucht keine der acht Installationen, und es kann später an einen Eintrag dazukommen. B ist am kürzesten, ändert aber [[SRC-01]] und [[SRC-02]].

**Sätze unter A:** N1 bis N16. Unter B: „Ein Eingang `(n Typ :from g)` an einem Gerät der Art `OscIn` liest die Nachrichten mit der Adresse `/n` als `Typ`.“ Unter C: „`(OscRoutes g (Route adresse typen f) …)` macht aus jeder Nachricht von `g` mit dieser Adresse das Event, das `f` gibt.“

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

- **A (Empfehlung) Der Startwert muss dastehen,** wie an einer Island: an `:out` oder am Leser, sonst `E-PORT-02`. Das gilt für Ausgänge, die die Deklaration selbst nennt (F1 A). Mikrofon, Tasten und Kamera bringen ihren Startwert mit: still, nichts gedrückt, durchsichtig (N37).
- **B Es gilt 0.0,** falsch, der leere Text; niemand muss etwas hinschreiben.

**Am Programm der Bühne.** SZ-05 zählt Besucher, die näher als 1 m kommen, und schreibt heute `:init 3.0` dazu, `i03` aus Pull Request 395 liest `(port sensor wert)` ohne Startwert. SZ-05 ohne ihn, gekürzt:

```fuga
(OscIn sensor :port 9000 :out [(abstand Float)])
(< (port sensor abstand) 1.0)
;; @ 6 sensor abstand 3.0
```

| | A | B |
| --- | --- | --- |
| dieses Programm | `E-PORT-02` in Zeile 2 | W W W W F F: Beim Einschalten steht für das Programm jemand direkt am Sensor. In SZ-05 leuchten die Funken bis zu 2 s lang voll auf, obwohl niemand da ist |
| mit `(abstand Float :init 3.0)` | F F F F F F | F F F F F F |
| `i03`, wie es dasteht | `E-PORT-02`, bis ein Startwert dasteht | gültig; bis zum ersten Wert hält es jemanden für da |

**Grund für A.** Der Fehler unter B kommt an jedem Morgen beim Einschalten, und zu Hause sieht man ihn nicht, weil der Sensor dort schon läuft. Unter A kostet es ein Wort, und die Regel ist die von Islands. **Gegenposition.** A nimmt [[PORT-08]] für diese Ausgänge zurück, das du am 11.12. mit ADR-0056 entschieden hast. Die Begründung dort war NE1 Punkt 2, und dessen Beispiele treffen auf Zahlen nicht zu.

**Sätze:** N17 (unter B entfällt er, und N37 bekommt „Zahlen beginnen bei 0, `Bool` bei falsch, `String` leer“).

### F3 Was misst `level` am Mikrofon? (K3)

**Warum es offen ist.** SZ-06, SZ-10-konzerttour und SZ-12 lesen `(level mic)` und rechnen damit, ohne dass ein Text sagt, was die Zahl ist. `04-audio` und `i01` rechnen sie selbst, `(rms mic)`, also den mittleren Pegel. SZ-12 lässt Pollen fliegen, wenn `(* 0.4 (level mic))` über 0.2 steigt, also `level` über 0.5.

**Antworten.** Alle drei reichen von 0.0 bis 1.0.

- **A (Empfehlung) Der mittlere Pegel** (RMS, die Wurzel aus dem Mittel der Quadrate), wie in `04-audio` und `i01`.
- **B Die Spitze:** das lauteste Sample seit dem vorigen Wert.
- **C Dezibel:** der mittlere Pegel, so umgerechnet, dass −60 dB 0.0 ist und 0 dB 1.0.

**An den Programmen der Bühne**, mit einem reinen Ton am Mikrofon:

| Ton | A | B | C |
| --- | --- | --- | --- |
| voll ausgesteuert | 0.71 | 1.0 | 0.95 |
| halb | 0.35 | 0.5 | 0.85 |
| ein Zehntel, etwa eine Stimme im Raum | 0.07 | 0.1 | 0.62 |
| SZ-12: Pollen ab `level` 0.5 | nur nahe an der Grenze des Mikrofons; der Bau schreibt statt 0.4 etwa 2.0 | nur oberhalb der Hälfte | schon bei der Stimme |
| `i01`: Lampe auf `(min 1.0 (* 4.0 level))`, ein Zehntel | 0.28 | 0.4 | 1.0, sie leuchtet fast immer |

**Grund für A.** Es ist, was zwei Programme schon rechnen, und wer den Faktor davor schreibt, kennt die Zahl aus jedem Tonprogramm. B springt bei jedem Knacken auf voll. C passt am besten zum Ohr, und leise Stellen bewegen etwas; dafür ist es eine Skala, die man erklären muss. Als Operator kann sie später dazukommen, `(db x)` etwa.

**Sätze:** N18 und N19; unter B „… vom Typ `Float`: der größte Betrag eines Samples seit dem vorigen Wert“, unter C „… vom Typ `Float`: 1.0 plus der mittlere Pegel in dB geteilt durch 60, auf 0.0 bis 1.0 begrenzt“.

### F4 Was wird aus einer gehaltenen Taste, wenn das Gerät verschwindet? (K4)

**Warum es offen ist.** In SZ-02 spielt jemand eine Taste, und in diesem Moment rutscht das Kabel heraus. Das Keyboard kann das Loslassen nicht mehr melden. Für Ausgänge ist der Fall entschieden: gehaltene MIDI-Noten, „nach kurzer Zeit "alle Noten aus"“ (6.3 Punkt 7). Für Eingänge sagt es kein Text.

**Antworten.**

- **A (Empfehlung) Das Gerät lässt los.** Verschwindet es, liefert der Host für alles, was gehalten war, das Loslassen: jede MIDI-Note, Taste, Berührung und jeden Taster.
- **B Es kommt nichts.** Das Programm muss selbst auf `ok?` achten.

**Am Programm der Bühne.** SZ-02 zählt mit, wie viele Tasten offen sind, und spielt, solange es mehr als null sind. Gekürzt:

```fuga
(MidiIn tasten :device "Keystation")
(defisland klang :tick 60
  :out [(offen Int :init 0)]
  (let [offen (fold (prev offen 0) (port tasten notes)
                (fn [n e] (match e
                  ((NoteOn _ _) (+ n 1))
                  ((NoteOff _)  (max 0 (- n 1))))))]
    (send offen -> offen)))
;; @ 2 tasten notes (NoteOn 60 0.9)
;; @ 6 tasten :gone
```

| | `offen` in den Ticks 0 bis 6 der Island | im Saal |
| --- | --- | --- |
| A | 0 0 1 1 0 0 0 | Der Ton klingt in 0,4 s aus |
| B | 0 0 1 1 1 1 1 | Der Ton steht. Auch nach dem Einstecken bleibt `offen` um eins zu hoch, und er steht, bis jemand das Programm neu startet |

**Grund für A.** Ein Programm, das An und Aus zählt, bleibt damit immer richtig, ohne dass es an den Ausfall denkt. Der Preis: Das Journal enthält ein Loslassen, das niemand getan hat. Wer es unterscheiden will, liest `ok?`. Ein `:timeout` allein lässt nichts los: Er sagt nur, dass das Gerät schweigt.

**Sätze:** N42 und N43; unter B entfällt N42, und N43 gilt nur für `level` und `audio`.

### F5 Wie schreibt man Licht hinaus? (K5)

**Warum es offen ist.** `kern.md` 1.3 nennt `send`, `output` und `Save` als Wirkungen und sagt nicht, welche wohin gehört. Der Korpus gibt Bilder mit `output` aus, den Ton einmal mit `output` und dreimal mit `:to`, und Licht viermal mit `send`.

**Antworten.**

- **A (Empfehlung) `output` sagt, wie ein Ausgang jetzt aussieht oder klingt: Bild, Ton, Licht. `send` schickt eine Nachricht: OSC, MIDI, eine Zeile an den Arduino.**
- **B `output` nur für Bilder und Ton,** alles andere mit `send`, wie der Korpus.

**Am Programm der Bühne.** SZ-07 gibt am Ende das Saallicht und das Bild aus:

```fuga
(send (dmx-level (port ablauf licht)) -> saal)
(output main bild)
```

| | A | B |
| --- | --- | --- |
| Zeile 84, das Licht | `E-PORT-04`; es heißt `(output saal.licht (port ablauf licht))` | `(send (port ablauf licht) -> saal.licht)` |
| SZ-04, SZ-07, SZ-09, SZ-11 und `i01` | je eine Zeile wird anders | dieselbe Zeile wird anders, weil sie die Lampe nennt (F6 A), behält aber ihr `send` |
| Licht und Bild in einem Programm | eine Form | zwei Formen |
| zwei Islands an derselben Lampe | `E-PORT-01` | `E-PORT-01`, weil die Lampe ein Wert ist und kein Event ([[PORT-10]]) |

**Grund für A.** Bild und Licht sind dasselbe: ein Zustand, der gilt, bis ein neuer kommt. So steht es für Geräte schon in 6.3 („Strom mit Zustand: Bild nach außen (NDI, Spout), DMX“). Eine Nachricht wie „Go“ ist etwas anderes: Zweimal geschickt sind zwei. Wer `output` liest, weiß, dass es bleibt. **Gegenposition.** Unter B unterscheidet man einfacher: Was man sieht und hört, geht mit `output`, was über ein Kabel zu einem Gerät geht, mit `send`. Und unter A warnt [[EFFECT-11]] auch bei einer Lampe, die nur jeden zweiten Tick geschrieben wird; das ist ein Hinweis, kein Fehler.

**Sätze unter A:** N62 bis N66, N72 bis N75, N95 und N96. Unter B nennen N62 und N95 nur Bild und Ton, und dazu kommt „Ein Eintrag eines Geräts der Art `DmxOut` ist ein Wert-Port; `send` schreibt ihn“.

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
| ein Tippfehler | `licht.frnt` ist `E-PORT-04` | aus Kanal 4 wird 41: Eine andere Lampe geht an | `frnt` ist `E-PORT-04` |
| SZ-07, eine Lampe im Saal | `(output saal.licht x)` | `(output saal (dmx {1 x}))` | `(output saal x)` |
| zwölf Lampen (`09-licht`) | ein Eintrag `(par Color :at 1 :count 12)` und eine Liste: `(output licht.par farben)` | eine Zeile, die die Nummern rechnet | zwölf Deklarationen, zwölf Zeilen |

**Grund für A.** Man denkt in Lampen, nicht in Kanälen, und `licht.front` liest sich wie `par.dimmer` in `09-licht`; bringt die Show-Engine Profile, bleibt die Schreibweise. **Gegenposition.** B ist das freieste: Welche Lampe leuchtet, kann das Programm in jedem Tick rechnen; unter A rechnet es die Liste, aber die Kanäle stehen fest. C ist bei einer Lampe am kürzesten.

**Sätze:** N80 bis N89; unter B statt ihrer „`(dmx {k x …})` legt den Kanal `k` auf `x`; Kanäle, die es nicht nennt, sind 0“, unter C „Ein Gerät der Art `DmxOut` steht für eine Lampe; `:at` nennt ihren ersten Kanal, `:type` ihren Typ.“

### F7 Was tut ein Bild, das nicht auf den Bildschirm passt? (K7)

**Warum es offen ist.** [[RASTER-27]] nennt `:stretch`, `:contain` und `:cover` am Ausgang, aber nicht, was ohne Angabe gilt.

**Am Programm der Bühne.** Die Diashow `i02` blendet Fotos über und schreibt `(output main (mix a b …))`, ohne `:fit`. Ein Foto im Format 3:2 auf einem Bildschirm mit 1920 × 1080:

| | auf der Wand |
| --- | --- |
| **A (Empfehlung) `:contain`** | das ganze Foto, links und rechts je 150 Pixel Schwarz |
| **B `:cover`** | der ganze Bildschirm voll, oben und unten fehlen vom Foto je 8 % |
| **C `:stretch`** | der ganze Bildschirm voll, alles 19 % breiter: Aus einem Kreis wird ein Ei |

Dasselbe gilt für den Film in `i03` und für eine Kamera. Ein Bild, das mit `(rel 1.0)` gerechnet ist, hat die Größe des ersten Ausgangs ([[RASTER-16]]) und passt immer; darum sehen die Szenarien unter allen drei Antworten gleich aus. SZ-08 schreibt am schrägen Beamer `:fit :stretch` dazu, und das gilt weiter.

**Grund für A.** Es verliert nichts und verfälscht nichts, und wer die Balken sieht, weiß, was fehlt: `:fit :cover`. **Gegenposition.** B ist auf der Bühne oft das, was man will, schneidet aber still etwas ab, vielleicht einen Kopf oder eine Zeile Text.

**Satz:** N71 mit `:contain`, unter B mit `:cover`, unter C mit `:stretch`.

### F8 Woher kommen die Werte, wenn kein Gerät da ist? (K8)

**Warum es offen ist.** Man baut zu Hause, der Sensor hängt im Museum. Das Programm läuft ohne ihn: Es liest den Startwert, und `ok?` ist falsch. Man will aber sehen, was geschieht, wenn jemand kommt. In den Beispielen des Modells schreiben das die Zeilen `;; @ k …`; ADR-0091 hat sie als Werkzeug entschieden, nicht als Teil der Sprache. NE 8.2 hat für den Trockenlauf entschieden „Nach Drehbuch: Schritte mit Zeit oder Bedingung, die Bedienung und Eingänge liefern“ und die Form offengelassen.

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
(defisland ablauf :tick 60
  :out [(akt Int :init 0)]
  (let [akt (fold (prev akt 0) (port pult op)
              (fn [n c] (match c ((Go) (+ n 1)) ((Stop) 0))))]
    (send akt -> akt)))
```

Das Pult schickt `/pult/Go 1` bei k = 2 und `/pult/Go 0` bei k = 5.

| | `akt` in den Ticks 0 bis 5 der Island | im Saal |
| --- | --- | --- |
| A | 0 0 1 1 1 1 | Standby |
| B | 0 0 1 2 2 2 | Standby, und beim Loslassen läuft die Show los, 25 Minuten zu früh |

**Grund für A.** So arbeiten Taster, und unter B merkt man es erst, wenn man mit dem echten Tablet probt. **Gegenposition.** Ein Sender, der mit „Go 0“ etwas meint, wird unter A nicht gehört; er bekommt `(Events Float)`.

**Sätze:** N14 und N15; unter B entfällt N15.

## Wurzeln und Konflikte ohne Karte

**W1 `:init` oder `:else` an einer Quelle.** NE1 Punkt 2 nennt den Ersatz `:else`, „an der Deklaration oder am Lesen“. An Ports heißt derselbe Wert `:init` ([[PORT-07]], N11 in `korpus/befunde.md`), und SZ-05 schreibt `(abstand Float :from sensor :init 3.0)`. Weil eine Quelle nach dem ersten Wert immer ihren letzten behält, sagen beide dasselbe: was vorher gilt. Empfehlung: An Ausgängen, die man mit `port` oder `:from` liest, heißt es `:init`. `:else` bleibt an Operatoren, die eine Datei lesen, wie `(play film :else …)`, und kommt mit dem zweiten Teil. Kein Programm des Korpus schreibt `:else` an einem Port, also bekommt keines einen Fehler.

**W2 Ein Name, den niemand deklariert.** `(port sensr abstand)` hält heute am Kasten `sources`: „Er kann ein Gerät einer anderen Art oder eine Deklaration nennen“ ([[PORT-18]]). `nd-abschluss.md`, Zeile 379, sagt: „Liest ein Programm etwas, das es nicht gibt, ist das ein Fehler beim Übersetzen“. Mit den Arten dieses Pakets gibt es den Grund zum Warten nicht mehr. Empfehlung: `E-PORT-03`, mit `port` wie mit `:from`; kann der Name aus einem Modul kommen, das nicht im Programm steht, bleibt der Halt ([[MOD-52]]). Das trifft entschiedene Beispiele, die eine Quelle lesen, ohne sie zu deklarieren (ADR-0090, P7, zählte 16; heute halten 33 Beispiele in 24 Notizen am Kasten `sources`, auch aus anderen Gründen). Der Bau gibt ihnen eine Deklaration und nennt jedes unter „For Johannes“; ihre Sätze ändern sich nicht. `15-strich-leben` und `16-abend` lesen `tablet`, `ui` und `pult` ohne Deklaration und bekommen eine.

**W3 Ein Ziel aus zwei Teilen.** [[PORT-13]]: „Hinter `->` steht der Name eines Ziels“, und ein Punkt darin ist heute `E-FORM-03`. `licht.front` (F6 A) und `:to licht.front` brauchen ihn. Empfehlung: An den drei Stellen, die ein Ziel nennen (hinter `->`, hinter `:to`, als erstes Argument von `output`), darf auch `gerät.eintrag` stehen. Das erweitert [[PORT-13]] und nimmt nichts zurück: Kein gültiges Programm ändert sich. Ein Name verdeckt auch ein solches Ziel nicht ([[PORT-14]]).

**W4 Ein `:to` ist kein zweiter Weg.** SZ-02 schreibt `:out [(audio Stereo :to boxen)]` und sendet an `audio`; SZ-07 schreibt `(output speakers …)`. Empfehlung: Beides ist dasselbe. Ein Ausgang mit `:to a` gibt an `a` aus, was die Island an ihn sendet. Nimmt `a` Nachrichten, ist es ebenso dasselbe wie `send`: `:out [(n (Events NoteEvent) :to synth)]` schickt die Noten an `synth`, und das dürfen nach [[PORT-10]] mehrere Islands. An Bild, Ton und Licht verbieten [[PORT-10]] und [[PORT-11]] den zweiten Schreiber damit für beide Wege zugleich.

**W5 Was fehlt, ist kein Fehler.** Ein Sensor ohne `:out` und ein `DmxOut` ohne `:in` haben keinen Typ. `kern.md` 1.4 nennt das eine Baustelle, keinen Fehler: Was sie liest, wartet. Was eine Baustelle im Modell tut, bringt „Löcher und Fehler“. Empfehlung: Bis dahin hält das Modell an einem `OscIn` und `Serial` ohne `:out` und an einem `DmxOut` ohne `:in` an (Kasten). Ein eigener Fehler dafür widerspräche dem entschiedenen Text.

**W6 Eigene Operatoren je Gerät fallen weg.** Der Korpus liest `(texture kamera)`, `(level mic)`, und schreibt `(dmx-level x)`. Nach deiner Karte K1 vom 17.12. liest man ein Gerät über seine Ausgänge. Empfehlung: `(port kamera image)`, `(port mic level)`; `texture`, `level` und `dmx-level` kommen nicht in die Bibliothek. Im Korpus ändern sich SZ-04, SZ-06, SZ-07, SZ-09, SZ-10-konzerttour, SZ-11 und SZ-12, je ein bis zwei Zeilen; `(texture film)` in SZ-08 gehört zum zweiten Teil.

**W7 Was ein Bild-Ausgang annimmt, und die Beispiele mit einer Zahl.** Der Korpus gibt immer ein Raster aus `Color` aus. Entschiedene Beispiele geben auch ein Raster aus `Float` aus ([[RASTER-13]], [[RASTER-16]], [[RASTER-17]], [[RASTER-27]], [[PURE-02]], [[PURE-11]], [[PURE-13]], [[PURE-21]], [[PURE-22]], [[PREV-10]]) und einzelne Zahlen: `(output main 1)` in [[EFFECT-11]] und [[EFFECT-22]], `(output main a)` mit einem `Int` in [[EFFECT-19]], ein Raster aus `Int` in [[PURE-03]]. Empfehlung: `Color` und `Float`; ein Raster aus `Float` ist grau, und man sieht eine Maske oder ein Rauschen, ohne es umzurechnen. Eine Zahl und ein Raster aus `Int` sind `E-TYP-09`: Eine Zahl ist kein Bild, und wer eine schreibt, hat meist das `fill` vergessen. Keiner der Sätze in diesen Notizen sagt etwas über den Typ; der Bau schreibt in den Beispielen mit einer Zahl `(fill (rel 1.0) 1.0)` und nennt jedes unter „For Johannes“.

**W8 Nebel an einem DMX-Kanal.** 6.3 Punkt 7 verlangt für „Geräte, bei denen Halten gefährlich ist: Laser, Motoren, Nebel, Pyrotechnik“, dass die Deklaration einen sicheren Zustand und eine Zeit nennt. Eine Nebelmaschine hängt oft an einem DMX-Kanal, und dort hält alles seinen letzten Wert. Empfehlung: Es bleibt entschieden, und dieses Paket baut es nicht. „Löcher und Fehler“ bringt `:fallback`, auch an einem Eintrag unter `:in`; bis dahin steht in der Beschreibung von `DmxOut`, dass man an ihn nichts Gefährliches hängt.

## Kleine Fragen

**P1 Welche Typen ein Eintrag haben darf.** Empfehlung für `OscIn`: `Float`, `Int`, `Bool`, `String`, Vektoren, `Color`, ein Record aus solchen Feldern, eine Liste davon, und `Events` von jedem davon, von `Unit` und von einem Enum. In einem Record steht eine Liste nur am Ende, weil sonst niemand weiß, wo sie aufhört. `Serial` hat je Eintrag einen Wert, also `Float`, `Int`, `Bool`, `String` und `Events` davon; einen Record baut man im Programm daraus. Anderes ist `E-GERAET-02`. Sätze N8 bis N11.

**P2 Eine Nachricht, die nicht passt.** `/abstand "kaputt"` an einem `Float`. Empfehlung: Sie zählt nicht, auch nicht als Lebenszeichen für `age`, und der letzte Wert bleibt. Eine ganze Zahl an einer Stelle für `Float` passt; viele Sender schicken `1` statt `1.0`, und an einem `Float`-Port ist die 1 nach deiner Karte zu NR-136 auch im Programm 1.0. Umgekehrt passt `1.5` nicht an `Int`. Dass etwas nicht passte, soll nicht still bleiben; die Meldung an `system` bringt „Löcher und Fehler“. Sätze N12, N13 und N16.

**P3 Eine Zeile vom Arduino.** Empfehlung: `Serial` liest Zeilen, die mit LF oder CR LF enden. Getrennt wird durch Komma, Semikolon, Tabulator oder Leerzeichen, `0.4, 1` hat zwei Werte. Der erste gehört zum ersten Eintrag. `Serial.println` und zwei `Serial.print` mit Komma dazwischen genügen auf der anderen Seite. Passt in einer Zeile etwas nicht, zählt die ganze Zeile nicht: Beim Einstecken kommt oft eine halbe an. In die andere Richtung nimmt es Zeilen als Text. Sätze N6, N7 und N94.

**P4 Die Samples des Mikrofons und der Boxen.** Was `level` misst, ist F3. Empfehlung für `audio`: Eine Island im Sample-Takt liest es Sample für Sample, als `Float` bei einem Kanal und `Stereo` bei zweien; eine Island im Block-Takt liest es als `(Block Float n)`, wie `04-audio` und `i01` (Typ mit Größe: ADR-0063, F3). `main` und Islands mit 120 Hz lesen `level`. `AudioOut` nimmt dieselben Typen. Weicht die Rate des Geräts vom Takt der Island ab, rechnet der Host um; das Modell sieht davon nichts. Geglättet wird nicht, wie bei einem Control ([[PORT-28]]). Mehr als zwei Kanäle kommen mit dem Paket zum Ton. Sätze N20 bis N22, N76 bis N79.

**P5 Tasten, Taster, Finger: dreimal dieselben Wörter.** Der Korpus nennt sie `gedrueckt`, `down`, `unten`, `tipp`, `finger` und `touches`. Empfehlung: `pressed` und `released` als Events und `held` für das, was gerade gehalten wird, an `Keyboard`, `Touch` und `Gpio` gleich. Eine Taste ist ein `String` mit dem Namen, den Browser dafür haben (`"a"`, `"Enter"`, `"ArrowUp"`); dazu liefert `Keyboard` `text`, was man tippt, mit Umlauten und Emoji. Wer Umschalt vor dem a loslässt, bekommt für die Taste trotzdem `"A"` zurück, damit keine hängen bleibt. Dass ein Taster prellt, fängt der Host ab. Sätze N27 bis N32 und N39.

**P6 Wo ein Finger ist.** Empfehlung: in der Welt, die die Kamera ohne Angabe zeigt, die Mitte bei (0, 0), y nach oben, wie beim Stift (ADR-0094, Z5). So liegt, was man an `t.pos` zeichnet, unter dem Finger. `:output` nennt die Fläche, ohne Angabe ist es der erste Ausgang. Satz N33.

**P7 MIDI.** Empfehlung: `notes` mit `(NoteOn note velocity)` und `(NoteOff note)` in einem Port, damit ihre Reihenfolge bleibt; `controls` mit `(ControlChange number value)`. Stärke und Reglerwert gehen von 0.0 bis 1.0, Noten von 0 bis 127, in beide Richtungen. Ein `NoteOn` mit Stärke 0 ist ein `NoteOff`, wie der MIDI-Standard es meint; hinaus wird eine sehr leise Note darum nie zur 0. `:channel k` hört nur einen Kanal, ohne Angabe alle; hinaus geht es ohne Angabe auf Kanal 1. Ohne `:device` hört `MidiIn` alle Geräte des Rechners. „Alle Noten aus“ an `MidiOut` (6.3 Punkt 7) kommt mit `:fallback`. Ein Regler, der ein `Control` bewegt, ist ein Binding und gehört zur Show-Engine. Sätze N23 bis N26, N38, N39, N92 und N93.

**P8 Kamera.** Empfehlung: ein Ausgang `image`, ein Raster aus `Color`. Seine Größe steht im Text und springt nicht: `:size`, ohne Angabe 1920 × 1080. Liefert die Kamera etwas anderes, passt der Host es an, wie 6.2 es sagt, ohne es zu verzerren; dass sie abweicht, meldet er an `system`. `:fps` ist ein Wunsch an das Gerät. Fällt sie aus, steht ihr letztes Bild (NE 5.2b), und SZ-07 malt mit `(ok? kamera)` ohne sie weiter. Sätze N34 bis N37.

**P9 `ready?`.** Empfehlung: wahr, sobald die Quelle einmal geliefert hat, und dann, bis das Programm neu startet; `ok?` kann danach wieder falsch werden. Satz N46.

**P10 `age` vor der ersten Nachricht.** Eine unendliche Dauer gibt es nicht ([[TIME-02]]), und eine Quelle liefert kein Unendlich. Empfehlung: Es zählt die Zeit, seit das Gerät im Programm steht. Wer sichergehen will, fragt dazu `ready?`; mit dem Startwert aus K2 A braucht man es selten. Sätze N47 und N48.

**P11 Status eines Ausgabegeräts.** Empfehlung: `(ok? licht)` sagt, ob der Host das Gerät offen hat. `ready?` und `age` gibt es nur an Geräten, die etwas liefern. Sätze N44 und N49.

**P12 Ein Ausgabegerät fehlt.** Empfehlung: Das Programm rechnet dasselbe; nur `ok?` sagt es ihm. Kommt das Gerät wieder, bekommt es sofort den jetzigen Stand von Bild und Licht; Nachrichten aus der Zwischenzeit sind verloren und kommen nicht nach. Grund: Ein „Go“ von vor zwei Minuten, das nach dem Neustart des Tonrechners ankommt, ist schlimmer als keines. Sätze N100 bis N102.

**P13 Von 0.8 zu DMX.** Empfehlung: `Float` von 0.0 bis 1.0 wird ein Kanal, `(round-int (* 255.0 x))`, darunter 0, darüber 255. `Color` belegt drei Kanäle, rot, grün, blau, mit ihren Zahlen, wie sie sind ([[RASTER-53]]: linear). `Int` ist der rohe Wert 0 bis 255. 0.5 wird 128 ([[LIB-22]]). `:count n` macht aus einem Eintrag n Lampen hintereinander, die eine Liste nehmen; so steuert ein Programm eine ganze Reihe mit einer Zeile. Lampen mit Weiß, mit 16 Bit oder einer Kurve kommen mit den Profilen. Sätze N82 bis N88.

**P14 Zwei Einträge auf einem Kanal, zwei Deklarationen für ein Gerät.** Empfehlung: Zwei Lampen auf einem Kanal sind `E-GERAET-02`, ebenso ein Kanal außerhalb von 1 bis 512. Zwei Deklarationen, die dasselbe Gerät öffnen, sind nach E18 Regel 2 „ein Fehler beim Übersetzen“; er bekommt den Code `E-GERAET-04` und steht an beiden, auch in zwei Modulen, wie bei einem doppelten Namen. Woran der Host ein Gerät erkennt, sagt die Tabelle unter N59; ein Gerät, das nicht eingerichtet ist, zählt nicht. Sätze N89 und N59.

**P15 Was durchsichtig ist.** Empfehlung: Auf der Wand ist es schwarz, denn ein Beamer hat nichts dahinter. Wie die linearen Farben in die Werte des Beamers kommen, gehört zu den Fenstern und steht nicht hier. Welche Bilder ein Ausgang annimmt, sagt W7. Sätze N67 bis N68, N69 und N70.

**P16 Raten beim Senden.** `34-protokolle` schreibt `(OscOut qlab … :rate 30)` und fragt, was dann wegfällt (N34.3). Empfehlung: Jedes `send` ist eine Nachricht, keine fällt weg, und `:rate` kommt erst, wenn ein Szenario es braucht. Wer weniger senden will, schreibt `(when (changed? x) (send …))`. Bild und Licht holt sich das Gerät im eigenen Takt; dort ist nichts zu sagen. Grund: Eine Grenze, die Nachrichten streicht, streicht irgendwann ein „Go“. Sätze N90 und N91.

**P17 Angaben, die es nicht gibt, und Angaben, die fehlen.** `(OscIn sensor :prot 9000)`. Empfehlung: Eine Angabe, die die Art nicht kennt, ist `E-GERAET-01`. `:fallback`, `:guard` und `:arm`, die NE und G7 für Geräte nennen, kennt das Modell als Wörter, die ein anderes Paket bringt, und hält an ihnen an. Fehlt eine Angabe, ohne die der Host das Gerät nicht öffnen kann, ist das Programm gültig (`kern.md` 1.4), und `check` gibt den Hinweis `W-HINWEIS-23`. `:at` und `:count` sind Literale, `:universe` zählt ab 0, und `:timeout` nimmt Sekunden als Zahl, wie `:slew` am Control. Sätze N57 und N58.

**P18 Was der Stift noch braucht.** Aus ADR-0094 und aus dem Paket „Gemälde und Animation“ (Pull Request 348, Entwurf ADR-0105, noch nicht auf `main`) kommen drei Reste hierher. Empfehlung: Die Lage des Stifts wird ein Satz (N103, dort als Z5 entschieden). `:fit (FitCurve :tolerance e)` heißt, dass der Host jedes Stück mit `(fit-curve xs :tolerance e)` macht (N104). Eine Zeit je Punkt, damit ein Strich in seinem Rhythmus noch einmal entsteht ([[NR-103]]), braucht keine Installation; die Frage bleibt offen, bis im neuen Jahr das Malen an der Reihe ist.

**P19 Was `(ok? sensor)` sagt, wenn der Sensor schweigt.** Bei einer Kamera merkt der Rechner, dass das Kabel ab ist. Bei OSC merkt er es nicht: Der Port ist offen, ob jemand sendet oder nicht. Empfehlung: `ok?` sagt, ob der Host das Gerät offen hat, und mit `:timeout 2.0` auch, ob es in den letzten zwei Sekunden etwas gesagt hat. So steht einmal oben, was „weg“ heißt, und SZ-05 kann seine Zeile 21, `(< 2.0 (seconds (age sensor)))`, durch `(not (ok? sensor))` ersetzen; beides bleibt richtig. Verworfen: Jede Quelle, die eine Sekunde schweigt, ist nicht ok. Das wäre bei jedem Taster falsch, den niemand anfasst. Ohne Karte, weil kein Programm die Antworten trennt; siehe die drei Zweifel oben. Sätze N44, N45 und N51.

```fuga
(OscIn sensor :port 9000 :timeout 0.06
  :out [(abstand Float :init 3.0)])
(ok? sensor)
;; @ 2 sensor abstand 0.8
```

F F W W W F F: Vor der ersten Nachricht hat der Sensor noch nie gesprochen; in Tick 5 ist die Nachricht 4/60 s alt, also älter als 0,06 s. Ohne `:timeout` steht dort in jedem Tick W.

## Fragen an die Werkzeuge

**T1 Ausfall im Drehbuch.** Empfehlung: Zwei neue Zeilen, `;; @ k g :gone` und `;; @ k g :back`, für ein Gerät `g`. Ohne eine solche Zeile ist jedes eingerichtete Gerät von Anfang an da; `;; @ 0 g :gone` heißt, dass es beim Beginn fehlt, und gilt schon in Tick 0. Sonst tragen die Zeilen Zeiten wie die anderen und kommen im ersten Tick danach an. Ein Wert, den eine Zeile einem Gerät gibt, solange es weg ist, wird abgelehnt. An einem Ausgang vom Typ `(Events Unit)` steht kein Wert, `;; @ 2 knopf pressed`, wie bei einem Trigger. Das ergänzt ADR-0091 und kommt in dieselbe Entscheidung wie K8. Unter K8 A liest die Engine die Zeilen mit demselben Leser wie ein Programm; der Vergleich mit dem Modell deckt sie ab (ADR-0054).

**T2 Ausgaben in Beispielen.** Empfehlung: `effects=` nennt sie wie ein `send`: `effects=0.8->saal.licht`. Ein Bild steht dort, wie `value=` es heute zeigt. Zwei `output` an denselben Ausgang stehen beide da; das Beispiel zeigt, was das Programm tut, nicht was die Wand zeigt.

**T3 Ton im Drehbuch.** `level` schreibt man wie jede Zahl. 48 000 Samples je Sekunde schreibt niemand; `audio` liefert im Modell Stille, und ein Beispiel, das Samples braucht, wartet auf das Paket zum Ton.

## Folgerungen zum Bestätigen

- **Z1** `(port g n)` und `(n Typ :from g)` lesen Geräte wie Islands ([[SRC-02]]); `:read :all` an einem Wert gibt alles, was seit dem vorigen Tick kam ([[PORT-03]]). Ein Eingang nennt den Typ noch einmal, und ein anderer ist nach deiner Karte zu NR-135 ein Typfehler (Pull Request 375).
- **Z2** Die Namen aus dem Korpus werden angepasst: `noten` zu `notes`, das eigene Enum `Note` in SZ-02 zu `NoteEvent`, `touches` und `finger` zu `held`, `bodies` bleibt für das Paket mit dem Tracker. `36-bedienung` liest dazu `f.delta` und ein eigenes Enum `Tipp` von der Tastatur und rechnet in anderen Koordinaten; es wird mit der Bedienoberfläche im neuen Jahr umgeschrieben und hält bis dahin an.
- **Z3** `:on` an einem Eingang (`36-bedienung`: `:from tisch :on :down`) entfällt; `pressed` ist ein eigener Ausgang. Kein anderes Programm schreibt `:on`. [[PORT-01]] zählt `:on` unter den Angaben auf, die ein Eingang kennt; der Satz bleibt, und an `:on` hält das Modell weiter an, bis ein Paket ihm eine Bedeutung gibt oder ihn streicht.
- **Z4** `(output speakers …)` in SZ-07 ist `E-PORT-04`, weil nichts `speakers` deklariert; der Bau schreibt `(AudioOut speakers …)` dazu.
- **Z5** Ein Gerät heißt nicht wie eine Island ([[MOD-15]]); Geräte stehen in der Ordnung der Sender nach ihrem Namen ([[SRC-07]]).
- **Z6** Nach einem Ausfall zählt, was das Gerät als Nächstes liefert. Was währenddessen geschah, ist verloren, auch Events (E18 Regel 3: „sieht für das Programm aus wie Ausfall und Wiederkehr“).
- **Z7** `ok?`, `ready?` und `age` lesen von außen. In einem `:init` im Kopf einer Island sind sie darum `E-FREI-01` ([[PORT-22]]). Satz N50.
- **Z8** Ein Operator darf an Geräte senden, die Nachrichten annehmen ([[EFFECT-07]]). Für `output` sagt es kein Satz, obwohl `(output main 1)` im Körper eines `defop` schon in [[EFFECT-22]] steht; N66 holt es nach.
- **Z9** In einem `every-when` darf man `ok?`, `ready?` und `age` lesen: Es sind Werte, keine Events ([[EVERY-09]]).

## Neuer Wortlaut

Die Sätze unter den Empfehlungen. Der Bau legt sie als Regeln ab, einen Satz je Regel: Geräte und Status ins neue Kapitel 86-devices, `output` und Ziele nach 62-effects und 61-ports, der Stift nach 72-sources. Was unter einer anderen Antwort anders lautet, steht bei der Frage.

### Was ein Gerät liefert

Die ersten Sätze sagen, was aus einer Nachricht am Kabel wird. Das Drehbuch schreibt schon den fertigen Wert; der Bau zeigt diese Sätze darum an einer Funktion des Modells, die aus Adresse und Argumenten macht, was das Gerät liefert.

- **N1 (F1)** „Die Arten `OscIn` und `Serial` nennen ihre Ausgänge selbst: Hinter `:out` steht ein Vektor von Einträgen `(name Typ angaben…)`.“
- **N2 (F1)** „Ein Eintrag von `OscIn` nimmt die Nachrichten mit der Adresse hinter `:at`; ohne `:at` ist die Adresse `/` und der Name des Eintrags.“ `(abstand Float :init 3.0)` hört auf `/abstand`.
- **N3 (F1)** „Nennen zwei Einträge eines Geräts dieselbe Adresse, nehmen beide jede ihrer Nachrichten.“ So liest man einen Regler zugleich als Wert und als Events.
- **N4 (F1)** „Ein Eintrag von `OscIn` mit dem Typ `(Events E)` und einem Enum `E` nimmt die Nachrichten, deren Adresse die hinter `:at`, ein `/` und der Name eines Falls von `E` ist; die Argumente füllen die Felder dieses Falls.“ Mit `(defenum Befehl (Go) (Szene (name String)))` und `:at "/pult"` wird aus `/pult/Szene "Finale"` das Event `(Szene "Finale")`.
- **N5 (F1)** „Die Nachrichten eines OSC-Bündels liefert das Gerät in ihrer Reihenfolge und zur selben Zeit.“ So kommen in SZ-07 um 20:15 zwei Befehle in einem Tick an, der erste zuerst.
- **N6 (P3)** „Ein Gerät der Art `Serial` trennt jede Zeile an Komma, Semikolon, Tabulator und Leerzeichen, wobei mehrere hintereinander als einer zählen, und sein k-ter Eintrag nimmt den k-ten Wert.“ `:out [(wert Float) (taste Bool)]` und die Zeile `0.4, 1` geben 0.4 und wahr.
- **N7 (P3)** „Hat eine Zeile mehr oder weniger Werte, als das Gerät Einträge hat, oder passt einer nicht an seinen Eintrag, liefert das Gerät aus ihr nichts.“
- **N8 (P1)** „Der Typ eines Eintrags von `OscIn` ist `Float`, `Int`, `Bool`, `String`, ein Vektor, `Color`, ein Record mit solchen Feldern, eine Liste davon oder `(Events t)`, wobei `t` einer dieser Typen, `Unit` oder ein Enum mit solchen Feldern ist; ein anderer ist `E-GERAET-02`.“ `(bild (Texture Color))` ist `E-GERAET-02`.
- **N9 (P1)** „Der Typ eines Eintrags von `Serial` ist `Float`, `Int`, `Bool`, `String` oder `(Events t)` mit einem davon; ein anderer ist `E-GERAET-02`.“
- **N10 (P1)** „Steht im Record eines Eintrags eine Liste vor einem anderen Feld, meldet der Prüfer `E-GERAET-02`.“
- **N11 (P1)** „Die Argumente einer Nachricht füllen den Typ der Reihe nach: ein Vektor und ein Record je Feld, eine Liste, bis nichts mehr da ist.“ Mit `(defrecord Person (id Int) (pos Vec2))` und `(leute (List Person) :init (list Person))` geben die Argumente `1 0.2 0.5 2 0.7 0.4` zwei Personen.
- **N12 (P2)** „Passen die Argumente einer Nachricht nicht an den Typ des Eintrags, liefert das Gerät nichts.“
- **N13 (P2)** „Eine ganze Zahl passt an `Float`, und 0, 0.0, 1 und 1.0 passen an `Bool`.“
- **N14 (F9)** „An einen Eintrag vom Typ `(Events Unit)` und an einen Fall ohne Felder passt jede Nachricht, gleich welche Argumente sie hat.“ `/pult/Go`, `/pult/Go 1` und `/pult/Go "jetzt"` sind je ein `(Go)`.
- **N15 (F9)** „An einem Eintrag vom Typ `(Events Unit)` und an einem Fall ohne Felder ist eine Nachricht, deren einziges Argument 0, 0.0 oder falsch ist, kein Event.“ Beispiele unter F9.
- **N16 (P2)** „Eine Nachricht, aus der weder ein Wert noch ein Event wird, zählt für `ok?`, `ready?` und `age` nicht.“
- **N17 (F2)** „[[PORT-07]] gilt auch für einen Eintrag unter `:out`.“ Liest niemand ihn mit `:latest`, braucht er kein `:init`, wie an einer Island. [[PORT-08]] lautet dann: „`E-PORT-02` gilt nicht für Ports von Deklarationen und Geräten, außer für einen Eintrag unter `:out`.“ Beispiele unter F2.
- **N18 (F3)** „Ein Gerät der Art `AudioIn` hat einen Ausgang `level` vom Typ `Float`: die Wurzel aus dem Mittel der Quadrate der Samples seit dem vorigen Wert, am lautesten Kanal.“
- **N19 (F3)** „`level` kommt zu jedem Tick von `show`, also 120-mal je Sekunde.“
- **N20 (P4)** „Ein Gerät der Art `AudioIn` hat einen Ausgang `audio`: Eine Island im Sample-Takt liest ihn bei einem Kanal als `Float`, bei zweien als `Stereo`, und eine Island mit `:tick (block n :of f)` als `(Block Float n)` oder `(Block Stereo n)`.“
- **N21 (P4)** „Liest eine andere Island `audio`, meldet der Prüfer `E-TYP-09`.“ `(port mic audio)` in `main` ist `E-TYP-09`; die Meldung nennt `level`.
- **N22 (P4)** „Eine Zahl hinter `:channels`, die nicht 1 oder 2 ist, meldet der Prüfer mit `E-GERAET-02`.“
- **N23 (P7)** „Ein Gerät der Art `MidiIn` hat die Ausgänge `notes` vom Typ `(Events NoteEvent)` und `controls` vom Typ `(Events ControlChange)`.“
- **N24 (P7)** „Eine Note mit der Stärke 0 liefert ein Gerät der Art `MidiIn` als `NoteOff`.“
- **N25 (P7)** „Stärken und Reglerwerte von MIDI liefert das Gerät geteilt durch 127.“ Der Regler ganz oben ist 1.0.
- **N26 (P7)** „Eine Deklaration `MidiIn` ohne `:device` steht für alle MIDI-Geräte des Rechners und ist da, solange eines da ist.“ Verschwindet eines davon, lässt sie dessen Noten los.
- **N27 (P5)** „Ein Gerät der Art `Gpio` hat die Ausgänge `pressed` und `released` vom Typ `(Events Unit)` und `held` vom Typ `Bool`.“
- **N28 (P5)** „Ein Gerät der Art `Keyboard` hat die Ausgänge `pressed`, `released` und `text` vom Typ `(Events String)` und `held` vom Typ `(List String)`.“
- **N29 (P5)** „`pressed` eines `Keyboard` nennt eine Taste mit dem Namen, den der Standard des W3C ihr gibt (`KeyboardEvent.key`), und `text` liefert, was getippt ist.“ Umschalt und a zusammen: `pressed` liefert `"Shift"` und `"A"`, `text` nur `"A"`.
- **N30 (P5)** „`released` und `held` eines `Keyboard` nennen eine Taste, wie `pressed` sie genannt hat.“
- **N31 (P5)** „Eine Taste, die gehalten wird, liefert kein zweites `pressed`.“ `text` wiederholt, wie das System es einstellt.
- **N32 (P5)** „Ein Gerät der Art `Touch` hat die Ausgänge `pressed` und `released` vom Typ `(Events TouchPoint)` und `held` vom Typ `(List TouchPoint)`.“
- **N33 (P6)** „Die Lage eines `TouchPoint` steht in der Welt, die die Kamera ohne Angabe zeigt.“
- **N34 (P8)** „Ein Gerät der Art `Camera` hat einen Ausgang `image` vom Typ `(Texture Color)`.“
- **N35 (P8)** „`image` ist so groß, wie `:size` sagt, ohne Angabe 1920 × 1080.“
- **N36 (P8)** „Liefert eine Kamera eine andere Größe, füllt der Host `image` mit ihrem Bild, ohne es zu verzerren, und schneidet ab, was übersteht.“
- **N37 (F2)** „Vor der ersten Nachricht ist `level` 0.0, `audio` still, `held` falsch oder leer und `image` durchsichtig.“
- **N38 (P7)** „Das Modul `input` der Bibliothek hat das Enum `NoteEvent` mit den Fällen `(NoteOn (note Int) (velocity Float))` und `(NoteOff (note Int))`.“
- **N39 (P5, P7)** „Das Modul `input` der Bibliothek hat die Records `ControlChange` mit den Feldern `number Int` und `value Float` und `TouchPoint` mit den Feldern `id Int` und `pos Vec2`.“
- **N40 (NE1 Punkt 2)** „Ein Ausgang eines Geräts, der kein Event-Port ist, behält seinen letzten Wert, auch wenn das Gerät schweigt oder verschwindet.“ Was es beim Verschwinden als Letztes liefert, sagen N42 und N43.
- **N41 (`kern.md` 10.3)** „Ein Gerät liefert keinen Wert, in dem eine Zahl NaN oder unendlich ist.“ Der letzte Wert bleibt.

```fuga
(OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
(port sensor abstand)
;; @ 2 sensor abstand 0.8
;; @ 4 sensor :gone
```

3.0 3.0 0.8 0.8 0.8: Der Sensor ist ab Tick 3 weg, sein letzter Wert bleibt (N40).

```fuga
(Gpio knopf :pin 17)
(defisland zaehler :tick 60
  :out [(anzahl Int :init 0)]
  (let [n (+ (prev n 0) (count (port knopf pressed)))]
    (send n -> anzahl)))
;; @ 2 knopf pressed
;; @ 3 knopf pressed
;; @ 8 knopf pressed
```

`n` in den Ticks 0 bis 5: 0 0 2 2 2 3. Zwei Drücke zwischen zwei Ticks zählen beide. k = 2 und k = 3 kommen in Tick 2 an, k = 8 in Tick 5.

### Status

- **N42 (F4)** „Verschwindet ein Gerät, liefert es als Letztes für jede gehaltene MIDI-Note ein `NoteOff` und für alles, was in `held` steht, ein `released`.“ Beispiel unter F4.
- **N43 (F4)** „Verschwindet ein Gerät, liefert es als Letztes an `held`, `level` und `audio`, was vor der ersten Nachricht galt.“ Ein Licht, das dem Mikrofon folgt, geht damit aus und bleibt nicht zufällig hell stehen; „Klang hält nie“ (6.3) gilt so auch am Eingang.
- **N44 (P19)** „`(ok? g)` ist wahr, solange der Host das Gerät `g` offen hat.“
- **N45 (P19)** „Trägt ein Gerät `:timeout t`, ist `(ok? g)` auch falsch, solange seine letzte Nachricht älter als `t` Sekunden ist oder noch keine kam.“ Beispiel unter P19.
- **N46 (P9)** „`(ready? g)` ist wahr, sobald in diesem oder einem früheren Tick eine Nachricht von `g` zugestellt ist.“
- **N47 (P10)** „`(age g)` ist die Zeit des Ticks minus die Sendezeit der letzten Nachricht von `g`, die in diesem oder einem früheren Tick zugestellt ist, eine `Duration`.“
- **N48 (P10)** „Vor der ersten Nachricht ist `(age g)` die Zeit, seit das Gerät im Programm steht.“
- **N49 (P11)** „Nennt `ok?` weder ein Gerät noch eine andere Quelle oder `ready?` oder `age` nichts, das etwas liefert, meldet der Prüfer `E-GERAET-03`.“ `(ok? abstand)` mit einem Namen aus einem `let` ist `E-GERAET-03`. Andere Quellen sind Filme und Dateien; an ihnen hält das Modell an, bis der zweite Teil sie bringt.
- **N50 (Z7)** „`ok?`, `ready?` und `age` lesen.“
- **N51 (P19)** „Dass ein Gerät verschwindet oder wiederkommt, kommt in einer Island an wie eine Nachricht.“
- **N52 (P19)** „Ob ein Gerät da ist, wenn das Programm beginnt, gilt ab Tick 0.“
- **N53 (E18 Regel 2)** „Ändert ein Swap an einem Gerät nichts, bleiben sein letzter Wert und sein Status.“
- **N54 (E18 Regel 3)** „Muss der Host ein Gerät nach einem Swap neu öffnen, verschwindet es für das Programm und kommt wieder.“
- **N55 (E18 Regel 2)** „Ein Eintrag unter `:out`, den ein Swap bringt oder dessen Typ er ändert, beginnt mit seinem `:init`.“
- **N56 (P9)** „Nach einem Neustart hat ein Gerät noch nichts geliefert.“ `ready?` ist also falsch, `age` zählt neu, und bis zum ersten Wert gilt `:init`.
- **N57 (P17)** „Eine Angabe, die die Art eines Geräts nicht kennt, meldet der Prüfer mit `E-GERAET-01`.“
- **N58 (P17)** „Fehlt einem Gerät eine Angabe, ohne die der Host es nicht öffnen kann, ist es nicht da, und `check` gibt den Hinweis `W-HINWEIS-23`.“
- **N59 (P14)** „Stimmen zwei eingerichtete Geräte einer Art in allen Angaben überein, an denen der Host sie erkennt, meldet der Prüfer `E-GERAET-04` an beiden.“

```fuga
(OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
(seconds (age sensor))
;; @ 3 sensor abstand 0.8
```

In den Ticks 0 bis 3: 0, 2/120, 1/120 und 3/120 Sekunden. Die Nachricht trägt die Zeit 3/120 s und kommt in Tick 2 an, der bei 4/120 s liegt.

```fuga
(Gpio knopf :pin 17)
[(ok? knopf) (ready? knopf)]
;; @ 2 knopf pressed
;; @ 6 knopf :gone
```

[W F] [W F] [W W] [W W] [F W] [F W].

Die Angaben, die jede Art kennt; an jeder, die etwas liefert, dazu `:timeout`:

| Art | Angaben | ohne sie nicht eingerichtet | daran erkennt der Host es |
| --- | --- | --- | --- |
| `OscIn` | `:port`, `:out` | `:port` | `:port` |
| `Serial` | `:device`, `:baud` (sonst 9600), `:out` | `:device` | `:device` |
| `AudioIn` | `:device`, `:channels` (sonst 1), `:rate` (sonst 48000) | keine; ohne `:device` das Standardgerät | `:device` |
| `MidiIn` | `:device`, `:channel` | keine; ohne `:device` alle | `:device`, `:channel` |
| `Gpio` | `:pin`, `:invert` | `:pin` | `:pin` |
| `Keyboard` | `:device` | keine | `:device` |
| `Touch` | `:device`, `:output` | keine | `:device` |
| `Camera` | `:device`, `:size`, `:fps` | keine | `:device` |
| `Pen` | wie heute (P8 in ADR-0090) | keine | `:device` |
| `AudioOut` | `:device`, `:channels` (sonst 2), `:rate` (sonst 48000) | keine | `:device` |
| `DmxOut` | `:universe`, `:protocol`, `:address`, `:in` | `:universe` | `:universe`, `:address` |
| `OscOut` | `:address`, `:port` | beide | beide |
| `MidiOut` | `:device`, `:channel` (sonst 1) | `:device` | `:device`, `:channel` |

Kein `:device` und `:device :default` sind dasselbe.

### Namen und Text

- **N60 (W2)** „Nennt `port` oder `:from` einen Namen, den im Programm weder eine Island noch eine Deklaration trägt und der nicht `main`, `show` oder `system` ist, meldet der Prüfer `E-PORT-03`.“ `(port sensr abstand)` ist `E-PORT-03`; die Meldung nennt `sensor`.
- **N61** „Ein Text, den ein Gerät liefert, steht in der Normalform NFC.“ Ein „ä“ kann als ein Zeichen oder als „a“ mit Punkten darüber kommen. Seit deiner Karte 5 vom 22.12. (Pull Request 374) sind Texte gleich, wenn ihre Codepunkte gleich sind; ohne diesen Satz wäre das „ä“ einer Tastatur manchmal nicht das „ä“ im Programm. Jenes Paket hat die Frage hierher gegeben.

### Was hinausgeht

- **N62 (F5)** „`(output a x)` legt fest, was der Ausgang `a` von diesem Tick an zeigt, spielt oder leuchtet.“
- **N63 (F5, 6.3)** „Ein Ausgang für Bild oder Licht bleibt bei dem, was zuletzt an ihn ausgegeben wurde, solange kein `:fallback` etwas anderes sagt.“
- **N64 (F5, 6.3)** „Gibt niemand mehr etwas an ein Gerät der Art `AudioOut` aus, blendet es in höchstens einem Block aus und ist dann still.“
- **N65 (F5)** „Gibt ein Tick mehrmals an denselben Ausgang aus, gilt das Letzte in der Folge von [[EFFECT-14]].“
- **N66 (F5, Z8)** „Ein Operator darf mit `output` an jeden Ausgang des Programms ausgeben.“
- **N67 (W7)** „Ein Bild-Ausgang nimmt ein Raster aus `Color` oder `Float` mit zwei Achsen; anderes ist `E-TYP-09`.“
- **N68 (W7)** „Ein Raster aus `Float` zeigt ein Bild-Ausgang als Grau, `v` wie `(rgb v v v)`.“
- **N69 (P15, 6.3)** „Ein Bild-Ausgang ist vor dem ersten Bild schwarz.“
- **N70 (P15)** „Wo ein Bild durchsichtig ist, zeigt der Ausgang schwarz.“
- **N71 (F7)** „Hat ein Bild eine andere Größe als sein Ausgang, gilt ohne `:fit` `:contain`.“
- **N72 (F5)** „Ein Programm ohne `Venue` hat einen Bild-Ausgang, `main`.“
- **N73 (F5)** „Die Bild-Ausgänge eines Programms mit einer `Venue` sind die `Output`, die sie nennt.“ Mit `(Venue Foyer (Output wand :display 1))` ist `(output main bild)` also `E-PORT-04`.
- **N74 (F5, W4)** „Ein Ausgang einer Island mit `:to a` gibt an `a` aus, was die Island an ihn sendet, wenn `a` ein Ausgang für Bild, Ton oder Licht ist, und sendet es an `a`, wenn `a` Nachrichten nimmt.“
- **N75 (F5, W4)** „Geben zwei Islands an denselben Ausgang aus, meldet der Prüfer `E-PORT-01`.“
- **N76 (P4)** „Ein Gerät der Art `AudioOut` nimmt aus einer Island im Sample-Takt `Float` und `Stereo` und aus einer mit `:tick (block n :of f)` `(Block Float n)` und `(Block Stereo n)`; anderes, auch aus einer anderen Island, ist `E-TYP-09`.“ Den Ton eines Films oder einer Datei, den auch `main` ausgeben kann, bringt der zweite Teil dazu.
- **N77 (P4)** „`Float` klingt an einem Gerät der Art `AudioOut` auf allen Kanälen gleich.“
- **N78 (P4)** „An einem Gerät mit einem Kanal klingt `Stereo` als Mittel aus links und rechts.“
- **N79 (P4)** „Ein Sample unter −1.0 oder über 1.0 spielt ein Gerät der Art `AudioOut` als −1.0 oder 1.0.“
- **N80 (F6)** „Ein Gerät der Art `DmxOut` nennt seine Lampen selbst: Hinter `:in` steht ein Vektor von Einträgen `(name Typ :at kanal)`.“ Fehlt `:at` an einem Eintrag, ist er `E-GERAET-02`.
- **N81 (F6, W3)** „`g.n` nennt als Ziel den Eintrag `n` des Geräts `g`; gibt es `g` nicht oder hat es keinen, meldet der Prüfer `E-PORT-04`.“ In einem anderen Modul steht der Vorsatz davor, `l/licht.front` ([[MOD-21]]).
- **N82 (P13)** „Der Typ eines Eintrags unter `:in` ist `Float`, `Color` oder `Int`; ein anderer ist `E-GERAET-02`.“
- **N83 (F6, P13)** „Ein Eintrag mit `:count n` steht für n Lampen auf den Kanälen hintereinander und nimmt eine Liste seines Typs, je Lampe ein Element.“ `(par Color :at 1 :count 12)` belegt die Kanäle 1 bis 36.
- **N84 (P13)** „Ist die Liste kürzer als n, sind die übrigen Lampen aus; ist sie länger, fallen die letzten Elemente weg.“
- **N85 (P13)** „Ein Element vom Typ `Float` setzt seinen Kanal auf `(round-int (* 255.0 x))`, mit `x` auf 0.0 bis 1.0 begrenzt.“
- **N86 (P13)** „Ein Element vom Typ `Color` setzt drei Kanäle hintereinander ebenso auf `r`, `g` und `b`.“
- **N87 (P13)** „Ein Element vom Typ `Int` setzt seinen Kanal auf den Wert, auf 0 bis 255 begrenzt.“
- **N88 (P13)** „Ein Kanal, an den noch nichts ausgegeben ist, steht auf 0.“
- **N89 (P14)** „Liegt ein Kanal eines Eintrags nicht zwischen 1 und 512 oder in zwei Einträgen zugleich, meldet der Prüfer `E-GERAET-02`.“
- **N90 (P16)** „Ein Gerät der Art `OscOut` nimmt Nachrichten vom Typ `OscMessage`.“
- **N91 (P16)** „`(osc adresse x …)` ist eine `OscMessage` aus einer Adresse und Werten vom Typ `Float`, `Int`, `Bool`, `String`, eines Vektors oder `Color`.“ `(osc "/blob" 3 (vec2 0.5 0.25))` hat drei Argumente: 3, 0.5 und 0.25.
- **N92 (P7)** „Ein Gerät der Art `MidiOut` nimmt `NoteEvent` und `ControlChange`.“
- **N93 (P7)** „Eine Stärke oder ein Reglerwert x geht an MIDI als `(round-int (* 127.0 x))`, mit `x` auf 0.0 bis 1.0 begrenzt, und die Stärke eines `NoteOn` als mindestens 1.“
- **N94 (P3)** „Ein Gerät der Art `Serial` nimmt `String`, eine Zeile je Nachricht.“
- **N95 (F5)** „Ein `send` an einen Ausgang für Bild, Ton oder Licht meldet der Prüfer mit `E-PORT-04`.“
- **N96 (F5)** „Ein `output` an einen Namen, der kein Ausgang für Bild, Ton oder Licht ist, meldet der Prüfer mit `E-PORT-04`.“
- **N97 (6.5 Punkt 6)** „Am Bildausgang wird, was nicht endlich ist, Schwarz.“
- **N98 (6.5 Punkt 6)** „Am Klangausgang wird es Stille, mit kurzem Aus- und Einblenden.“
- **N99 (6.5 Punkt 6)** „Ist ein Wert für Licht nicht endlich, bleibt der Kanal bei seinem letzten; eine Nachricht mit einer Zahl, die nicht endlich ist, wird nicht gesendet.“
- **N100 (P12)** „Ob ein Gerät für Ton, Licht oder Nachrichten da ist, ändert außer `(ok? g)` nichts an dem, was ein Programm rechnet.“
- **N101 (P12)** „Kommt ein Gerät für Bild oder Licht wieder, bekommt es zuerst, was zuletzt an es ausgegeben wurde.“
- **N102 (P12)** „Eine Nachricht an ein Gerät, das nicht da ist, ist verloren.“

```fuga
(DmxOut licht :universe 1 :in [(reihe Float :at 1 :count 3)])
(for-each [x (list 0.2 0.4 1.0)] (output licht.reihe (list x x x)))
```

Die drei `output` gehen an denselben Ausgang; es gilt das letzte (N65), und alle drei Lampen stehen auf 255. Wer drei verschiedene will, gibt einmal eine Liste aus: `(output licht.reihe (list 0.2 0.4 1.0))` gibt 51, 102 und 255.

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
;; @ 2 knopf pressed
;; @ 3 knopf pressed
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

- **N103 (P18)** „Die Lage in einem `PenSample` steht in der Welt, die die Kamera ohne Angabe zeigt.“
- **N104 (P18)** „Mit `:fit (FitCurve :tolerance e)` ist die Kurve eines Stücks `(fit-curve xs :tolerance e)` über seine Punkte `xs`.“

### Codes

| Code | Wann | Reparatur |
| --- | --- | --- |
| `E-GERAET-01` | eine Angabe, die die Art nicht kennt (N57) | die Angaben der Art nennt die Meldung; ähnlich geschriebene zuerst |
| `E-GERAET-02` | ein Eintrag mit falschem Typ oder Kanal, eine falsche Zahl von Kanälen (N8 bis N10, N22, N82, N89) | Typ oder Kanal ändern |
| `E-GERAET-03` | `ok?`, `ready?` oder `age` an etwas, das kein passendes Gerät ist (N49) | den Namen der Deklaration schreiben |
| `E-GERAET-04` | zwei Deklarationen öffnen dasselbe Gerät (N59) | eine davon streichen |
| `W-HINWEIS-23` | ein Gerät ist nicht eingerichtet (N58) | die Angabe ergänzen, oder so lassen, solange das Gerät fehlt |

## Was das aus den acht Installationen macht

Unter allen Empfehlungen, zusammen mit den Paketen, die schon bereitliegen (374, 375, 380, 349, 365):

| Programm | was sich im Text ändert | was dann noch fehlt |
| --- | --- | --- |
| `i01-mikro-licht` | `(output licht.hell hell)` und `:in [(hell Float :at 1)]`; `(port mic level)` spart die Island | wie es dasteht: `rms` über einen Block |
| `i02-diashow` | nichts | Bilder aus Dateien (zweiter Teil) |
| `i03-sensor` | `:out [(wert Float :init 9.0)]` | der Film und sein Ton, `silence` (zweiter Teil) |
| `i04-uhr` | nichts | Schrift, Datei, Uhrzeit (zweiter Teil; Schrift: eigenes Paket) |
| `i05-abstimmung` | nichts | `WebPage`, `bars` |
| `i06-boden` | `:out [(leute (List Person) :init (list Person))]` | `circle`; muss ohnehin umgeschrieben werden |
| `i07-sequencer` | nichts | `midi->hz` |
| `i08-exponat` | `pressed` statt `gedrueckt` | `CsvLog` (zweiter Teil) |

An Geräten und Ausgängen aus Hardware und Netz hält dann keines mehr an außer `i05`.

## Was der Bau an entschiedenen Regeln ändert

- [[PORT-08]] bekommt die Ausnahme aus N17 (K2 A). Seine Beispiele deklarieren ihre Quelle (W2).
- [[PORT-13]] lässt an einem Ziel `g.n` zu (W3); sein Beispiel mit einem Ausdruck hinter `->` bleibt `E-FORM-03`.
- [[SRC-01]]: Das zweite Beispiel, `(MidiIn midi)` mit `(port midi noten)`, bekommt `E-PORT-03`; die Art heißt den Ausgang `notes`.
- [[PORT-10]], [[PORT-11]]: Die Beispiele mit `:to mix` bekommen `E-PORT-04`, weil nichts `mix` deklariert, und je ein neues mit `:to boxen` zeigt `E-PORT-01`.
- [[EFFECT-11]], [[EFFECT-19]], [[EFFECT-22]] und [[PURE-03]]: Ihre Beispiele geben eine Zahl oder ein Raster aus `Int` aus; der Bau schreibt ein Raster aus `Float` oder `Color` (W7). [[PURE-13]] gibt an `wand` in einer `Venue` aus und bleibt.
- [[PORT-33]], [[EFFECT-07]], [[EFFECT-20]], [[RASTER-13]], [[RASTER-16]], [[RASTER-17]], [[RASTER-27]], [[MATCH-08]], [[EFFECT-10]]: Beispiele, die heute an `library`, `sources` oder `outputs` halten, bekommen ein Ergebnis.
- 33 Beispiele in 24 Notizen, die am Kasten `sources` halten: jedes bekommt ein Ergebnis, eine Deklaration oder einen anderen Kasten. „For Johannes“ nennt jedes, dessen Regel entschieden ist.
- Die Kästen `sources` und `outputs` gehen; `builtin-targets` bleibt für `show` (Show-Engine) und `system` („Löcher und Fehler“). Neu ist ein Kasten für den Typ `Block` und für ein Gerät, dessen Einträge fehlen (W5).

## Belege

Gerechnet am 22.12.2026 mit `python model/spec.py run`, eine Island mit 120 Hz an der Stelle des Geräts und `main` als Leser; was sie in ihrem Tick k sendet, trägt die Zeit k/120 s wie eine Zeile `;; @ k`. F2 und P19 auf `main` bei bc2cdbd, F4 und F9 auf dem Zweig von Pull Request 375 (8732851), weil Events eines Enums auf `main` noch nicht über einen Port gehen.

| Beispiel | nachgestellt mit | Ergebnis |
| --- | --- | --- |
| F2 B | `:init 0.0`, `(when (= k 6) (send 3.0 -> abstand))` | W W W W F F |
| F2 A | `:init 3.0`, sonst gleich | F F F F F F |
| P19 | ein zweiter Ausgang trägt die Sendezeit, `ok` ist `(<= (- (seconds now) zeit) 0.06)` nach der ersten Nachricht | F F W W W F F |
| F4 A und B | `NoteOn` bei k = 2, `NoteOff` bei k = 6 oder nie | 0 0 1 1 0 0 0 und 0 0 1 1 1 1 1 |
| F9 B | `(Go)` bei k = 2 und k = 5 | 0 0 1 2 2 2 |

Alle anderen Ergebnisse sind von Hand gerechnet. Eine Prüfung mit frischem Blick hat sie am 22.12.2026 nachgerechnet und 34 Einwände gegen die erste Fassung (fa860ec) erhoben, 10 davon zwingend; sie sind eingearbeitet, und keiner hat ein Ergebnis eines Beispiels umgestoßen außer F9, dem ein Satz fehlte (N14).

## Nachtrag 1, 22.12.2026, 19:30 UTC: deine Antworten

| Karte | Antwort | Uhrzeit (UTC) |
| --- | --- | --- |
| 1 Wo steht, was ein Sensor liefert, etwa sein Abstand? | „Oben, bei der Deklaration“ (A, empfohlen) | 19:28:24 |
| 2 Was gilt, bevor ein Sensor seinen ersten Wert schickt? | „Ein Startwert muss dastehen“ (A, empfohlen) | 19:24:20 |
| 3 Was misst `level` am Mikrofon? | „Den mittleren Pegel“ (A, empfohlen) | 19:24:38 |
| 4 Das Keyboard-Kabel rutscht heraus, eine Taste ist gedrückt. Was nun? | „Das Gerät lässt los“ (A, empfohlen) | 19:24:47 |
| 5 Schreibt man Licht mit `output` wie ein Bild oder mit `send`? | „Mit output, wie Bild und Ton“ (A, empfohlen) | 19:25:03 |
| 6 Wo steht, welche Lampe auf welchem DMX-Kanal liegt? | „Einmal oben, mit Namen“ (A, empfohlen) | 19:25:14 |
| 7 Ein Foto 3:2 auf 1920 × 1080, nichts dazu geschrieben: Was sieht man? | „Das ganze Foto, mit Balken“ (A, empfohlen) | 19:25:28 |
| 8 Zu Hause fehlt der Sensor. Woher kommen die Werte zum Proben? | „Aus Zeilen am Ende der Datei“ (A, empfohlen) | 19:25:41 |
| 9 Ein Knopf schickt 1 beim Drücken, 0 beim Loslassen: ein Go oder zwei? | „Ein Go, die 0 zählt nicht“ (A, empfohlen) | 19:25:56 |

Die Sätze zu den neun Karten gelten so, wie sie oben unter A stehen. Karte 1 hast du im Projekt-Chat beantwortet, auf einer Karte mit derselben Frage und denselben drei Antworten in kürzeren Worten.

## Nachtrag 2, 22.12.2026, 19:33 UTC: der Bau

Auf die Karte „Soll ich ‚Geräte und Ausgänge‘ jetzt bauen, mit deinen neun Antworten?“ hast du um 19:30:14 UTC „Ja, bauen“ gewählt. Regeln, Beispiele und Code kommen in den Pull Request 403. Die Karte fragte nur nach dem Bau; was ohne Karte entschieden wird, entscheidet weiter dein Merge.

## Nachtrag 3, 22.12.2026, 21:00 UTC: vier Sätze, die der Bau gebraucht hat

Beim Bauen fehlte an vier Stellen ein Satz. Jeder folgt aus Entschiedenem oder aus den Sätzen oben, hat keine Karte und steht in der Entscheidung einzeln; dein Merge entscheidet ihn.

- **N105 (P9, P10)** „Was ein Gerät beim Verschwinden liefert, zählt für `ready?` und `age` nicht.“ Sonst wäre ein Mikrofon, das nie etwas sagte, nach dem Ausstecken `ready?`, denn nach N43 liefert es dann noch einmal Stille.
- **N106 (W2)** „Liest `port` oder `:from` eine Deklaration, die keinen solchen Ausgang hat, meldet der Prüfer `E-PORT-03`.“ N60 nennt nur Namen, die nichts deklariert. `(port hell wert)` an einem Control und `(port boxen audio)` an einem `AudioOut` hielten sonst weiter an.
- **N107 (F2)** „Ein `:init` unter `:out` eines Geräts ist umgebungsfrei; was dort liest, Zustand hat oder wirkt, meldet der Prüfer mit `E-FREI-01`.“ So gilt es an einer Island ([[PORT-22]]).
- **N108 (F1, F6)** „Nennt ein Gerät zwei Einträge gleich, meldet der Prüfer `E-NAME-02`.“ So gilt es an einer Island ([[PORT-02]]).

Eine Frage bleibt offen, [[NR-155]]: was `MidiOut` mit einer Note tut, deren Nummer über 127 oder unter 0 liegt. Das Modell hält dort an, wo es die Nachricht für das Kabel macht; was ein Programm rechnet, hängt daran nicht. Empfohlen ist: Sie geht nicht hinaus.

## Nachtrag 4, 22.12.2026, 22:45 UTC: was die Durchsicht des Baus ergab

Kein Satz kommt dazu und keiner ändert sich. Zwei Dinge gehören in dieses Dokument:

- **N63 und 6.3.** N63 sagt: „Ein Ausgang für Bild oder Licht bleibt bei dem, was zuletzt an ihn ausgegeben wurde, solange kein `:fallback` etwas anderes sagt.“ Entschieden ist seit dem 02.12. aber auch, dass ein Bild in `:installation` ohne Angabe nur 30 Sekunden stehen bleibt und dann nach Schwarz blendet; „die Vorgabe dort ist also die Kette `[:last-frame 30.0 :black]`“ (`ne-abschluss.md` 6.3 Punkt 2). Beides gilt: Diese Vorgabe ist ein `:fallback`, das etwas anderes sagt. Für deine kleine Installation heißt das: Liefert das Programm kein Bild mehr, ist die Wand gut eine halbe Minute später schwarz, und das Licht bleibt, wie es war.
- **Eine Frage bleibt offen, [[NR-156]]:** ob ein Gerät, ein Control oder ein Trigger `main`, `show` oder `system` heißen darf. Kein Text sagt es. Empfohlen ist nein, wie bei einer Island. Das Modell hält bis dahin an einer solchen Deklaration an.
