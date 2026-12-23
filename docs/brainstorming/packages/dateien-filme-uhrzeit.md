# Dateien, Filme und Uhrzeit: Fragen zum Entscheiden

Paket Dateien, Filme und Uhrzeit, [Issue #419](https://github.com/fugator/fugator/issues/419), der zweite Teil von „Geräte und Ausgänge“ ([Issue #398](https://github.com/fugator/fugator/issues/398), Pull Request 403). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei 83a459c. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Das Paket sagt, wie Filme, Fotos, Töne und Daten aus Dateien in ein Programm kommen, wie ein Programm ein Protokoll und Bilder auf die Platte schreibt und wie es mit Uhrzeit und Datum umgeht. Danach fehlt den kleinen Installationen `i02`, `i03`, `i04` und `i08` aus Pull Request 395 nur noch die Schrift im Bild.
2. Acht Punkte bekommen eine Karte (K1 bis K8), bei jedem empfehle ich A.
3. So sieht es dann aus. Kommt jemand näher als einen Meter, läuft der Film von vorn, und abends ab 18:30 leiser:

   ```fuga
   (OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
   (Video film :file "wal.mp4")
   (AudioOut boxen)
   (let [t    (time-true (< (port sensor abstand) 1.0))
         laut (if (time-between? wall-clock.time 18:30 08:00) 0.3 1.0)]
     (output main  (texture film t))
     (output boxen (* laut (audio film t))))
   ```

4. Ohne Karte entscheidet dein Merge 8 Wurzeln und Konflikte, 18 kleine Fragen, 2 Fragen an die Werkzeuge und 7 Folgerungen. 121 Sätze kommen neu dazu; ihr Wortlaut steht unten.

## Worum es geht

**Umfang.** Der Rest der Gruppe NG aus `kern.md` 10.3, den Teil 1 hierher verschoben hat: Daten, Bilder, Filme und Töne aus Dateien, Protokolldateien, Uhrzeit und Datum. Dazu ein Typ für Zeitpunkte. Du hast ihn am 22.12.2026 um 19:22:22 UTC mit „Ja, alle vier“ auf die Karte „Sollen wir diese vier Lücken jetzt angehen?“ in Auftrag gegeben; dort stand: „Ein Typ für Zeitpunkte käme in den zweiten Teil von ‚Geräte und Ausgänge‘. […] Wie sie genau aussehen, entscheidest du danach auf Karten.“

**Grenze.**

| Was | Wohin |
| --- | --- |
| Öffnungszeiten als Deklaration (`Schedule` in 03-foyer), Ausnahmen, Feiertage | Show-Engine (NK). Hier steht nur, wie ein Programm selbst nach der Uhr schaut |
| `Timeline`, `Clip`, Timecode, Einblenden eines Clips | Show-Engine (NK); ein Clip liest seinen Film mit der Zeit der Timeline, wie K1 A es für jedes Programm sagt |
| Schrift laden und Text ins Bild setzen (`Font`, `layout`, `draw-text`) | im neuen Jahr, mit dem Zeichnen und der Bedienoberfläche |
| Daten aus dem Netz (HTTP, WebSocket) | späteres Paket. Es liest dieselben Texte mit denselben Sätzen wie eine Datei hier |
| 3D-Modelle, Farbtabellen (`film.cube`), Shader-Dateien | spätere Pakete |
| ein ganzes Stück als Video ausgeben (N35.7) | ein Kommando des Hosts, kein Programm |
| Werte speichern und nach einem Neustart weiterführen | gibt es schon: `Stored` ([[STORE-01]] bis [[STORE-31]]) |

**Stand.** `python model/spec.py run` hält an `Video`, `Images`, `File`, `CsvLog`, `wall-clock` und `format-time` an (Kasten `library`), an `08:00` und `2026-12-24` meldet es `E-BLATT-01`. Im Korpus deklarieren sieben Dateien einen Film oder Ton, eine spielt einen Ton ohne Deklaration, eine liest die Uhr, eine nennt Öffnungszeiten und zwei schreiben Dateien.

**Womit ich gerechnet habe.** Das Modell kennt keine Datei und keine Uhr; die Ergebnisse habe ich von Hand aus den Sätzen gerechnet. Den Automaten aus F1 habe ich im Modell nachgestellt (unter „Belege“). `main` rechnet mit 60 Hz.

**So liest du es.** Nach ADR-0079 bekommt eine Karte, was man beim Schreiben oder auf der Bühne spürt, an einem Programm eines Szenarios oder des Korpus, oder wo du eine willst. Fünf Karten stehen an `i02`, `i03`, `i04` und `i08`, vier der acht kleinen Installationen aus Pull Request 395, weil kein Szenario eine Datei austauscht, einen Film auf einen Besucher hin startet oder ein Protokoll schreibt; diese acht sind das Maß des ersten Baus. K4 gibt es, weil du den Typ für Zeitpunkte auf Karten entscheiden willst. Alles andere steht hier mit Empfehlung und Grund, und dein Merge entscheidet es; die Entscheidung nennt dann jeden Punkt einzeln (ADR-0047 Satz 4).

**Zusagen.** [[ZS-10]] (Noch einmal gleich): Die Wanduhr mit ihrer Zone, der Inhalt einer Datei und ihr Status sind Eingänge des Ticks und stehen im Journal (Z1). [[ZS-19]] und [[ZS-25]] (Zustellung): Ein neuer Inhalt kommt an wie eine Nachricht, zwischen zwei Ticks. [[ZS-26]] bis [[ZS-29]] (Swap und Neustart): Unter K1 A führt das Programm die Stelle in einem Film, und dafür gilt, was für jeden Zustand gilt; auch die Kurzform `:on` ist eine solche Zelle. Die Gesetze [[ZS-20]] bis [[ZS-24]] rechnen ohne Drehbuch, also ohne Dateien und Uhr.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Karte | Programm von der Bühne | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| F1 Wer sagt, wo ein Film steht? | **K1** | `i03`; SZ-07, die Musik im Finale | A: Pause und Sprung sind gewöhnliche Zeit. B: ein falsches Bild bei jedem Neustart. C: für jede Bewegung eine Angabe, und in SZ-07 steht die Stelle zweimal | E18 Regel 1, Zeile „Nativer Operator“ (W3) |
| F2 Was zeigt ein Film nach seinem Ende? | **K2** | `i03`, der Besucher bleibt länger als der Film | A: das letzte Bild. B: nichts, also schwarz | keiner |
| F3 Wie schreibt man 18:30 ins Programm? | **K3** | 03-foyer, `:from 08:00`; Licht ab 18:30 | A: `18:30`. B: ein Aufruf. C: ein Text, dem man nicht ansieht, dass er eine Uhrzeit ist | [[READ-20]], unter A zu ändern |
| F4 Was für ein Wert ist ein Zeitpunkt? | **K4** | dein Auftrag; eine Messung mit Millisekunden seit 1970 | A: eigener Typ. B: derselbe wie `now`, Verwechseln fällt nicht auf. C: große Zahlen, Sekunden und Millisekunden fallen nicht auf | keiner |
| F5 Eine Zeile einer Datei ist kaputt | **K5** | `i04`, die Termine | A: Die Tafel zeigt weiter den alten Stand. B: Ein Termin fehlt, und niemand merkt es | E18 Regel 9: „ein fehlgeschlagenes Neuladen behält das Alte“; unter B zu ändern |
| F6 Jemand legt im Museum ein Foto in den Ordner | **K6** | `i02`, die Diashow | A: Es erscheint, wenn das Programm es erlaubt. B: Es erscheint immer | E18 Regel 9: unter A eine Ausnahme, die im Programm steht, unter B zu ändern |
| F7 Was steht in einer Zeile des Protokolls? | **K7** | `i08`, der Zähler am Exponat | A: Datum und Uhrzeit stehen von selbst davor. B: nur, was man hinschreibt | keiner |
| F8 Wie groß ist ein Film? | **K8** | SZ-05, Wolken über dem Film; SZ-08 | A: so groß wie der Ausgang, alles lässt sich verrechnen. B: so groß wie die Datei; auf einem Beamer mit 1920 × 1200 bleibt die Leinwand schwarz | [[RASTER-27]] (W5) |
| W1 bis W8 | keine | | Konflikte, die entschiedener Text oder die Karten beantworten, und Wurzeln, die kein Programm der Bühne trennt | jeweils genannt |
| P1 bis P18, T1, T2, Z1 bis Z7 | keine | | kleine Fragen, Werkzeuge, Folgerungen | |

## Was schon gilt

| Was gilt | Quelle | Regeln auf `main` |
| --- | --- | --- |
| „Eine Quelle liefert immer einen Wert, nämlich den letzten, sonst ihren Ersatz (`:else` an der Deklaration oder am Lesen), sonst den neutralen ihres Typs (durchsichtiges Bild, Stille, keine Events). Daneben liefert sie ihren Status als Wert: `(ok? q)`, `(ready? q)`, `(age q)`.“ | `ne-abschluss.md` NE1 Punkt 2 | [[PORT-08]] zitiert es |
| „Datei fehlt: `check` meldet es vor dem Start; verschwindet sie im Betrieb, liefert `(play film)` den Ersatz.“ | NE1, Durchgang an `19` | keine |
| Quellen „können fehlen oder zu spät sein (Gerät, Datei, Netz, Dienst, etwas lädt noch): Das ist kein Fehler des Programms.“ | NE1 Punkt 2 | keine |
| „Die Ladeart heißt `:preload`, wie in `37`: `:at-start` (Standard; bei einem Swap heißt das vor dem Umschalten), `:on-cue`, `:on-use`. Dateien mit berechnetem Pfad lädt der Host immer bei Benutzung“ | `nd-abschluss.md` N14 (c), E18 Regel 7 | keine |
| „Dateien: Neuladen an der Tick-Grenze mit Inhalts-Hash im Journal; abschaltbar (an beim Entwickeln, aus bei gesperrter Show); ein fehlgeschlagenes Neuladen behält das Alte.“ | E18 Regel 9 | keine |
| „Bis NL es anders festlegt, gilt für `:installation`, was für `:show` gilt“ | `nd-abschluss.md`, Wörter | keine |
| „Der Dateiname mit Datum braucht die Uhrzeit der Wand, nicht die Show-Zeit: ein Wert von aussen, der ins Journal muss.“ Aufgezeichnet wird auch „die Uhr“ | Befund N35.6; `ne-abschluss.md` 8.2, V19 | keine |
| „für Typen ohne feste Größe (Text, Listen) gilt eine Obergrenze je Eintrag, darüber steht nur ein Vermerk mit Länge und Hash“; „Dateien müssen noch da sein“ | 8.2 Punkt 2 und „Grenzen“ | keine |
| „Datei schreiben ist ein Effekt nach aussen. Er dauert und kann scheitern. Er darf den Tick nicht aufhalten: der Host schreibt, das Ergebnis kommt als Event zurueck.“ | Befund N35.3 | [[STORE-27]] für das Nachspielen |
| Ein Blatt wie `08:00` steht nur, „wo eine Deklaration es liest, und ist sonst `E-BLATT-01`“ | deine Karte 6 vom 15.12., ADR-0071 | [[READ-20]], [[READ-21]] |
| Ein Bild einer anderen Größe „passt der Host an“, denn eine Quelle „liefert in der deklarierten Größe“; mischen lassen sich nur gleiche Größen | `ne-abschluss.md` 6.2; E9 | [[RASTER-25]], [[RASTER-27]] |
| `(time-true c)` ist als `Duration` die Zeit, seit der `c` wahr ist | deine Karten vom 22.12. zum Paket „Operatoren mit Zustand“ (Pull Request 380) | keine |
| Ein Startwert muss dastehen; ein Foto zeigt man ganz, mit Balken; geprobt wird mit Zeilen `;; @ k` am Ende der Datei | deine Karten 2, 7 und 8 vom 22.12. in Teil 1 (Pull Request 403) | keine |
| „Hinter `->` steht der Name eines Ziels: im Körper einer Island ein eigener Ausgang, eine Deklaration, die Nachrichten annimmt, `show` oder `system`.“ | ADR-0056, F7 | [[PORT-13]] |

## Wurzeln und Konflikte mit Karte

### F1 Wer sagt, wo ein Film steht? (K1)

**Der Fall.** `i03`: Kommt jemand näher als einen Meter, läuft der Film von vorn; nach 30 Sekunden ohne Besucher wird es schwarz. Der Ton gehört dazu. Und SZ-07: Im Finale spielt „finale.wav“, in der Pause steht die Musik, und mit ihr endet der Akt.

**Die Frage.** Ein Film hat eine Stelle, an der er gerade steht. Wer führt sie?

**A (Empfehlung): das Programm.** Es gibt die Zeit im Film als `Duration` dazu: `(texture film t)` ist das Bild an der Stelle `t`, `(audio film t)` der Ton dort. Ohne `t` gilt die Zeit der Show; dann läuft ein Film einfach, wie in SZ-08.

```fuga
(OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
(Video film :file "wal.mp4")
(AudioOut boxen)
(let [nah (< (port sensor abstand) 1.0)
      weg (time-true (not nah))
      da  (if nah true (if (> weg (seconds 30.0)) false (prev da false)))
      t   (time-true da)]
  (output main  (if da (texture film t) (fill (rel 1.0) (rgb 0.0 0.0 0.0))))
  (output boxen (if da (audio film t) (silence))))
```

**B: der Film selbst.** Er läuft vom Start des Programms an, wie ein Fernseher, und Nachrichten steuern ihn:

```fuga
(let [nah …  da …]
  (when (rising da) (send (Restart) -> film))
  (output main  (if da (texture film) (fill (rel 1.0) (rgb 0.0 0.0 0.0))))
  (output boxen (if da (audio film) (silence))))
```

**C: ein Operator, der ihn abspielt.** Er führt die Stelle wie eine Zelle, mit Angaben für Neustart, Pause und Sprung:

```fuga
(let [nah …  da …
      f   (play film :restart (rising da) :run da)]
  (output main  (if da f.image (fill (rel 1.0) (rgb 0.0 0.0 0.0))))
  (output boxen (if da f.audio (silence))))
```

**Was daraus wird.** Der Film ist 90 Sekunden lang. Jemand kommt bei 0:10, geht bei 0:40, kommt bei 0:55 wieder, geht bei 1:20. Der Nächste kommt bei 5:00.

| | A | B | C |
| --- | --- | --- | --- |
| 0:10 | Bild und Ton von vorn | ein Bild lang der Film bei 10 s, dann von vorn | Bild und Ton von vorn |
| 0:55 | Stelle 45 s | ebenso | ebenso |
| kurz nach 1:50 | schwarz | ebenso | ebenso |
| 5:00 | von vorn | wieder ein Bild lang die falsche Stelle, dann von vorn | von vorn |
| SZ-07: Pause im Finale | nichts zu tun: „die Uhr des Akts“ `l.t` steht in der Pause schon | je ein `send` bei „Anhalten“, „Weiter“, „Stop“, „Alarm“ und einer neuen Vorstellung | `:run` und `:restart` aus dem Automaten; die Stelle steht zweimal, in `l.t` und im Operator |
| SZ-05: Die Probe springt von 2:10 auf 0:30 | die Zeit der Timeline springt, der Film mit | `(send (Seek 30.0) -> film)` | eine Angabe mehr, `:seek` |

Unter B kommt die Nachricht frühestens im nächsten Tick an ([[ZS-19]]); darum sieht man bei jedem Neustart für ein Bild, wo der Film gerade war. C rechnet in `i03` dasselbe wie A. Schreibt man `play` zweimal, laufen aber zwei: So steht es heute in `i03`, wo nur das Bild `:restart` trägt und der Ton nicht.

**SZ-07 unter A.** Die Musik ist `(audio musik l.t)`. Sie steht in der Pause, läuft bei „Weiter“ dort weiter und beginnt bei jeder Vorstellung von vorn. Ihr Ende ist `(ended? musik l.t)`, gleich dort, wo der Automat es braucht; die eigene Island `klang` mit ihrem Rückweg `fertig` fällt weg.

**Warum A.** Bild und Ton bekommen dieselbe Zeit und laufen damit gleich. Pause, Sprung, Zeitlupe und eine Timeline sind gewöhnliches Rechnen mit einer Zeit. Ein Bild hängt nur von der Datei und der Zeit ab: Beim Nachspielen, nach einem Neustart und auf einem zweiten Beamer ist es dasselbe. **Was A kostet.** Man muss einmal verstehen, dass ein Film eine Zeit bekommt. Der häufigste Fall, „bei Knopfdruck von vorn“, wäre lang; dafür gibt es die Kurzform `:on` (P7), die tut, was `:restart` unter C täte. Und das Programm kann an jede Stelle springen, der Rechner nicht: In einem Film, der für das Netz gepackt ist (H.264), dauert ein Sprung je nach Datei spürbar lang, und so lange steht das vorige Bild. Den Anfang hält der Host bereit, und in HAP geht jeder Sprung sofort. Das gilt unter B und C ebenso.

### F2 Was zeigt ein Film nach seinem Ende? (K2)

**Der Fall.** `i03`: Der Film dauert 90 Sekunden, der Besucher bleibt zwei Minuten stehen.

**A (Empfehlung): sein letztes Bild,** bis das Programm etwas anderes sagt. Endet der Film in Schwarz, ist es schwarz; endet er auf einem Standbild, bleibt es stehen.

**B: nichts.** Der Film ist durchsichtig, auf der Wand also schwarz. Wer das letzte Bild halten will, begrenzt die Zeit im Film selbst.

| Stelle im Film | A | B |
| --- | --- | --- |
| 89,99 s | das letzte Bild | das letzte Bild |
| 90 s | das letzte Bild | durchsichtig |
| 120 s | das letzte Bild | durchsichtig |

Der Ton ist nach dem Ende unter beiden still. Mit `:loop true` beginnt der Film von vorn, dann stellt sich die Frage nicht.

**Warum A.** Ein Schnitt ins Schwarze fällt auf, ein stehendes Bild kaum. Unter B hat jeder Wechsel vom Film zum nächsten Bild eine Lücke, wenn er einen Tick zu spät kommt. Wer es anders will, fragt `(ended? film t)`. **Was A kostet.** Hat ein Film am Ende ein unschönes Bild, bleibt es stehen, bis das Programm reagiert.

### F3 Wie schreibt man 18:30 ins Programm? (K3)

**Der Fall.** Das Licht im Foyer soll von 18:30 bis 1:00 heller sein. Der Korpus schreibt Uhrzeiten und Tage so, wie man sie liest: `:from 08:00`, `(Exception 2026-12-24 …)` in 03-foyer.

**Der Konflikt.** Am 15.12. hast du auf Karte 6 gewählt, dass solche Blätter nur stehen dürfen, wo eine Deklaration sie liest ([[READ-20]]). Damals gab es keinen Wert, der eine Uhrzeit ist. Jetzt gibt es einen, und man schreibt ihn mitten in eine Rechnung.

**A (Empfehlung): genauso, `18:30`.** Eine Uhrzeit und ein Tag sind Werte wie eine Zahl:

```fuga
(if (time-between? wall-clock.time 18:30 01:00) 1.0 0.3)
(if (= wall-clock.date 2026-12-24) "Heute geschlossen" "Willkommen")
```

READ-20 lautet dann: „Ein Blatt, das mit einer Ziffer oder mit einem Minus und einer Ziffer beginnt und weder eine Zahl noch eine Uhrzeit noch ein Tag ist, steht nur, wo eine Deklaration es liest, und ist sonst `E-BLATT-01`.“

**B: als Aufruf,** `(time-of-day 18 30)` und `(date 2026 12 24)`. READ-20 bleibt, wie es ist. In `Schedule` heißt es weiter `08:00`, im Ausdruck `(time-of-day 8 0)`.

**C: als Text,** `(time-between? wall-clock.time "18:30" "01:00")`. Wo ein Operator eine Uhrzeit erwartet, liest er den Text.

| Geschrieben | A | B | C |
| --- | --- | --- | --- |
| um 18:29:59 und 18:30:00 | 0.3 und 1.0 | ebenso | ebenso |
| um 0:59:59 und 1:00:00 | 1.0 und 0.3 | ebenso | ebenso |
| vertippt: 18:60 | Fehler vor dem Start, `E-BLATT-01` | `(time-of-day 18 60)`: ebenso | ebenso, solange der Text im Aufruf steht |
| zweimal gebraucht: `(let [auf … ] …)` | `auf` ist eine Uhrzeit | ebenso | `auf` ist ein Text; `(> auf "9:00")` vergleicht Buchstaben und ist für `"18:30"` falsch |

**Warum A.** So liest man es, und im `Schedule` steht es schon so; zwei Schreibweisen für dieselbe Uhrzeit gäbe es nur unter B. Unter C sieht man einem Text nicht an, ob er eine Uhrzeit ist. **Was A kostet.** Eine Entscheidung vom 15.12. ändert sich. Eine Uhrzeit ist nicht mit einer Dauer zu verwechseln, sieht aber so aus: `00:10` ist zehn Minuten nach Mitternacht, nicht zehn Sekunden. Wer sie als Dauer benutzt, bekommt einen Typfehler. Timecode wie `00:03:20:00` und Brüche wie `2/60` bleiben, wie du es entschieden hast.

### F4 Was für ein Wert ist ein Zeitpunkt? (K4)

**Der Fall.** Eine Wetterstation schreibt `wetter.json`: `{"zeit": 1797965241123, "temp": 21.5}`. Die Zahl sind Millisekunden seit 1970, hier der 22.12.2026, 19:47:21. In einen `Int` passt sie nicht, und in Text verpackt gibt `parse-int` `(None)`. Das Programm soll zeigen, wie alt die Messung ist, und nach zehn Minuten sagen, dass sie veraltet ist.

**A (Empfehlung): ein eigener Typ, `WallTime`,** ein Zeitpunkt auf der Wanduhr, neben `ShowTime`, einem Zeitpunkt der Show. Man nennt ihn als Typ des Feldes, und der Host liest die große Zahl hinein:

```fuga
(defrecord Messung (zeit WallTime) (temp Float))
(File wetter :file "wetter.json" :type (Option Messung) :else (None) :watch true)
(match (file wetter)
  ((Some m) (if (< (- wall-clock m.zeit) (seconds 600.0)) (format "{} Grad" m.temp) "veraltet"))
  ((None)   "keine Messung"))
```

Zwei Zeitpunkte voneinander abgezogen ergeben eine `Duration`, wie bei `ShowTime`. Dazu die Teile, die man braucht: `m.zeit.date`, `m.zeit.time`.

**B: derselbe Typ wie `now`.** Ein Typ weniger zu lernen. Aber `now` zählt ab dem Beginn der Show und die Wanduhr ab 1970.

**C: ganze Zahlen mit 64 Bit.** Man rechnet selbst: `(- jetzt m.zeit)` in Millisekunden.

| Geschrieben, um 19:47:33 | A | B | C |
| --- | --- | --- | --- |
| Alter der Messung | 11,9 s | 11,9 s | 11877, und man muss wissen, dass es Millisekunden sind |
| aus Versehen `(- now m.zeit)` | Fehler vor dem Start, `E-TYP-09` | kein Fehler, aber eine Dauer ohne Sinn: Die zwei Uhren liegen 57 Jahre auseinander | eine große Zahl, ohne Fehler |
| die Station schickt Sekunden statt Millisekunden | der Host erkennt es an der Größe der Zahl (P2) | ebenso | die Messung ist angeblich 57 Jahre alt |
| welcher Tag war das? | `m.zeit.date` | `m.zeit.date`; `now.date` wäre der 1.1.1970 | selbst rechnen, mit Zeitzone und Sommerzeit |

**Warum A.** Die zwei Uhren zu verwechseln ist der Fehler, der hier wehtut, und nur A meldet ihn. Der Name sagt, welche Uhr gemeint ist. **Was A kostet.** Ein Typ mehr, und mit `Date` und `TimeOfDay` für den Tag und die Uhrzeit sind es drei (P1).

### F5 Eine Zeile einer Datei ist kaputt (K5)

**Der Fall.** `i04`, die Infotafel, hier mit einer Tabelle, wie sie jemand im Büro pflegt. Um 17:50 speichert jemand eine neue `termine.csv`, mit einem Buchstaben, wo eine Null stehen sollte:

```
um;was
18:00;Führung
19:3o;Konzert
21:00;Nachtführung
```

Vorher standen darin 18:00 Führung und 20:00 Lesung.

**A (Empfehlung): Die ganze Datei gilt nicht.** Die Tafel zeigt weiter den alten Stand, `(ok? termine)` ist falsch, und die Meldung nennt Datei, Zeile und Grund: „termine.csv, Zeile 3: ‚19:3o‘ ist keine Uhrzeit“. Den letzten lesbaren Inhalt hebt der Host auf, auch über einen Neustart. Wer die heilen Zeilen will, sagt es im Typ: `:type (List (Result Termin))` liefert je Zeile ein `(Ok …)` oder `(Err …)`, und `(oks (file termine))` nimmt die heilen (`Result` und `oks` bringt das Paket „Löcher und Fehler“, Pull Request 407).

**B: Die Zeile fällt weg.** Alle anderen gelten sofort, und es gibt eine Meldung. Ist die Datei als Ganzes nicht zu lesen, etwa ein JSON, dem eine Klammer fehlt, gilt auch hier der alte Stand.

| | A | B |
| --- | --- | --- |
| Tafel ab 17:50 | 18:00 Führung, 20:00 Lesung | 18:00 Führung, 21:00 Nachtführung |
| was daran falsch ist | die abgesagte Lesung steht noch da, zwei neue Termine fehlen | das Konzert fehlt |
| wer es merkt | wer die Tafel mit seiner Tabelle vergleicht: Nichts Neues ist da | kaum jemand: Fast alles Neue ist da |
| am nächsten Morgen, der Rechner wird eingeschaltet | derselbe alte Stand | dieselben zwei Termine |
| nach dem Verbessern | alle drei neuen Termine | ebenso |

**Warum A.** So hast du es für Dateien schon gewollt: „ein fehlgeschlagenes Neuladen behält das Alte“ (E18 Regel 9). Eine Datei gilt dann ganz oder gar nicht, und wer sie speichert, sieht sofort, ob sie angekommen ist. **Was A kostet.** Ein Tippfehler hält alle Änderungen der Datei auf, bis ihn jemand findet, zur Not über Tage. Dass eine Meldung da ist, muss man auf der Tafel selbst zeigen, mit `(ok? termine)`.

### F6 Jemand legt im Museum ein Foto in den Ordner (K6)

**Der Fall.** `i02`, die Diashow aus `fotos/`. Sie läuft im Museum, im Modus `:installation`. Jemand kopiert ein Foto in den Ordner.

**Was gilt.** E18 Regel 9 lädt Dateien beim Entwickeln von selbst neu, in `:show` nicht, und für `:installation` gilt dasselbe wie für `:show`. Der Grund: In einer Show soll sich nichts ändern, was niemand ändern wollte.

**A (Empfehlung): Es erscheint, wenn das Programm es erlaubt.** Mit `:watch true` liest der Host den Ordner auch in der Show neu; `i04` schreibt es an seinen Terminen schon so. Das ist eine Ausnahme von Regel 9, aber eine, die im Programm steht. Steht an `Images` oder `File` nichts dazu, sagt `check`, dass zu Hause neu geladen wird und in der Show nicht (`W-HINWEIS-25`).

**Unter beiden Antworten** verschieben sich mit einem neuen Foto die Nummern: Eine Diashow, die mit der Zeit zählt, springt in diesem Moment einmal auf ein anderes Bild.

**B: Es erscheint immer.** Ordner und Daten sind zum Austauschen da; wer es nicht will, schreibt `:watch false`. E18 Regel 9 gilt dann nur noch für Filme, Töne und einzelne Bilder.

| | A, ohne `:watch` | A, mit `:watch true` | B |
| --- | --- | --- | --- |
| zu Hause, beim Entwickeln | erscheint | erscheint | erscheint |
| im Museum | erscheint nach einem Neustart; `check` hat es vorher gesagt | erscheint | erscheint |
| im Theater, während der Vorstellung | nichts ändert sich | erscheint | erscheint |

**Warum A.** Es bleibt bei dem, was du entschieden hast, und der Hinweis nimmt ihm die Falle: Zu Hause ging es, im Museum nicht. **Was A kostet.** Ein Wort mehr an fast jeder Diashow.

### F7 Was steht in einer Zeile des Protokolls? (K7)

**Der Fall.** `i08`: Ein Knopf am Exponat zählt Besucher und schreibt jeden in `besucher.csv`. Im Programm steht nur die Zahl: `(send (Besuch :nummer n) -> protokoll)`.

**A (Empfehlung): Datum und Uhrzeit stehen von selbst in der ersten Spalte.**

```
time,nummer
2026-12-22 18:00:03,1
2026-12-22 18:04:41,2
```

**B: Es steht darin, was man hinschreibt.** Der Record bekommt ein Feld mehr, und jedes `send` füllt es: `(send (Besuch :zeit wall-clock :nummer n) -> protokoll)`. Wer es vergisst, hat am Monatsende eine Liste von 1 bis 4000, ohne zu wissen, wann.

**Warum A.** Ein Protokoll ohne Uhrzeit braucht fast niemand, und dass sie fehlt, merkt man erst, wenn es zu spät ist. Hat der Record selbst ein Feld vom Typ `WallTime`, kommt keine zweite Spalte dazu: Dann hat jemand an die Zeit gedacht. **Was A kostet.** Eine Spalte steht in der Datei, die im Record nicht steht; liest man das Protokoll mit `File` zurück, übergeht der Host sie, wie jede Spalte, die der Record nicht nennt. Wer sie nicht will, schreibt `:time false`.

### F8 Wie groß ist ein Film? (K8)

**Der Fall.** SZ-05 legt Wolken über einen Film: `(|> clip (over wolken))`. Der Film ist 1920 × 1080. Zu Hause steht ein Bildschirm mit derselben Größe, im Theater ein Beamer mit 1920 × 1200. Die Wolken haben die Größe des Ausgangs, und verrechnen lassen sich nur gleich große Bilder ([[RASTER-25]]).

**A (Empfehlung): so groß wie der Ausgang.** Der Host passt jeden Film und jedes Foto ein, ganz und mit Rändern, wie du es am Ausgang gewählt hast (Karte 7 in Teil 1). Wer die Pixel der Datei selbst will, schreibt `:size :original`.

**B: so groß wie die Datei.** Wer ihn mit etwas anderem verrechnen will, schreibt `:size (rel 1.0)` an die Deklaration.

| | A | B |
| --- | --- | --- |
| zu Hause, 1920 × 1080 | Film mit Wolken | Film mit Wolken |
| im Theater, 1920 × 1200 | Film mit Wolken, oben und unten je 60 Pixel ohne Film | der Ausdruck scheitert in jedem Tick ([[RASTER-24]]), die Leinwand bleibt schwarz; `check` kann es zu Hause nicht wissen |
| die Datei fehlt | nur die Wolken | ebenso, aber erst, wenn festgelegt ist, wie groß ein Film ist, den es nicht gibt |
| SZ-08, ein Film von 3552 × 1080 über zwei Beamer | braucht `:size :original`; ohne das sieht man Ränder und einen unscharfen Film | geht, wie es dasteht |

**Warum A.** Der Fehler unter B zeigt sich erst im Haus, bei der Einrichtung. Der unter A steht sofort vor Augen, und nur wer mit den Pixeln eines Films rechnet, trifft ihn. **Was A kostet.** SZ-08 bekommt eine Angabe mehr, und ein kleiner Film wird vergrößert, ohne dass es jemand geschrieben hat.

## Wurzeln und Konflikte ohne Karte

**W1 `File` neben `Stored`.** Beide geben einen Wert aus einer Datei. Empfehlung: zwei Arten, denn sie unterscheiden sich darin, wem die Datei gehört. In ein `Stored` schreibt nur das Programm; der Host wählt die Form, und sie ist bitgleich ([[STORE-20]]). Eine Datei hinter `File` schreibt jemand anders: ein Mensch, eine Tabelle, ein anderes Programm. Das Programm liest sie nur, und sie kann sich ändern, während es läuft. `g09-csv` nimmt heute `Stored` und bekommt `File`.

**W2 Wie man liest.** Der Korpus liest `(play film)`, `(texture film)`, `(play-file "finale.wav")`, `(track Stueck bild)`, `film.audio` und `termine`. Empfehlung: `(texture film t)`, `(texture bilder i)` und `(texture logo)` für Bilder, `(audio film t)` und `(audio musik t)` für Ton, `(file termine)` für Daten, so wie `(stored x)` und `(control x)`. Die Arten heißen `Video`, `Sound`, `Image`, `Images` und `File`. `(play film :else …)` aus NE1 und die Art `Media` waren Beispiele für den Ersatz; der Satz dahinter gilt weiter, geschrieben `(texture film t :else …)`. Ein Name allein (`termine`) liest nichts: In diesem Programm steht jedes Lesen von außen in einer Klammer, die es sagt.

**W3 Der Decoder.** E18 Regel 1 führt ihn als nativen Operator mit Zustand an einer Stelle im Programm. Unter K1 A hat `(texture film t)` keinen Zustand; der Host hält Decoder und geladene Bilder im Vorrat, wie eine Datei. Die Zeile der Tabelle gilt dann für Decoder von Strömen (Kamera, Netz), nicht für Filme. Unter K1 C bliebe sie. Die Kurzform `:on` hat Zustand, aber nur eine Zeit, wie `since-enter`.

**W4 `:else` muss dastehen.** An einem `File` stehen `:type` und `:else`; fehlt eines, ist es `E-FORM-03`, wie an einem `Stored` ([[STORE-09]]). NE1 lässt ohne Ersatz den neutralen Wert des Typs gelten; für einen eigenen Record gibt es keinen, und deine Karte 2 in Teil 1 will am Sensor denselben Grundsatz. Bilder und Filme brauchen keines: Ihr neutraler Wert ist durchsichtig, bei Ton Stille.

**W5 Umrechnen an der Quelle.** [[RASTER-27]] sagt: „Umgerechnet wird nur am Ausgang, mit `:fit :stretch|:contain|:cover`.“ K8 A passt auch an der Quelle an. Empfehlung: Beides gilt. RASTER-27 spricht davon, was im Programm geschieht; eine Quelle liefert nach 6.2 „in der deklarierten Größe; weicht das Gerät ab, passt der Host an“, wie die Kamera in Teil 1. Unter K8 B braucht wenigstens `Images` dieselbe Regel, denn `i02` mischt zwei Fotos, die selten gleich groß sind.

**W6 Die Zeitzone** ist die, auf die der Rechner gestellt ist; ein Programm nennt keine. Sie ist ein Eingang des Ticks wie die Uhr selbst und steht mit ihr im Journal, damit ein Nachspielen auf einem Rechner in einer anderen Zone dieselbe Uhrzeit sieht. Eine Installation, die von Berlin nach Montreal reist, geht damit richtig, sobald der Rechner richtig geht. Sommerzeit rechnet der Host. Wer die Zeit eines anderen Orts zeigen will, braucht später einen Operator dafür; kein Programm des Korpus tut es.

**W7 Ein Ziel für Dateien.** `35` und `39` schreiben `(send (WriteImage …) -> files)`, ohne `files` zu deklarieren. [[PORT-13]] lässt als Ziel nur einen eigenen Ausgang, eine Deklaration, `show` und `system` zu; `files` ist heute `E-PORT-04`. Empfehlung: dabei bleiben und eine Deklaration schreiben, `(Folder fotos :folder "fotos/")`. Sie sagt auch, wohin geschrieben wird, und hat wie jede andere Ausgänge und einen Status.

**W8 `wall-clock` ist ein Name ohne Klammern,** wie `now` und `tick-dt`: ein Eingang des Ticks, der im ganzen Tick gleich bleibt. `i04` schreibt `(wall-clock)`, `35` `(wall-clock-text)`. Mit dem Namen gehen Feldpfade: `wall-clock.time`.

## Kleine Fragen

**P1 Drei Typen und ihre Teile.** `WallTime` ist ein Zeitpunkt, `Date` ein Tag im Kalender, `TimeOfDay` eine Uhrzeit. `t.date` und `t.time` geben den Tag und die Uhrzeit eines `WallTime`; `d.year`, `d.month`, `d.day` und `d.weekday` die Teile eines Tags, `c.hour`, `c.minute` und `c.second` die einer Uhrzeit. `Weekday` ist ein Enum, `(Monday)` bis `(Sunday)`. Ein `WallTime` zählt ganze Mikrosekunden seit 1970 in 64 Bit und reicht damit 292 000 Jahre in beide Richtungen.

**P2 Zeitpunkte von außen.** Nennt ein Feld in einer Datei oder ein Eintrag von `OscIn` oder `Serial` den Typ `WallTime`, passen eine Zahl und ein Text. Die Zahl zählt ab 1970 in UTC. Ob sie Sekunden, Millisekunden, Mikro- oder Nanosekunden zählt, sagt ihre Größe: Jede Stufe ist tausendmal die vorige, und so gelesen reicht jede vom März 1973 bis ins Jahr 5138. Falsch läge man nur bei einem Zeitpunkt aus den ersten drei Jahren. Über OSC braucht ein Zeitpunkt eine Zahl mit 64 Bit oder einen Text; ein 32-Bit-Float ist hier auf eine Minute ungenau und passt nicht. Welche Texte passen, steht unten in einer Tabelle, auch `24.12.2026`; `12/24/2026` passt nicht, weil `03/04/2026` zwei Tage sein kann. Über `Serial` schreibt man das `T`, weil dort ein Leerzeichen trennt.

**P3 Rechnen.** `(- a b)` zweier `WallTime` ist eine `Duration`; plus oder minus eine `Duration` gibt wieder einen `WallTime`. `<` und `=` vergleichen zwei gleiche Typen. Eine `Duration` fasst 420 Tage; liegen zwei Zeitpunkte weiter auseinander, ist es die Grenze, mit einer Warnung, wie bei `(seconds x)` ([[TIME-17]]). Für Tage gibt es `(days-between a b)`: vom 22.12. bis zum 24.12. sind es 2. `(time-between? c a b)` ist wahr von a bis vor b, auch über Mitternacht. Wie lange noch? `(- t.um wall-clock.time)` ist die `Duration` bis zu einer Uhrzeit heute, und `(wall-time d c)` macht aus einem Tag und einer Uhrzeit einen Zeitpunkt, von dem man `wall-clock` abzieht. Eine Zeile, die man sonst falsch schreibt: „ab 18:30“ ist `(>= t.time 18:30)`, nicht `(and (>= t.time.hour 18) (>= t.time.minute 30))`, das um 19:10 falsch ist.

**P4 Zeit als Text.** `str` und `format` schreiben `2026-12-22 19:47:21`, `2026-12-22` und `19:47:21`. `(format-time x muster)` schreibt nach einem Muster aus `yyyy`, `MM`, `M`, `dd`, `d`, `HH`, `H`, `mm` und `ss`; jedes andere Zeichen, das kein Buchstabe ist, steht für sich. `(format-time uhr "d.M.yyyy, HH:mm")` ist `22.12.2026, 19:47`. Tag und Monat als Wort brauchen eine Sprache: `(format-time uhr "EEEE, d. MMMM" :lang "de")` ist `Dienstag, 22. Dezember`. Was zwischen zwei `'` steht, steht für sich: `"HH:mm 'Uhr'"`. Das Muster steht im Text des Aufrufs, wie bei `format`, und ein unbekannter Buchstabe ist `E-FORM-03`. Zuerst gibt es Deutsch und Englisch.

**P5 Zeit aus Text im Programm.** `(parse-time s)`, `(parse-date s)` und `(parse-wall-time s)` geben `(Some x)` oder `(None)`, wie `parse-int` seit deiner Karte 7 vom 22.12.; sie nehmen dieselben Formen wie P2, `parse-wall-time` auch die Zahl. `(parse-wall-time "1797965241123")` ist der 22.12.2026, 18:47:21 UTC.

**P6 Die Uhr stellen.** Ein Drehbuch stellt sie mit `;; @ 0 wall-clock 2026-12-24T17:59:50+01:00`; von da an läuft sie mit der Show. So probt man am Nachmittag, was um 18:00 geschieht, wie mit den Zeilen für einen Sensor (Karte 8 in Teil 1). Die Zone des Beispiels ist die der Zeile. Ohne eine solche Zeile hält das Modell an `wall-clock` an, denn es weiß die Uhrzeit nicht.

**P7 Die Kurzform `:on`.** `(audio gong :on e)` und `(texture film :on e)` spielen bei jedem Event in `e` von vorn; davor ist der Ton still und das Bild durchsichtig. Genau: `t` ist die Summe von `tick-dt` seit dem letzten Tick mit einem Event in `e`. Zwei Drücke kurz hintereinander: Der zweite beginnt von vorn, der erste klingt nicht aus. In `main` gibt `check` dazu den Hinweis `W-HINWEIS-20` (Pull Request 343), wie zu jedem Zustand, der dort aus Nachrichten entsteht; für einen Gong ist das in Ordnung.

```fuga
(Gpio knopf :pin 17)
(Sound gong :file "gong.wav")
(AudioOut boxen)
(output boxen (audio gong :on (port knopf pressed)))
```

**P8 Ton in `main`.** `(audio film t)` hat in `main` und jeder Island im Bildtakt den Typ `Audio`: Ton, den der Host spielt. Man kann ihn mit einer Zahl malnehmen, zwei addieren und mit `if` und `match` wählen; `(silence)` ist Stille. Eine Lautstärke, die sich von Tick zu Tick ändert, gleitet. In einer Island im Sample-Takt oder mit `:block` ist `(audio film t)` das Sample oder der Block an der Stelle `t`, und man kann damit rechnen wie mit einem Mikrofon. Ein Ton mit einem Kanal steht auf beiden.

**P9 Wie der Ton der Zeit folgt.** Der Host spielt einen Ton in seinem eigenen Takt, ohne Lücke zwischen zwei Ticks. In jedem Tick vergleicht er, wo er ist, mit der Zeit, die das Programm nennt. Bis 40 ms Unterschied spielt er weiter, so viel hört und sieht man nicht; darüber springt er mit einer kurzen Blende. Steht die Zeit, ist er still und wartet; darum beginnt ein Ton einen Tick, nachdem seine Zeit losläuft, und verliert nichts von seinem Anfang. Damit bleiben Bild und Ton zusammen, auch über Stunden und nach einem Ruckler. Zeitlupe und Rückwärts klingen zerhackt; Tonhöhe mitziehen kommt mit dem Paket zum Ton. Kommt ein Tick zu spät, spielt der Host weiter: Ein Ruckler im Bild ist keiner im Ton.

**P10 Der Ordner.** `(count bilder)` ist die Zahl der Bilder, ihre Folge die der Dateinamen, wobei Zahlen darin als Zahlen zählen: `bild2.jpg` vor `bild10.jpg`. `(texture bilder i)` zählt im Kreis, bei 12 Bildern ist Nummer 12 wieder das erste. Damit entfallen das `mod` in `i02` und der Sonderfall eines leeren Ordners. `(texture bilder "anna.jpg")` ist das Bild mit diesem Namen; so nennt eine Zeile einer Tabelle ihr Foto. Unterordner und andere Dateien zählen nicht, und ein Bild, das der Host nicht lesen kann (ein HEIC vom Telefon), auch nicht: Er meldet es, statt acht Sekunden Schwarz zu zeigen. Das nächste Foto hält er bereit.

**P11 Farben.** Eine Datei nennt ihren Farbraum oder meint sRGB; der Host rechnet in den linearen Raum von `Color` um ([[RASTER-53]]). Ein Foto, unverändert ausgegeben, sieht damit aus wie in einem Bildprogramm. Die Lage im Bild ist die eines Fotos: Die erste Zeile liegt oben ([[RASTER-13]]), gedreht, wie die Kamera es in der Datei vermerkt hat.

**P12 Welche Formate** der Host liest, gehört zur Engine und in ihr Handbuch: PNG, JPEG und WebP, HAP und H.264, WAV, FLAC und MP3 sind der Plan. Was er nicht lesen kann, meldet `check` vor dem Start wie eine Datei, die fehlt: mit dem Hinweis `W-HINWEIS-24`. Ein Hinweis und kein Fehler, weil SZ-05 will, dass die Show ohne den Film läuft.

**P13 Daten lesen.** Der Typ sagt, was herauskommt, die Endung, wie die Datei geschrieben ist. `String` ist der ganze Text, bei jeder Endung. `.json` liest Zahlen, Text, wahr und falsch, `null` als `(None)`, Listen, eine `Map` mit Texten als Schlüsseln und Records nach Feldnamen. `.csv` liest eine Liste von Records: Die erste Zeile nennt die Spalten. Ein Feldname passt, wenn er ohne Leerzeichen, `-` und `_` und ohne Groß und Klein derselbe ist: `max-temp` nimmt „max_temp“, „maxTemp“ und „Max Temp“. Was der Record nicht nennt, übergeht der Host. Damit gehen Tabellen, wie ein deutsches Excel sie schreibt: mit Semikolon, Komma in den Zahlen, `WAHR` und Umlauten in Windows-1252. Wie aus einer Zelle ein Wert wird, sagt unten eine Tabelle. Farben liest das Paket noch nicht; kein Programm braucht es.

**P14 Status.** `(ok? termine)` ist wahr, wenn die Datei da ist und ihr jetziger Inhalt gelesen werden konnte; `(ready? film)`, sobald das erste Mal etwas geladen war; `(age termine)` ist die Zeit seit dem letzten neuen Inhalt. An einem `Video` und einem `Sound` sagt `ready?`, dass der Host sofort spielen kann.

**P15 Wann ein neuer Inhalt gilt.** Wenn sich die Datei eine halbe Sekunde lang nicht geändert hat; so sieht das Programm keine halb kopierte. Schreibt ein anderes Programm sie ununterbrochen neu, nimmt der Host spätestens alle zwei Sekunden einen Inhalt, der sich lesen lässt. Alles, was in einem Ordner in dieser Zeit dazukam, erscheint in einem Tick.

**P16 Das Protokoll als Datei.** `CsvLog` trennt mit Komma und schreibt Zahlen mit Punkt. Mit `:separator ";"` schreibt es, was ein deutsches Excel mit einem Doppelklick richtig öffnet: Semikolon, Komma in den Zahlen und am Anfang der Datei die Marke, an der Excel die Umlaute erkennt. Der Host hängt an, was schon da ist, und schreibt spätestens nach einer Sekunde; fällt der Strom aus, fehlt höchstens diese. Passt die erste Zeile einer Datei nicht mehr zum Record, weil ein Feld dazukam, benennt er sie um (`besucher-1.csv`) und beginnt eine neue. Ist die Platte voll, hält er 10 000 Zeilen fest, und `(ok? protokoll)` ist falsch.

**P17 Ein Bild oder einen Text schreiben.** `(send (WriteImage "foto.png" bild) -> fotos)` und `(send (WriteText "liste.txt" s) -> fotos)`, mit `(Folder fotos :folder "fotos/")` (W7). Der Host schreibt nebenher; `(port fotos results)` liefert, sobald er fertig ist, `(Ok name)` oder `(Err …)`. Gibt es die Datei schon, ist sie ersetzt. Den Namen baut man mit der Uhr: `(format "foto-{}.png" (format-time wall-clock "yyyy-MM-dd_HH-mm-ss"))`. Zwei Bilder in derselben Sekunde heißen dann gleich, und das zweite ersetzt das erste; wer das fürchtet, nimmt eine Nummer dazu.

**P18 Wo Dateien liegen.** Jeder Pfad an einer Deklaration dieses Pakets zählt ab dem Ordner des Projekts, beim Lesen wie beim Schreiben; ein Protokoll liest man mit demselben Pfad zurück. Nur `Stored` hat weiter seinen Datenordner ([[STORE-10]]). Ein absoluter Pfad und einer mit `..` sind `E-DATEI-02`: Auf dem Rechner im Museum heißt das Laufwerk anders. Große Medien auf einer zweiten Platte hängt man dort in den Ordner. Groß und klein zählen auf jedem System; steht `Fotos/` im Programm und `fotos/` auf der Platte, meldet es `check` auch unter Windows.

## Fragen an die Werkzeuge

**T1 Dateien im Modell.** Es öffnet keine. Ein Beispiel schreibt in sein Drehbuch, was darin steht, als fertigen Wert, wie bei einem Gerät: `;; @ 0 termine [(Termin :um 18:00 :was "Führung")]`, `;; @ 4 termine :gone`. Was in einer Zeile mit `@ 0` steht, ist beim Start da und gilt in Tick 0; das gilt auch für die Uhr. Ohne Zeile fehlt die Datei. Einen Film nennt es mit seinen Maßen, `;; @ 0 film (Video :fps 25 :duration 4.0 :size 2 1)`; sein Bild n ist dann ein Grau vom Wert n, so dass man am Ergebnis sieht, welches Bild es ist. Ein Drehbuch, das einen neuen Satz bekommt, ist eine Änderung am Richter; sie steht im Pull Request unter „For Johannes“.

**T2 JSON und CSV lesen** ist eine Funktion von Text nach Wert. Das Modell bekommt sie in Python, mit Beispielen aus Text und Ergebnis, und die Engine wird dagegen verglichen.

## Folgerungen zum Bestätigen

- **Z1** In das Journal kommen die Uhr mit ihrer Zone je Tick, wenn das Programm sie liest, der Inhalt einer Datendatei bis zur Obergrenze je Eintrag, darüber Länge und Hash, und von Bildern, Filmen und Tönen nur der Hash (8.2). Ein Nachspielen sieht dieselbe Uhrzeit und dieselben Daten, solange die Dateien noch da sind.
- **Z2** `wall-clock`, `file`, `texture`, `audio`, `count`, `duration` und `ended?` über einer Deklaration lesen ([[PURE-49]]); ein Operator, der eines davon ruft, ist nicht mehr umgebungsfrei ([[PURE-21]]).
- **Z3** Ein Nachspielen schreibt weder Protokoll noch Bilder ([[STORE-27]]).
- **Z4** `now` ist die Zeit für Bewegung, `wall-clock` die für den Kalender. Die Wanduhr darf springen, auch zurück, wenn der Rechner sie stellt; `now` nie.
- **Z5** `(rising (>= wall-clock.time 18:00))` ist einmal am Tag wahr, im ersten Tick ab 18:00; startet das Programm um 19:00, kommt an diesem Tag nichts, weil `rising` beim ersten Mal nicht feuert (B1 Regel 4). In der Nacht der Zeitumstellung gilt, was auf der Uhr steht: Am 28.03.2027 springt sie von 2:00 auf 3:00, und „ab 2:30“ beginnt um 3:00; am 31.10.2027 gibt es 2:30 zweimal, und `rising` ist zweimal wahr.
- **Z6** Nach einem Neustart beginnt eine Zeit im Film, die das Programm führt, von vorn. Soll der Film dort weiterlaufen, wo er stand, führt man sie in einer eigenen Island mit `:resume true` ([[STORE-22]]); `main` kennt die Angabe nicht.
- **Z7** Ein Swap ändert an einem Film nichts, solange Name und Datei bleiben. Ändert sich die Datei, gilt der neue Inhalt ab derselben Zeit.

## Neuer Wortlaut

Die Sätze unter den Empfehlungen, jeder mit einem Beispiel. Der Bau legt sie als Regeln ab, einen Satz je Regel: Zeitpunkte, Tage und Uhrzeiten nach 74-time, alles andere ins neue Kapitel 87-files, der Ton in `main` nach 86-devices. Was unter einer anderen Antwort anders lautet, steht bei der Frage. In den Beispielen hat der Film `film` 25 Bilder je Sekunde und ist 4 s lang, sein letztes Bild ist also Nummer 99; `(s x)` steht hier für `(seconds x)`.

### Film, Bild und Ton

- **N1 (F1)** „`(texture v t)` ist das Bild des Films `v`, das zur Zeit `t` ab seinem Anfang steht, mit `t` als `Duration`.“ In den Ticks 0 bis 5 mit `t` gleich der Zeit des Ticks: Bild 0, 0, 0, 1, 1, 2.
- **N2 (F1)** „Ohne `t` gilt die Zeit, die `now` seit dem Beginn der Show zählt.“ `(texture film)` in Tick 60: Bild 25.
- **N3 (F1)** „Vor dem Anfang eines Films ohne `:loop true` gilt sein erstes Bild.“ `(texture film (s -2.0))`: Bild 0.
- **N4 (F2)** „Nach dem Ende eines Films ohne `:loop true` gilt sein letztes Bild.“ `(texture film (s 9.0))`: Bild 99.
- **N5 (F1)** „An einem Film oder Ton mit `:loop true` zählt `t` im Kreis.“ Mit `:loop true` ist `(texture film (s 9.0))` Bild 25 und `(texture film (s -1.0))` Bild 75.
- **N6 (F1)** „Ist das Bild zur Zeit `t` noch nicht entpackt, gilt das zuletzt gezeigte dieses Films.“ Springt `t` von 3 s auf 1 s und braucht der Host dafür drei Ticks, steht drei Ticks lang Bild 75, dann das zu seiner Zeit.
- **N7 (F1)** „`(audio q t)` ist der Ton des Films oder Tons `q` ab der Stelle `t`.“ `(audio film (s 1.0))` in einer Island im Sample-Takt mit 48000 Hz: das Sample 48000.
- **N8 (P9)** „In einer Island im Bildtakt spielt der Host den Ton in seinem eigenen Takt weiter, solange die Stelle, an der er ist, höchstens 40 ms von `t` entfernt ist.“ Läuft `t` mit der Show, ist die Entfernung höchstens ein Tick, und der Ton hat keine Lücke.
- **N9 (P9)** „Ist sie weiter entfernt, springt er mit einer Blende von höchstens einem Block nach `t`.“ `t` läuft mit 1,05-facher Geschwindigkeit: ein Sprung alle 0,8 s.
- **N10 (P9)** „Im ersten Tick einer Stimme, und wenn `t` dasselbe ist wie im vorigen Tick, ist der Ton still und wartet an der Stelle `t`.“ `t` ist 0, 0, 0, dann 1/60 s: Der Ton beginnt im vierten Tick, an der Stelle 0, und nichts von ihm fehlt.
- **N11 (P9)** „Kommt ein Tick zu spät, spielt der Ton weiter.“ Dauert ein Tick 60 ms, ist im Ton nichts zu hören. Dauert er 300 ms, rückt die Zeit des Programms nur um 100 ms vor ([[ISLAND-28]]), und der Ton springt danach 0,2 s zurück.
- **N12 (P8)** „Jedes `audio` im Programm ist eine eigene Stimme; gibt ein Tick sie nicht mehr aus, endet sie mit einer Blende von höchstens einem Block.“ `(if da (audio film t) (silence))`: Wird `da` falsch, ist der Ton nach einem Block aus.
- **N13 (F2)** „Ohne `:loop true` ist ein Ton vor seinem Anfang und nach seinem Ende still.“ `(audio film (s 9.0))`: still.
- **N14 (F1)** „`(ended? q t)` ist wahr, wenn `t` mindestens die Länge von `q` ist, und mit `:loop true` falsch.“ Bei 3,9 s falsch, bei 4,0 s wahr.
- **N15 (F1)** „`(duration q)` ist die Länge des Films oder Tons `q` als `Duration`.“ `(seconds (duration film))` ist 4.0.
- **N16 (F1)** „Fehlt die Datei, ist `duration` null und `ended?` wahr.“ Fehlt in SZ-07 die Musik, endet das Finale sofort und bleibt nicht für immer stehen.
- **N17 (P7)** „In `(texture v :on e)` und `(audio q :on e)` ist `t` die Summe von `tick-dt` seit dem letzten Tick, dem ein Event in `e` zugestellt ist.“ Ein Druck in Tick 2: `t` ist in den Ticks 2 bis 4 gleich 0, 1/60 und 2/60 s.
- **N18 (P7)** „Vor dem ersten Event ist das Bild durchsichtig und der Ton still.“ Im selben Beispiel in Tick 0 und 1.
- **N19 (P8)** „In einer Island, die weder im Sample-Takt läuft noch `:block` trägt, hat `(audio q t)` den Typ `Audio`, im Sample-Takt `Stereo` und mit `:tick (block n :of f)` `(Block Stereo n)`.“ In `main` kann man damit nicht `(rms …)` rechnen, in `klang` schon.
- **N20 (P8)** „Ein Wert vom Typ `Audio` lässt sich mit einer Zahl malnehmen und zu einem anderen addieren; jede andere Rechnung mit ihm ist `E-TYP-09`.“ `(+ (* 0.5 (audio film t)) (audio gong t))` gilt, `(sqrt (audio film t))` ist `E-TYP-09`.
- **N21 (P8)** „`(silence)` ist Stille von dem Typ, den `audio` in derselben Island hat.“ `(output boxen (silence))` gilt in `main` und in `klang`.
- **N22 (P8)** „Ein Gerät der Art `AudioOut` nimmt auch `Audio`.“ `(output boxen (audio film t))` in `main` spielt den Ton des Films.
- **N23 (P8)** „Ein Faktor an einem `Audio` geht vom Wert des vorigen Ticks zu dem dieses Ticks in einer geraden Linie über.“ Von 1.0 auf 0.0 in einem Tick: nach der Hälfte seiner Samples 0.5, kein Knacken.
- **N24 (NE1 Punkt 2)** „Ist ein Bild oder Film nicht da oder noch nicht geladen, liefert `texture` den Wert hinter `:else`, ohne `:else` ein durchsichtiges Bild.“ Fehlt der Film, ist `(texture film t :else (fill (rel 1.0) (rgb 1.0 0.0 0.0)))` rot.
- **N25 (NE1 Punkt 2)** „Ist ein Ton nicht da oder noch nicht geladen, ist er still.“ Fehlt `gong.wav`, bleibt der Knopf stumm, und alles andere läuft.
- **N26 (F8)** „Ohne `:size` hat ein `Image`, `Images` oder `Video` die Bezugsgröße der Island, die es liest.“ Auch eines, dessen Datei fehlt. In einer Island mit 1920 × 1200 ist `(texture film t)` 1920 × 1200.
- **N27 (F8)** „Mit `:size :original` hat es die Größe seiner Datei.“ In SZ-08 3552 × 1080.
- **N28 (F8)** „Hat die Datei eine andere Größe, passt der Host ihr Bild ganz ein, mit durchsichtigen Rändern.“ 1920 × 1080 in 1920 × 1200: die ersten und die letzten 60 Zeilen durchsichtig.
- **N29 (F8)** „`:fit :cover` und `:fit :stretch` an der Deklaration füllen stattdessen, mit abgeschnittenem Rand oder verzerrt.“ Derselbe Film mit `:cover`: Links und rechts fehlen je 96 seiner Spalten; mit `:stretch`: Er ist um ein Neuntel höher.
- **N30 (P10)** „`(count bs)` ist die Zahl der Bilder eines `Images`.“ Beispiele bei den nächsten beiden Sätzen.
- **N31 (P10)** „Zu einem `Images` gehören die Dateien, die unmittelbar in seinem Ordner liegen und deren Endung der Host als Bild kennt.“ `fotos/` mit `a.jpg`, `b.png`, `.DS_Store`, `liste.txt` und `alt/c.jpg`: `count` ist 2.
- **N32 (P10)** „Eine Datei, die er nicht lesen kann, zählt nicht, und der Host meldet sie.“ Ist `b.png` kaputt, ist `count` 1.
- **N33 (P10)** „Die Bilder stehen in der Folge ihrer Dateinamen, ohne Rücksicht auf Groß und Klein, mit Ziffern hintereinander als einer Zahl und bei Gleichstand nach ihren Codepunkten.“ `Bild1`, `bild01`, `bild2`, `bild10`: Die ersten beiden sind ohne Groß und Klein und als Zahl gleich, und „B“ hat den kleineren Codepunkt.
- **N34 (P10)** „`(texture bs i)` ist mit einem `Int` das Bild am Platz `i`, von 0 an und im Kreis gezählt.“ Bei drei Bildern sind `i` 3 und −3 das erste.
- **N35 (P10)** „`(texture bs name)` ist mit einem `String` das Bild mit diesem Dateinamen.“ `(texture bilder "a.jpg")`; gibt es keines, gilt N24.
- **N36 (P10)** „An einem leeren Ordner gilt für jedes `i`, was für ein Bild gilt, das nicht da ist.“ `(texture bilder 5)` ist durchsichtig, und `(count bilder)` ist 0.
- **N37 (P10)** „Der Host hält von einem `Images` die gelesenen Bilder und ihre beiden Nachbarn geladen.“ In `i02` ist jedes Foto da, wenn die Überblendung beginnt.
- **N38 (P11)** „Der Host rechnet die Farben einer Datei in den Raum von `Color` um; nennt sie keinen, sind sie sRGB.“ Ein Grau von 188 aus 255 ist `(rgb 0.50 0.50 0.50)`.
- **N39 (P11)** „Vermerkt eine Datei, wie sie gedreht ist, dreht der Host ihr Bild.“ Ein Foto, das man mit dem Telefon hochkant gemacht hat, steht aufrecht.
- **N40 (N14 (c))** „`:preload` sagt, wann der Host eine Datei lädt: `:at-start` vor dem ersten Tick, `:on-cue` vor dem Cue, der sie braucht, `:on-use`, wenn sie gelesen wird; ohne Angabe gilt `:at-start`.“ In `37` lädt `finale` erst vor Cue 3; bis dahin gilt N24.

```fuga
(Images bilder :folder "fotos/")
(let [takt  (/ (seconds now) 8.0)
      nr    (floor-int takt)
      phase (* 8.0 (fract takt))]
  (output main (mix (texture bilder nr) (texture bilder (+ nr 1)) (clamp (- phase 7.0) 0.0 1.0))))
```

Bei 20 s ist `nr` 2 und `phase` 4: das dritte Foto. Bei 23,5 s ist `phase` 7.5: das dritte und das vierte je zur Hälfte.

### Daten

- **N41 (W1)** „`(File x :file pfad :type T :else wert)` ist eine Quelle, deren Wert der Inhalt einer Datei ist, gelesen mit `(file x)`.“ Das Programm unten liest `termine.csv`.
- **N42 (W4)** „Fehlt an einem `File` `:type` oder `:else`, meldet der Prüfer `E-FORM-03`.“ `(File a :file "a.txt" :type String)` ist `E-FORM-03`.
- **N43 (NE1 Punkt 2)** „Bis zum ersten gelesenen Inhalt gilt `:else`, danach der letzte, der sich lesen ließ.“ Auch wenn die Datei im Betrieb verschwindet.
- **N44 (F5)** „Lässt sich ein Teil einer Datei nicht nach ihrem Typ lesen, gilt ihr ganzer Inhalt nicht.“ Unter F5: weiter Führung und Lesung.
- **N45 (F5)** „Die Meldung dazu nennt Datei, Zeile und Grund.“ „termine.csv, Zeile 3: ‚19:3o‘ ist keine Uhrzeit“.
- **N46 (F5)** „Ist der Typ eine Liste von `Result`, wird ein Element, das sich nicht lesen lässt, ein `(Err …)`, und die übrigen gelten.“ Unter F5: `(Ok …)`, `(Err …)`, `(Ok …)`; `oks` gibt Führung und Nachtführung.
- **N47 (F5)** „Lässt sich eine Datei beim Start nicht lesen, gilt der letzte Inhalt, der sich lesen ließ; der Host hebt ihn auf.“ Fehlt sie beim Start, gilt `:else`.
- **N48 (P13)** „Der Typ hinter `:type` ist `String`, `Int`, `Float`, `Bool`, `WallTime`, `Date`, `TimeOfDay`, `Vec2`, `Vec3`, ein Enum ohne Payload oder ein Record, eine Liste, eine `Option`, ein `Result` oder eine `Map` mit `String` als Schlüssel aus solchen Typen; ein anderer ist `E-DATEI-01`.“ `:type Color` und `:type (Texture Color)` sind `E-DATEI-01`.
- **N49 (P13)** „Ist der Typ `String`, ist der Wert der ganze Text der Datei.“ Aus `punkte.csv` wird `"Anna;12\nBen;7\nCem;31"`.
- **N50 (P13)** „Sonst liest der Host eine Datei mit der Endung `.json` als JSON und eine mit `.csv` als Tabelle; eine andere Endung ist `E-DATEI-01`.“ `(File a :file "a.xml" :type (List Int) :else (list Int))` ist `E-DATEI-01`.
- **N51 (P13)** „Aus einer Tabelle kommt eine Liste von Records oder von `Result` davon, je Zeile einer, mit Feldern, die in einer Zelle stehen können; ein anderer Typ ist `E-DATEI-01`.“
- **N52 (P13)** „Ihre erste Zeile nennt die Felder.“
- **N53 (P13)** „Ein Name in einer Datei meint ein Feld, wenn beide ohne Leerzeichen, `-` und `_` und in Kleinbuchstaben gleich sind.“
- **N54 (P13)** „Namen, zu denen es kein Feld gibt, übergeht der Host.“
- **N55 (P13)** „Fehlt ein Feld, gilt sein `:else` und an einer `Option` `(None)`; hat es keines, lässt sich der Record nicht lesen.“
- **N56 (P13)** „Nennt die erste Zeile einer Tabelle zwei Spalten für ein Feld oder keine für eines, das weder `:else` hat noch eine `Option` ist, lässt sich die Datei nicht lesen.“
- **N57 (P13)** „Eine leere Zelle und eine, die am Ende ihrer Zeile fehlt, gelten wie ein fehlendes Feld, an einem `String` ohne `:else` als leerer Text.“
- **N58 (P13)** „Eine Zeile mit mehr Zellen als die erste lässt sich nicht lesen; eine Zeile ohne ein Zeichen übergeht der Host.“
- **N59 (P13)** „Was in doppelten Anführungszeichen steht, ist eine Zelle, auch mit Trennzeichen und Zeilenwechseln darin, und `""` ist darin ein Anführungszeichen.“
- **N60 (P13)** „Das Trennzeichen einer Tabelle ist das häufigste unter Komma, Semikolon und Tabulator außerhalb der Anführungszeichen ihrer ersten Zeile, bei Gleichstand das erste in dieser Folge.“
- **N61 (P13)** „Aus einer Zelle und aus einem Wert in JSON wird ein Wert, wie die Tabelle unten sagt.“
- **N62 (P13)** „Ein Text ist UTF-8, und wenn er das nicht ist, Windows-1252; eine Marke der Byte-Reihenfolge an seinem Anfang gehört nicht zu ihm.“ Das Byte FC allein ist `ü`.
- **N63 (P15)** „Einen neuen Inhalt nimmt der Host, wenn sich die Datei oder der Ordner eine halbe Sekunde lang nicht geändert hat.“ Dauert das Kopieren 3 s, gilt er nach 3,5 s.
- **N64 (P15)** „Ändert sie sich länger als zwei Sekunden ohne eine solche Pause, nimmt er jeden Inhalt, der sich lesen lässt.“ Ein Messgerät schreibt `wert.json` zehnmal in der Sekunde: Ab 2 s sieht das Programm jeden Wert.
- **N65 (E18 Regel 9)** „Ein neuer Inhalt kommt an wie eine Nachricht.“
- **N66 (F6)** „In `:develop` und `:rehearsal` liest der Host eine Datei oder einen Ordner neu, wenn sie sich ändern, außer mit `:watch false`.“
- **N67 (F6)** „In `:show` und `:installation` liest er sie nur mit `:watch true` neu.“ Die Tabelle unter F6.
- **N68 (F6)** „Steht an einem `File` oder `Images` kein `:watch`, gibt `check` den Hinweis `W-HINWEIS-25`.“ `(Images bilder :folder "fotos/")` bekommt ihn.
- **N69 (P14)** „`(ok? q)` ist an einer Quelle aus einer Datei wahr, solange die Datei da ist und sich ihr Inhalt lesen ließ.“
- **N70 (P14)** „`(ready? q)` ist an ihr wahr, sobald ein Inhalt geladen ist.“
- **N71 (P14)** „`(age q)` ist an ihr die Zeit, seit ihr letzter Inhalt angekommen ist.“
- **N72 (P12)** „Fehlt eine Datei oder kann der Host sie nicht lesen, gibt `check` den Hinweis `W-HINWEIS-24`.“ Das Programm startet trotzdem, wie in SZ-05.
- **N73 (P18)** „Hinter `:file` und `:folder` steht ein `String` im Text; anderes ist `E-FORM-03`.“ `(Images b :folder (str "fo" "tos"))` ist `E-FORM-03`. Welches Bild aus einem Ordner gemeint ist, darf das Programm rechnen (N34, N35).
- **N74 (P18)** „Ein solcher Pfad zählt ab dem Ordner des Projekts; ein absoluter und einer mit `..` ist `E-DATEI-02`.“ `"C:/fotos"` und `"../fotos"` sind `E-DATEI-02`. Für `Stored` gilt [[STORE-10]].
- **N75 (P18)** „In einem Pfad zählen Groß- und Kleinbuchstaben auf jedem System.“ Liegt `fotos/` da und steht `"Fotos/"` im Programm, fehlt der Ordner, auch unter Windows.
- **N76 (W2)** „Nennt `texture`, `audio`, `file`, `ended?`, `duration` oder `count` keine Deklaration, die das liefert, meldet der Prüfer `E-DATEI-03`.“ `(audio bilder)` und `(texture flim)` sind `E-DATEI-03`; die Meldung nennt `film`. `texture` und `count` über einem Bild oder einer Liste bleiben, wie sie sind.

```fuga
(defrecord Termin (um TimeOfDay) (was String) (ort (Option String)))
(File termine :file "termine.csv" :type (List Termin) :else (list Termin) :watch true)
(for-each [t (file termine)] t.was)
;; @ 0 termine [(Termin :um 18:00 :was "Führung" :ort (None))]
;; @ 4 termine :gone
```

`["Führung"]` in jedem Tick; `(ok? termine)` ist ab Tick 3 falsch, `(ready? termine)` immer wahr, und `(age termine)` ist die Zeit seit Tick 0 (N43, N65, N69 bis N71).

| Inhalt von `termine.csv` | Wert | Satz |
| --- | --- | --- |
| `Um;Was` und `18:00;Führung` | `["Führung"]`, `ort` ist `(None)` | N52, N53, N55 |
| `was,raum,um` und `Führung,7,18:00` | `["Führung"]`; `raum` übergangen | N54, N60 |
| dasselbe mit einer leeren Zeile am Ende | ebenso | N58 |
| `um;was` und `18:00;"Führung; mit ""Anna"""` | `["Führung; mit "Anna""]` | N59 |
| `um;was` und `18:00` | `[""]` | N57 |
| `um;was;ort` und `18:00;Führung;Hof;2` | nicht zu lesen | N58 |
| `um;was`, `18:00;Führung`, `19:3o;Konzert` | nicht zu lesen | N44 |
| `18:00;Führung`, ohne Kopfzeile | nicht zu lesen: Keine Spalte heißt `um` | N56 |

| Typ | in einer Zelle | in JSON |
| --- | --- | --- |
| `String` | der Text, wie er dasteht | ein Text |
| `Int` | eine Zahl ohne Punkt nach [[READ-06]] | eine Zahl ohne Bruchteil, auch `12.0` |
| `Float` | eine Zahl nach [[READ-06]]; trennt nicht das Komma, auch `21,5` | jede Zahl |
| `Bool` | `true`, `wahr`, `1` und `false`, `falsch`, `0`, ohne Groß und Klein | `true`, `false` |
| ein Enum ohne Payload | der Name eines Falls, verglichen wie ein Feldname (N53) | derselbe als Text |
| `WallTime`, `Date`, `TimeOfDay` | die Texte unter „Uhrzeit und Datum“ | derselbe als Text, `WallTime` auch als Zahl |
| `Vec2`, `Vec3` | nicht in einer Zelle | eine Liste von zwei oder drei Zahlen |
| ein Record | nicht in einer Zelle | ein Objekt |
| eine Liste, eine `Map` | nicht in einer Zelle | eine Liste, ein Objekt |
| eine `Option` | leer ist `(None)` | `null` ist `(None)` |

Liegt eine Zahl außerhalb des Bereichs von `Int` oder `Float`, lässt sie sich nicht lesen, wie bei `parse-int`.

### Schreiben

- **N77 (F7)** „`(CsvLog p :file pfad :type R)` nimmt Nachrichten vom Typ `R`, einem Record, und hängt für jede eine Zeile an die Datei; ohne `:type` ist es `E-FORM-03`.“ Beispiele für diese Sätze stehen in der Tabelle unten.
- **N78 (F7)** „Hat `R` kein Feld vom Typ `WallTime` und steht nicht `:time false` dabei, ist die erste Spalte `time`, die Wanduhr im sendenden Tick.“
- **N79 (F7)** „Heißt ein Feld von `R` `time` und ist es kein `WallTime`, ist das an einem `CsvLog` ohne `:time false` `E-DATEI-01`.“ `(defrecord Lauf (time Float))` ist es: Zwei Spalten hießen gleich.
- **N80 (P16)** „Ein Feld von `R`, dessen Typ nicht in einer Zelle stehen kann, ist `E-DATEI-01`.“ `(pos Vec2)` ist es.
- **N81 (P16)** „Die erste Zeile der Datei nennt die Spalten: `time`, wo es sie gibt, dann die Felder in ihrer Folge.“
- **N82 (P16)** „Nennt die erste Zeile einer vorhandenen Datei andere Spalten, benennt der Host sie um und beginnt eine neue.“
- **N83 (P16)** „Was gesendet ist, steht spätestens nach einer Sekunde in der Datei.“ Fällt um 18:00:05 der Strom aus, steht der Besucher von 18:00:03 darin.
- **N84 (P16)** „Getrennt wird mit Komma, und eine Zahl hat einen Punkt; mit `:separator ";"` wird mit Semikolon getrennt, eine Zahl hat ein Komma, und die Datei beginnt mit der Marke der Byte-Reihenfolge.“
- **N85 (P16)** „Eine Zelle, in der ein Trennzeichen, ein Anführungszeichen oder ein Zeilenwechsel steht, steht in Anführungszeichen.“
- **N86 (P16)** „Kann der Host nicht schreiben, ist `(ok? p)` falsch, und er hält die letzten 10 000 Zeilen fest, bis er es wieder kann.“ Der USB-Stick wird gezogen und nach einer Stunde wieder gesteckt: Keine der 200 Zeilen fehlt.
- **N87 (P16)** „Nennen zwei Deklarationen, die schreiben, dieselbe Datei, meldet der Prüfer `E-GERAET-04` an beiden.“ Zwei `CsvLog` mit `:file "besucher.csv"` sind es.
- **N88 (W7)** „`(Folder f :folder pfad)` nimmt `(WriteImage name bild)` und `(WriteText name text)` und schreibt sie unter diesem Namen in den Ordner.“ `(send (WriteText "a.txt" "x") -> fotos)` schreibt `fotos/a.txt`.
- **N89 (P17)** „Ist eine Datei geschrieben oder nicht zu schreiben, liefert `(port f results)` ein Event `(Ok name)` oder `(Err fehler)`.“ Dort `(Ok "a.txt")`, frühestens einen Tick später.
- **N90 (P17)** „Eine Datei, die es schon gibt, ist ersetzt; bis die neue ganz geschrieben ist, bleibt die alte.“ Fällt beim Schreiben der Strom aus, ist die alte noch ganz da.
- **N91 (P17)** „Ein Name mit `..` und ein absoluter ist `(Err …)`, und nichts ist geschrieben.“ `(WriteText "../a.txt" "x")` ist es. Der Name entsteht erst zur Laufzeit; darum meldet ihn nicht der Prüfer.
- **N92 (P17)** „Geschrieben werden die Farben, die ein Bild-Ausgang zeigen würde; Durchsichtiges bleibt durchsichtig.“ `(rgb 0.5 0.5 0.5)` steht als 188 von 255 in der PNG-Datei.

```fuga
(Gpio knopf :pin 17)
(defrecord Besuch (nummer Int) (ort String) (dauer Float))
(CsvLog protokoll :file "besucher.csv" :type Besuch)
(for-each [_ (port knopf pressed)]
  (send (Besuch :nummer 1 :ort "Halle 2, Süd" :dauer 3.5) -> protokoll))
;; @ 0 wall-clock 2026-12-22T18:00:03+01:00
;; @ 2 knopf pressed
```

| Angabe | Inhalt von `besucher.csv` |
| --- | --- |
| wie oben | `time,nummer,ort,dauer` und `2026-12-22 18:00:03,1,"Halle 2, Süd",3.5` |
| `:separator ";"` | `time;nummer;ort;dauer` und `2026-12-22 18:00:03;1;Halle 2, Süd;3,5` |
| `:time false` | `nummer,ort,dauer` und `1,"Halle 2, Süd",3.5` |
| wie oben, und in der Datei stand schon `time,nummer` | die alte heißt `besucher-1.csv`, die neue beginnt wie in Zeile 1 |

### Uhrzeit und Datum

- **N93 (F4)** „Die Bibliothek hat die Typen `WallTime`, einen Zeitpunkt in ganzen Mikrosekunden seit dem 1.1.1970, 0 Uhr UTC, in 64 Bit, `Date`, einen Tag des Kalenders, und `TimeOfDay`, eine Uhrzeit in ganzen Mikrosekunden seit 0 Uhr.“ Der 22.12.2026, 18:47:21 UTC, ist 1 797 965 241 000 000.
- **N94 (W8)** „`wall-clock` ist der `WallTime`, den die Wanduhr, die Uhr des Rechners, zu Beginn des Ticks zeigt.“ Zwei `wall-clock` in einem Tick sind gleich.
- **N95 (P1, W6)** „`t.date` und `t.time` sind der Tag und die Uhrzeit eines `WallTime` in der Zeitzone, auf die der Rechner zu Beginn des Ticks gestellt ist.“ Um 18:47:21 UTC in Berlin: `2026-12-22` und `19:47:21`.
- **N96 (P1)** „Ein `Date` hat die Felder `year`, `month` und `day` vom Typ `Int` und `weekday` vom Typ `Weekday`.“ `(let [d 2026-12-24] d.month)` ist 12.
- **N97 (P1)** „Eine `TimeOfDay` hat die Felder `hour`, `minute` und `second` vom Typ `Int`.“ `(let [c 18:30] c.minute)` ist 30.
- **N98 (P1)** „`Weekday` ist das Enum mit den Fällen `(Monday)` bis `(Sunday)`.“ `(let [d 2026-12-24] (is d.weekday Thursday))` ist wahr.
- **N99 (F3)** „Ein Blatt `hh:mm` oder `hh:mm:ss` ist eine `TimeOfDay`, wenn es diese Uhrzeit gibt.“ `18:30`, `08:00:05`; `24:00` und `8:30` sind `E-BLATT-01`.
- **N100 (F3)** „Ein Blatt `jjjj-mm-tt` ist ein `Date`, wenn es diesen Tag gibt.“ `2028-02-29`; `2026-02-30` ist `E-BLATT-01`.
- **N101 (P3)** „Zwei `WallTime` voneinander abgezogen ergeben eine `Duration`.“ Unter F4: 11,877 s.
- **N102 (P3)** „Liegt sie außerhalb ihres Bereichs, ist sie die nähere Grenze, mit einer Warnung zur Laufzeit.“ Anders als bei `ShowTime`, wo sie umläuft ([[TIME-07]]): Zeitpunkte, die Jahre auseinanderliegen, sind hier gewöhnlich, und aus „lange her“ darf nicht „gleich“ werden.
- **N103 (P3)** „Ein `WallTime` und eine `Duration` mit `+` oder `-` ergeben einen `WallTime`, auf die nächste Mikrosekunde gerundet; `(- d t)` ist `E-TYP-09`.“ 19:47:21 plus `(seconds 60.0)` ist 19:48:21.
- **N104 (P3)** „Zwei `TimeOfDay` voneinander abgezogen ergeben eine `Duration`, negativ, wenn die zweite später ist.“ `(/ (seconds (- 18:00 17:48)) 60.0)` ist 12.0.
- **N105 (P3)** „`(wall-time d c)` ist der `WallTime` am Tag `d` um `c` in der Zeitzone des Rechners.“
- **N106 (P3)** „Gibt es ihn wegen der Zeitumstellung nicht, ist es der erste Zeitpunkt danach; gibt es ihn zweimal, der erste.“ In Berlin ist `(wall-time 2027-03-28 02:30)` 3:00 Uhr.
- **N107 (P3)** „`WallTime`, `Date` und `TimeOfDay` haben `Eq`, `Ord` und `Hash`.“ `(< 08:00 18:30)` ist wahr.
- **N108 (P3)** „Liegt `a` vor `b`, ist `(time-between? c a b)` wahr, wenn `c` nicht vor `a` und vor `b` liegt.“ `(time-between? 18:00 10:00 18:00)` ist falsch.
- **N109 (P3)** „Liegt `b` vor `a`, ist es wahr, wenn `c` nicht vor `a` oder vor `b` liegt.“ `(time-between? 00:30 18:30 01:00)` ist wahr.
- **N110 (P3)** „Sind `a` und `b` gleich, ist es falsch.“ `(time-between? 10:00 10:00 10:00)`.
- **N111 (P3)** „`(days-between a b)` ist die Zahl der Tage vom `Date` `a` bis zum `Date` `b`, negativ, wenn `b` davor liegt.“ `(days-between 2026-12-22 2026-12-24)` ist 2.
- **N112 (P2)** „Wo der Host einen `WallTime` liest, zählt eine Zahl ab 1970, 0 Uhr UTC, je nach ihrem Betrag in Sekunden (unter 10 hoch 11), Millisekunden (unter 10 hoch 14), Mikrosekunden (unter 10 hoch 17) oder Nanosekunden.“ `1797965241`, `1797965241.123`, `1797965241123` und `1797965241123000` sind derselbe Zeitpunkt, der erste ohne seine Millisekunden.
- **N113 (P2)** „Ein Float mit 32 Bit passt an einen Eintrag vom Typ `WallTime` nicht.“ Der Eintrag behält seinen letzten Wert (N12 und N40 in Teil 1).
- **N114 (P2)** „Als Text liest der Host einen `WallTime`, einen `Date` und eine `TimeOfDay` in den Formen der Tabelle unten.“ `2026-12-22 19:47` und `22.12.2026 19:47` ohne Zone sind in Berlin 18:47 UTC.
- **N115 (P5)** „`(parse-wall-time s)`, `(parse-date s)` und `(parse-time s)` geben für diese Formen `(Some x)` und für jeden anderen Text `(None)`.“ `(parse-time "18.30")` ist `(None)`, `(parse-date "24.12.2026")` ist `(Some 2026-12-24)`.
- **N116 (P4)** „Der Text eines `Date` ist `jjjj-mm-tt`, der einer `TimeOfDay` `hh:mm:ss` und der eines `WallTime` beides mit einem Leerzeichen dazwischen.“ `(format "{}" 18:30)` ist `"18:30:00"`.
- **N117 (P4)** „`(format-time x muster)` ist `muster`, in dem die Buchstaben der Tabelle unten durch die Teile von `x` ersetzt sind.“ `(format-time 2026-12-24 "d.M.yyyy")` ist `"24.12.2026"`.
- **N118 (P4)** „Was in `muster` zwischen zwei `'` steht, steht für sich.“ `(format-time 18:30 "HH:mm 'Uhr'")` ist `"18:30 Uhr"`.
- **N119 (P4)** „Ein anderer Buchstabe, einer, dessen Teil `x` nicht hat, und ein `muster`, das kein `String` im Text ist, sind `E-FORM-03`.“ `(format-time 18:30 "dd")` ist `E-FORM-03`.
- **N120 (P4)** „`EEEE` und `MMMM` brauchen `:lang "de"` oder `:lang "en"` und sind sonst `E-FORM-03`.“ `(format-time 2026-12-24 "EEEE, d. MMMM" :lang "de")` ist `"Donnerstag, 24. Dezember"`.
- **N121** „Die Namen für Uhrzeit und Datum liegen in `time`, die für Bild, Film und Ton in `media`, die für `File`, `CsvLog` und `Folder` in `files`.“

| Typ | Formen als Text |
| --- | --- |
| `Date` | `jjjj-mm-tt`, `t.m.jjjj`, mit einer oder zwei Ziffern für `t` und `m` |
| `TimeOfDay` | `h:mm` oder `h:mm:ss`, mit einer oder zwei Ziffern für `h` |
| `WallTime` | ein `Date`, dann `T` oder ein Leerzeichen, dann eine `TimeOfDay`, auch mit einem Bruchteil der Sekunde (`19:47:21.123`), dann `Z`, `+hh:mm`, `-hh:mm` oder nichts für die Zone des Rechners; oder eine Zahl nach N112 |

| Muster | steht für | an |
| --- | --- | --- |
| `yyyy`, `MM`, `M`, `dd`, `d` | Jahr, Monat und Tag, mit oder ohne führende Null | `WallTime`, `Date` |
| `EEEE`, `MMMM` | Wochentag und Monat als Wort | `WallTime`, `Date` |
| `HH`, `H`, `mm`, `ss` | Stunde von 0 bis 23, Minute, Sekunde | `WallTime`, `TimeOfDay` |

```fuga
[(time-between? wall-clock.time 18:30 01:00) (time-between? wall-clock.time 10:00 18:00)]
;; @ 0 wall-clock 2026-12-22T18:29:59.990+01:00
```

[F F] in Tick 0, [W F] ab Tick 1: Der liegt bei 18:30:00,007, in der Zone der Zeile (P6). Am Tag um 12:00 wäre es [F W].

```fuga
(match wall-clock.date.weekday
  ((Monday) "geschlossen")
  (_ (if (time-between? wall-clock.time 10:00 18:00) "offen" "geschlossen")))
```

Dienstag, 22.12.2026, 19:47 Uhr: „geschlossen“; am selben Tag um 17:59 Uhr „offen“.

### Codes

| Code | Wann | Reparatur |
| --- | --- | --- |
| `E-DATEI-01` | ein Typ oder eine Endung, die keine Datei hergibt (N48, N50, N51, N79, N80) | Typ oder Endung ändern; die Meldung nennt, was geht |
| `E-DATEI-02` | ein absoluter Pfad oder einer mit `..` (N74) | den Pfad ab dem Projekt schreiben |
| `E-DATEI-03` | gelesen wird, was die Deklaration nicht liefert (N76) | die Meldung nennt, was sie liefert |
| `W-HINWEIS-24` | eine Datei fehlt oder ist nicht zu lesen (N72) | die Datei hinlegen, oder so lassen |
| `W-HINWEIS-25` | `File` oder `Images` ohne `:watch` (N68) | `:watch true` oder `:watch false` schreiben |

Eine Angabe, die eine Art nicht kennt, ist `E-GERAET-01`, und eine Deklaration ohne `:file` oder `:folder` ist nicht eingerichtet, `W-HINWEIS-23`, beides wie bei Geräten (N57 und N58 in Teil 1).

| Art | Angaben | liefert |
| --- | --- | --- |
| `Image` | `:file`, `:size`, `:fit`, `:watch`, `:preload` | `(texture x)` |
| `Images` | `:folder`, `:size`, `:fit`, `:watch` | `(texture x i)`, `(texture x name)`, `(count x)` |
| `Video` | `:file`, `:loop` (sonst falsch), `:size`, `:fit`, `:watch`, `:preload` | `(texture x t)`, `(audio x t)`, `(ended? x t)`, `(duration x)` |
| `Sound` | `:file`, `:loop` (sonst falsch), `:watch`, `:preload` | `(audio x t)`, `(ended? x t)`, `(duration x)` |
| `File` | `:file`, `:type`, `:else`, `:watch` | `(file x)` |
| `CsvLog` | `:file`, `:type`, `:separator` (sonst `","`), `:time` (sonst wahr) | nimmt `R` |
| `Folder` | `:folder` | nimmt `(WriteImage name bild)` und `(WriteText name text)`; `(port x results)` |

## Was das aus den Programmen macht

| Programm | was sich ändert | was danach noch fehlt |
| --- | --- | --- |
| `i02-diashow` | die Schleife oben: `floor-int` und `fract`, kein `count` und kein `mod` | nichts |
| `i03-sensor` | das Programm unter F1 | nichts; `Serial` und `AudioOut` bringt Teil 1 |
| `i04-uhr` | `:else (list Termin)`, `(um TimeOfDay)`, und `(first (filter (file termine) (fn [t] (> t.um wall-clock.time))))` nimmt den nächsten Termin statt des ersten | `Font`, `layout`, `draw-text` |
| `i08-exponat` | siehe unten: „heute“ beginnt um Mitternacht von vorn, was heute im Programm fehlt | nichts |
| `g09-csv` | `File` mit `:type (List Zeile)`, die Datei bekommt eine Kopfzeile; drei Zeilen Zerlegen fallen weg | nichts |
| SZ-07 | `(Sound musik :file "finale.wav")`, `(audio musik l.t)`, `(ended? musik l.t)`; die Island `klang` fällt weg | `text` |
| SZ-08 | `:size :original` an seinem Film (K8 A) | nichts aus diesem Paket |
| SZ-05, SZ-11, 10, 29 | `Media` heißt `Video` oder `Sound` | `Timeline` und `Clip` |
| 19 | `(texture film :else (testbild "Film fehlt"))` statt `try` | `WebSocket` |
| 35, 39 | `(Folder out :folder "out/")` und `-> out` statt `-> files`, `(format-time wall-clock "yyyy-MM-dd_HH-mm-ss")`; das Sichern der Striche und der Kalibrierung ist ein `Save` | nichts |
| 37 | `(texture finale (time-true (ready? finale)) :else (fill …))` statt `(if (ready? finale) …)`: Der Film beginnt, wenn er geladen ist | `Budget` |
| 03 | nichts | `Schedule` |

`i08`, der Zähler am Exponat:

```fuga
(Gpio knopf :pin 17)
(defrecord Stand (tag Date) (n Int))
(Stored stand :type Stand :else (Stand :tag 2026-01-01 :n 0))
(defrecord Besuch (nummer Int))
(CsvLog protokoll :file "besucher.csv" :type Besuch)
(defisland zaehler :tick 60 :out [(n Int :init 0)]
  (let [neu   (count (port knopf pressed))
        heute wall-clock.date
        s     (let [alt (prev s (stored stand))]
                (Stand :tag heute :n (+ (if (= alt.tag heute) alt.n 0) neu)))]
    (when (> neu 0)
      (do (Save stand s)
          (send (Besuch :nummer s.n) -> protokoll)))
    (send s.n -> n)))
```

Der letzte Besucher um 17:58 ist der 212. Um Mitternacht steht `n` wieder auf 0, der erste am nächsten Morgen ist die 1, und ein Neustart dazwischen ändert daran nichts.

## Was der Bau an entschiedenen Regeln ändert

- [[READ-20]] bekommt den Wortlaut unter F3 (K3 A). Seine Beispiele mit `08:00` als Ausdruck bekommen eine Uhrzeit statt `E-BLATT-01`; an ihre Stelle kommen `2/60` und `00:03:20:00`.
- Die Zeile „Nativer Operator“ (Decoder, Löser, `history`) in E18 Regel 1 gilt nicht mehr für Filme (W3). Eine Regel auf `main` ist sie nicht.
- [[STORE-09]], [[STORE-10]], [[PORT-13]] und [[RASTER-27]] bleiben.
- Aus Teil 1: N8 und N9 lassen an `OscIn` und `Serial` auch `WallTime`, `Date` und `TimeOfDay` zu; N76 lässt `Audio` an `AudioOut` zu; N49 bekommt seine anderen Quellen, auch `CsvLog` und `Folder` für `ok?`.
- Im Paket Text und Daten bekommen `WallTime`, `Date` und `TimeOfDay` einen Text (dort N11 und N12), und `count`, dort über Listen, zählt auch die Bilder eines Ordners.

## Belege

Gerechnet am 22.12.2026. Den Automaten unter F1 hat das Modell gerechnet (`python model/spec.py run` auf `main` bei 83a459c, zehn Ticks je Sekunde, `time-true` von Hand nach N20 des Pakets „Operatoren mit Zustand“): Die Stelle im Film ist 0 bei 0:10, 45,0 s bei 0:55, 70,0 s bei 1:20 und 100,0 s bei 1:50, einen Tick danach ist es schwarz, und bei 5:00 ist sie wieder 0.

Alle anderen Ergebnisse sind von Hand gerechnet. Eine Prüfung mit frischem Blick hat sie am 22.12.2026 nachgerechnet und 33 Einwände gegen die erste Fassung (b56f1ab) erhoben, 18 davon zwingend; sie sind eingearbeitet, und aus einem ist die Karte K8 geworden.

## Nachtrag 1, 22.12.2026, 20:05 UTC: deine Antworten

| Karte | Antwort | Uhrzeit (UTC) |
| --- | --- | --- |
| 1 Wer sagt, an welcher Stelle ein Film gerade steht? | „Das Programm, mit einer Zeit“ (A, empfohlen) | 20:00:47 |
| 2 Der Film ist zu Ende, der Besucher bleibt stehen. Was sieht man? | „Das letzte Bild“ (A, empfohlen) | 20:00:57 |
| 3 Wie schreibt man eine Uhrzeit wie 18:30 ins Programm? | „Genau so: 18:30“ (A, empfohlen) | 20:01:15 |
| 4 Was für ein Wert ist ein Zeitpunkt wie „22.12.2026, 19:47“? | „Ein eigener Typ“ (A, empfohlen) | 20:01:30 |
| 5 In der Termin-Tabelle ist eine von drei Zeilen kaputt. Was zeigt die Tafel? | „Den alten Stand“ (A, empfohlen) | 20:01:42 |
| 6 Jemand legt im Museum ein Foto in den Ordner der Diashow. Erscheint es? | „Nur wenn das Programm es erlaubt“ (A, empfohlen) | 20:01:51 |
| 7 Ein Knopf zählt Besucher in eine Datei. Was steht in jeder Zeile? | „Datum und Uhrzeit von selbst davor“ (A, empfohlen) | 20:02:04 |
| 8 Wie groß ist ein Film, wenn nichts dazu dasteht? | „So groß wie der Ausgang“ (A, empfohlen) | 20:02:17 |

Als du gewählt hast, stand noch kein Nachtrag im Dokument. Die Sätze zu den acht Karten gelten so, wie sie oben unter A stehen. Gebaut wird erst, wenn du es auf einer eigenen Karte sagst.

## Nachtrag 2, 23.12.2026, 14:10 UTC: der Bau

Um 12:55:56 UTC am 23.12.2026 hast du auf „Soll ich ‚Dateien, Filme und Uhrzeit‘ bauen, mit deinen acht Antworten?“ geantwortet: „Ja, bauen“. Gebaut ist in Pull Request 423, auf „Geräte und Ausgänge“ (Pull Request 403) und „Text und Daten“ (Pull Request 374).

**Drei Sätze mehr.** Beim Bauen fehlte an drei Stellen ein Satz. Keiner hat eine Karte; dein Merge entscheidet sie.

- **N122 (P3)** „Ein `WallTime` und eine `TimeOfDay` geben `hash` ihre Mikrosekunden als zwei Wörter, das untere zuerst, ein `Date` die Zahl seiner Tage seit dem 1.1.1970 als eines.“ N107 gibt den drei Typen `Hash`, und [[RAND-06]] sagt für jeden Typ, aus welchen Wörtern er mischt; für diese drei stand es nirgends.
- **N123 (P17)** „Ein Bild schreibt der Host als PNG; ein `WriteImage`, dessen Name nicht auf `.png` endet, ist `(Err …)`, und nichts ist geschrieben.“ Sonst läge unter `foto.jpg` ein PNG, oder jeder Host schriebe etwas anderes.
- **N124 (P16, P17)** „Was der Host in eine Datei schreibt, ist UTF-8.“ So liest er sie zuerst (N62).

**Neuer Wortlaut in sieben Regeln.** Die drei neuen Typen und `Audio` stehen in Listen, die entschiedene Sätze aufzählen. Der Satz unter F3 ist der erste; die anderen sechs nannte das Dokument nur in Worten:

- [[READ-20]]: „Ein Blatt, das mit einer Ziffer oder mit einem Minus und einer Ziffer beginnt und weder eine Zahl noch eine Uhrzeit noch ein Tag ist, steht nur, wo eine Deklaration es liest, und ist sonst `E-BLATT-01`.“
- [[TEXT-02]]: „Die Operatoren für Text und Daten sind umgebungsfrei, außer wo sie den Text eines `WallTime` geben.“ Der Text eines Zeitpunkts hängt an der Zeitzone des Rechners (N116, W6).
- [[TEXT-07]]: „Einen Text haben `String`, `Int`, `Float`, `Bool`, `Keyword`, `WallTime`, `Date`, `TimeOfDay` und Enums, deren Fälle keinen Payload tragen; ein anderes Argument von `str` und `format` ist `E-TYP-09`.“
- [[DEVICE-08]]: „Der Typ eines Eintrags von `OscIn` ist `Float`, `Int`, `Bool`, `String`, `WallTime`, `Date`, `TimeOfDay`, ein Vektor, `Color`, ein Record mit solchen Feldern, eine Liste davon oder `(Events t)`, wobei `t` einer dieser Typen, `Unit` oder ein Enum mit solchen Feldern ist; ein anderer ist `E-GERAET-02`.“
- [[DEVICE-09]]: „Der Typ eines Eintrags von `Serial` ist `Float`, `Int`, `Bool`, `String`, `WallTime`, `Date`, `TimeOfDay` oder `(Events t)` mit einem davon; ein anderer ist `E-GERAET-02`.“
- [[DEVICE-76]]: „Ein Gerät der Art `AudioOut` nimmt aus einer Island im Sample-Takt `Float` und `Stereo`, aus einer mit `:tick (block n :of f)` `(Block Float n)` und `(Block Stereo n)` und aus jeder anderen `Audio`; anderes ist `E-TYP-09`.“
- [[RAND-05]]: „`(hash x…)` gibt ein `Int` nur aus den Argumenten, `(hash-float x…)` daraus eine `Float` von 0 bis unter 1; Argumente sind Zahlen, `Bool`, `String`, `Keyword`, Vektoren, `Color`, Enums ohne Payload, `ShowTime`, `Duration`, `WallTime`, `Date`, `TimeOfDay`, jeder Typ mit `(derive Hash …)` und Paare aus diesen Typen.“

**Was im Dokument nicht stimmte.**

- W7 sagt, ein `send` nach `files` ohne Deklaration sei `E-PORT-04`. Das gilt im Körper eines `defop`. In einem Ausdruck von `main` ist ein Ziel, das niemand deklariert, ein Ausgang von `main` ([[PORT-32]]): Das Programm ist gültig, und nichts wird geschrieben. Empfohlen bleibt die Deklaration `(Folder …)`.
- N63 zeigt eine Änderung bei 3 s, die sich nicht lesen lässt und um 3,5 s gilt. Nach N64 nähme der Host dann bei 2 s einen Zwischenstand. Das Beispiel der Regel ändert die Datei nach 1,5 s, und sie gilt ab 2 s.
- Unter „Kurz“ steht, den kleinen Installationen fehle danach nur noch die Schrift im Bild. `i02` hält noch an `mix` über zwei Bildern, `i03` an `fill`, das kein Paket bisher bringt, und an `time-true` (Pull Request 380). `g09` und `i08` rechnen.

**Was der Bau festgelegt hat,** wo das Dokument nichts Genaues sagt:

- **Film und Bild.** Mit `:size :original` hat ein Film oder Bild, dessen Datei fehlt, die Bezugsgröße. Vor dem ersten Event von `:on` ist das Bild durchsichtig, auch wo `:else` steht; `:else` gilt, wenn die Datei fehlt. `:else` wird immer gerechnet, wie jedes Argument. N16 gilt auch, solange eine Datei noch lädt, und mit `:loop true`. Lässt sich der neue Inhalt eines Bilds nicht lesen, bleibt das alte (E18 Regel 9).
- **Ton.** `=` an zwei `Audio` ist `E-TYP-12`.
- **Quellen allgemein.** Zwei Quellen dürfen dieselbe Datei lesen; `E-GERAET-04` meint Geräte ([[DEVICE-59]]) und N87. Eine Quelle, die nach einem Swap eine andere Datei oder einen anderen `:type` nennt, ist eine neue (Z7). `(count x)` an einem Namen, den im Programm nichts bindet, hält das Modell am Kasten `library` an, wie bisher. Das `:else` eines `File` ist umgebungsfrei, sonst `E-FREI-01` ([[PURE-58]]). `ready?` und `age` gibt es an jeder Quelle, die etwas liefert.
- **Daten lesen.** In der Tabelle „Vom Text zum Wert“ steht eine Zeile mehr, `Result`. Leerzeichen am Rand einer Zelle zählen nur an einem `String`. Ein Objekt, das ein Feld oder einen Schlüssel zweimal nennt, lässt sich nicht lesen, ebenso ein Name eines Falls, der zwei Fälle meinen kann. Ein Anführungszeichen mitten in einer Zelle ist ein Zeichen. Zeilen enden mit `\n`, `\r\n` oder `\r`. JSON ist, was RFC 8259 sagt. Die fünf Bytes, die Windows-1252 nicht kennt, sind das Zeichen mit ihrer Nummer, wie in einem Browser. Eine Zahl, die kein `WallTime` fasst, ist keiner. Eine Endung zählt, wie sie dasteht: `.JSON` ist `E-DATEI-01`. In einem Pfad trennt auch `\`, und `C:` am Anfang ist absolut. Eine `Map` geht durch jeden Port.
- **Uhrzeit.** Wer den Text eines `WallTime` oder `t.date` und `t.time` rechnet, liest die Zeitzone; das zählt als Lesen von außen ([[PURE-49]]). `(+ d t)` mit der `Duration` vorn geht wie `(+ t d)`. Fällt eine Summe zwischen zwei Mikrosekunden, gewinnt bei Gleichstand die gerade, wie überall ([[NUM-10]]). Ein Leerzeichen am Rand gehört zu keiner Form: `(parse-date " 24.12.2026")` ist `(None)`, anders als bei `parse-int`; in einer Zelle zählt es nicht. Als Text hat ein Jahr mindestens vier Ziffern, und einen Bruchteil der Sekunde lässt der Text weg. An einem Eintrag von `OscIn` oder `Serial` und in einer Datei kommt ein `WallTime` in denselben Formen an.
- **Schreiben.** `WriteText` und `WriteImage` sind zwei Typen der Bibliothek, wie `OscMessage`; ein `=` haben sie nicht. Ein `:type` an einem `CsvLog`, das kein Record ist, und ein Feld vom Typ `Result` sind `E-DATEI-01`. Eine Zeile endet mit `\n`; fehlt es am Ende der vorhandenen Datei, setzt der Host es davor. Die Spalte `time` zeigt die Wanduhr zu Beginn des Ticks, der sendet; in einer Island, die Samples rechnet, also zu Beginn ihres Blocks. Zwei `CsvLog` nennen dieselbe Datei auch dann, wenn sich ihre Pfade nur in `./` oder `//` unterscheiden. Zwei `Folder` dürfen in denselben Ordner schreiben. In der Bilddatei steht die Farbe neben ihrer Deckkraft, nicht damit multipliziert, wie PNG es verlangt.
- **Module.** `wall-clock` liegt wie die anderen Namen für Uhrzeit und Datum in `time`; `WriteText` und `WriteImage` liegen in `files`, `Audio` und `silence` in `media`.
- **Das Drehbuch** (T1): Von einem Bild, Film, Ton und Ordner nennt eine Zeile die Maße, `(Image :size 2 1)`, `(Video :fps 25 :duration 4.0 :size 2 1)`, `(Sound :duration 1.5)`, `(Images :size 2 1 :names "a.jpg" "b.jpg")`. Eine Zeile mehr gibt es: `;; @ 4 termine :unreadable` sagt, dass sich der neue Inhalt nicht lesen lässt. In einem Ordner ist das Bild in der k-ten Datei ein Grau vom Wert k, ein einzelnes Bild ein Grau vom Wert 1.

**Wo die Sätze liegen.** Satz Nn ist die Regel `FILE-n` in `87-files`, N93 bis N112 sind [[TIME-21]] bis [[TIME-40]], N113 ist [[DEVICE-96]], N114 bis N120 sind [[TIME-41]] bis [[TIME-47]], N121 ist [[FILE-93]], N122 [[TIME-48]], N123 [[FILE-94]] und N124 [[FILE-95]].

## Nachtrag 3, 23.12.2026, 14:43 UTC: die Durchsicht des Baus

Eine Prüfung mit frischem Blick hat am 23.12.2026 den ganzen Bau gelesen (Stand 227beb55) und 21 Einwände erhoben, 10 davon zwingend. Sie sind eingearbeitet. Aus zweien sind Sätze geworden; keiner hat eine Karte, dein Merge entscheidet sie.

- **N125 (P8)** „Kommt dasselbe `audio` im Ton eines Ausgangs mehrmals vor, ist jedes Vorkommen eine eigene Stimme, und das n-te führt das n-te des Ticks davor weiter.“ N12 zählt die `audio` im Text. Ruft ein Programm einen `fn` mit einem `audio` zweimal auf, steht es einmal im Text und klingt zweimal:

  ```fuga
  (let [f (fn [t] (audio gong t))]
    (output boxen (+ (f (seconds 0.5)) (f (seconds 1.0)))))
  ```

- **N126 (P16)** „Lässt sich eine vorhandene Datei nicht als Tabelle lesen, benennt der Host sie um und beginnt eine neue.“ Fällt mitten in einer Zeile der Strom aus, kann in der Datei eines `CsvLog` ein Anführungszeichen offen stehen: `7,"Hal`. Jede Zeile, die der Host dahinter hängte, gehörte noch zu dieser Zelle, und niemand könnte die Datei mehr lesen. So bleibt die alte, wie sie ist, unter `besucher-1.csv`, wie bei N82.

**Neuer Wortlaut in einer achten Regel.** [[IFACE-21]] zählt auf, welche Typen `Ord` von selbst haben; N107 gibt es den drei neuen: „`Int`, `Float`, `String`, `ShowTime`, `Duration`, `WallTime`, `Date` und `TimeOfDay` haben `Ord` von selbst.“

**Was die Durchsicht noch festgelegt hat,** wo das Dokument nichts Genaues sagt:

- Eine Quelle ist nach einem Swap auch dann eine neue, wenn ihr `:type` noch gleich heißt, sein Record oder sein Enum aber anders aussieht (Z7), wie ein Ausgang eines Geräts ([[DEVICE-55]]). `./wal.mp4` und `wal.mp4` sind dieselbe Datei.
- Liegt eine Stelle im Ton zwischen zwei Samples, gilt das frühere (N7), wie beim Bild (N1).
- Ein `prev` über `wall-clock` hält am Kasten `time-values` an wie eines über `now`: Wo seine Zelle liegt, hat noch niemand gesagt.
- Hinter `texture` und `count` gilt ein Name, den ein `let` bindet, vor der Quelle gleichen Namens; `audio`, `file`, `duration` und `ended?` lesen immer die Quelle, wie `port` ein Gerät.
- Ein Name an einem `Folder`, der einen Ordner nennt oder nichts (`unter/`, `.`, `""`), ist `(Err …)` wie einer, der aus dem Ordner führt (N91).
- Eine Zeile eines `CsvLog`, in der sonst kein Zeichen stünde, steht als `""` in der Datei, damit das Lesen sie nicht übergeht (N58).
- `E-DATEI-01` an einem Feld `time` (N79) gilt auch für `Time`: Beim Lesen zählt Groß und Klein nicht (N55).

[[FILE-96]] ist N125 und [[FILE-97]] N126.
