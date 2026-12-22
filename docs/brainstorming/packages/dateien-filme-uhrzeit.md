# Dateien, Filme und Uhrzeit: Fragen zum Entscheiden

Paket Dateien, Filme und Uhrzeit, [Issue #419](https://github.com/fugator/fugator/issues/419), der zweite Teil von „Geräte und Ausgänge“ ([Issue #398](https://github.com/fugator/fugator/issues/398), Pull Request 403). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei 83a459c. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Das Paket sagt, wie Filme, Fotos, Töne und Daten aus Dateien in ein Programm kommen, wie ein Programm ein Protokoll und Bilder auf die Platte schreibt und wie es mit Uhrzeit und Datum umgeht. Danach fehlt den kleinen Installationen `i02`, `i03`, `i04` und `i08` aus Pull Request 395 nur noch die Schrift im Bild.
2. Sieben Punkte bekommen eine Karte (K1 bis K7), bei jedem empfehle ich A.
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

4. Ohne Karte entscheidet dein Merge 7 Wurzeln und Konflikte, 18 kleine Fragen, 2 Fragen an die Werkzeuge und 7 Folgerungen. 78 Sätze kommen neu dazu; ihr Wortlaut steht unten.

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

**Stand.** `python model/spec.py run` hält an `Video`, `Images`, `File`, `CsvLog`, `wall-clock` und `format-time` an (Kasten `library`), an `08:00` und `2026-12-24` meldet es `E-BLATT-01`. Im Korpus deklarieren acht Dateien einen Film oder Ton, eine liest die Uhr, eine nennt Öffnungszeiten und zwei schreiben Dateien.

**Womit ich gerechnet habe.** Das Modell kennt keine Datei und keine Uhr; die Ergebnisse habe ich von Hand aus den Sätzen gerechnet. Den Automaten aus F1 habe ich im Modell nachgestellt (unter „Belege“). `main` rechnet mit 60 Hz.

**So liest du es.** Nach ADR-0079 bekommt eine Karte, was man beim Schreiben oder auf der Bühne spürt, an einem Programm eines Szenarios oder des Korpus, oder wo du eine willst. K4 steht hier, weil du den Typ für Zeitpunkte auf Karten entscheiden willst. Alles andere steht hier mit Empfehlung und Grund, und dein Merge entscheidet es; die Entscheidung nennt dann jeden Punkt einzeln (ADR-0047 Satz 4).

**Zusagen.** [[ZS-10]] (Noch einmal gleich): Die Uhr der Wand, der Inhalt einer Datei und ihr Status sind Eingänge des Ticks und stehen im Journal (Z1). [[ZS-19]] und [[ZS-25]] (Zustellung): Ein neuer Inhalt kommt an wie eine Nachricht, zwischen zwei Ticks. [[ZS-26]] bis [[ZS-29]] (Swap und Neustart): Unter K1 A hat ein Film keinen eigenen Zustand; wo er steht, weiß das Programm, und dafür gilt, was für jeden Zustand gilt. Die Gesetze [[ZS-20]] bis [[ZS-24]] rechnen ohne Drehbuch, also ohne Dateien und Uhr.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Karte | Programm von der Bühne | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| F1 Wer sagt, wo ein Film steht? | **K1** | `i03`; SZ-07, die Musik im Finale | A: Bild und Ton laufen gleich, Pause und Sprung sind gewöhnliche Zeit. B: ein falsches Bild bei jedem Neustart. C: Bild und Ton laufen auseinander | E18 Regel 1, Zeile „Nativer Operator“ (W3) |
| F2 Was zeigt ein Film nach seinem Ende? | **K2** | `i03`, der Besucher bleibt länger als der Film | A: das letzte Bild. B: nichts, also schwarz | keiner |
| F3 Wie schreibt man 18:30 ins Programm? | **K3** | 03-foyer, `:from 08:00`; Licht ab 18:30 | A: `18:30`. B: ein Aufruf. C: ein Text, dessen Tippfehler erst abends auffällt | [[READ-20]], unter A zu ändern |
| F4 Was für ein Wert ist ein Zeitpunkt? | **K4** | dein Auftrag; eine Messung mit Millisekunden seit 1970 | A: eigener Typ. B: derselbe wie `now`, Verwechseln fällt nicht auf. C: große Zahlen, Sekunden und Millisekunden fallen nicht auf | keiner |
| F5 Eine Zeile einer Datei ist kaputt | **K5** | `i04`, die Termine | A: Die Tafel zeigt weiter den alten Stand. B: Ein Termin fehlt, und niemand merkt es | E18 Regel 9: „ein fehlgeschlagenes Neuladen behält das Alte“ |
| F6 Jemand legt im Museum ein Foto in den Ordner | **K6** | `i02`, die Diashow | A: Es erscheint, wenn das Programm es erlaubt. B: Es erscheint immer | E18 Regel 9, unter B zu ändern |
| F7 Was steht in einer Zeile des Protokolls? | **K7** | `i08`, der Zähler am Exponat | A: Datum und Uhrzeit stehen von selbst davor. B: nur, was man hinschreibt | keiner |
| W1 bis W7 | keine | | Konflikte, die entschiedener Text oder die Karten beantworten, und Wurzeln, die kein Programm der Bühne trennt | jeweils genannt |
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
| Ein Startwert muss dastehen; ein Foto zeigt man ganz, mit Balken; geprobt wird mit Zeilen `;; @ k` am Ende der Datei | deine Karten K2, K7 und K8 vom 22.12. (Pull Request 403) | keine |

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

**B: der Film selbst.** Er läuft vom Start des Programms an, und Nachrichten steuern ihn: `(send (Restart) -> film)`, `(send (Pause) -> film)`. Gelesen wird `(texture film)`.

**C: die Stelle im Programm, an der er steht.** `(texture film)` läuft, solange der Zweig läuft, in dem es steht, und hält mit ihm an, wie jede Zelle in einem `if`. `(texture film :restart nah)` beginnt von vorn.

**Was daraus wird.** Der Film ist 90 Sekunden lang. Jemand kommt bei 0:10, geht bei 0:40, kommt bei 0:55 wieder, geht bei 1:20. Der Nächste kommt bei 5:00.

| Zeit | A | B | C |
| --- | --- | --- | --- |
| 0:10 | Bild und Ton von vorn | ein Bild lang der Film an der Stelle 10 s, dann von vorn | von vorn |
| 0:55 | läuft weiter, Stelle 45 s | ebenso | ebenso |
| kurz nach 1:50 | schwarz | schwarz; der Film läuft ungesehen weiter | schwarz; der Film steht an seinem Ende |
| 5:00 | Bild und Ton von vorn | wieder ein Bild lang die falsche Stelle, dann von vorn | das Bild von vorn; der Ton nur, wenn auch dort `:restart` steht |

Unter B kommt die Nachricht frühestens im nächsten Tick an ([[ZS-19]]). Darum sieht man bei jedem Neustart für ein Bild, wo der Film gerade war. Unter C sind Bild und Ton zwei Stellen im Programm und führen zwei Stände; in `i03`, wie es heute dasteht, trägt nur das Bild `:restart`, und beim zweiten Besucher laufen sie auseinander.

**SZ-07.** Der Automat führt schon „die Uhr des Akts“ `l.t`, die in der Pause steht. Unter A ist die Musik `(audio musik l.t)`: Sie steht in der Pause von selbst, läuft bei „Weiter“ dort weiter und beginnt bei jeder Vorstellung von vorn. Ihr Ende ist `(ended? musik l.t)`, gleich dort, wo der Automat es braucht. Die eigene Island `klang` mit ihrem Rückweg `fertig` fällt weg.

**Warum A.** Bild und Ton bekommen dieselbe Zeit und laufen damit gleich. Pause, Sprung, Zeitlupe und eine Timeline sind gewöhnliches Rechnen mit einer Zeit; nichts davon braucht einen Befehl. Und ein Bild hängt nur von der Datei und der Zeit ab: Beim Nachspielen, nach einem Neustart und auf einem zweiten Beamer ist es dasselbe. **Was A kostet.** Man muss einmal verstehen, dass ein Film eine Zeit bekommt. Und der häufigste Fall, „bei Knopfdruck von vorn“, wäre lang; dafür gibt es die Kurzform `:on` (P7): `(audio gong :on (port knopf pressed))`.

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

**C: als Text,** `"18:30"`. Ein Vergleich mit einer Uhrzeit liest ihn.

| Geschrieben | A | B | C |
| --- | --- | --- | --- |
| um 18:29:59 und 18:30:00 | 0.3 und 1.0 | ebenso | ebenso |
| um 0:59:59 und 1:00:00 | 1.0 und 0.3 | ebenso | ebenso |
| vertippt: 18:60 | Fehler vor dem Start, `E-BLATT-01` | `(time-of-day 18 60)`: Fehler vor dem Start, solange beide Zahlen dastehen | erst um 18:60 fällt auf, dass nichts geschieht |
| vertippt: der Tag 2026-02-30 | Fehler vor dem Start | ebenso | nie |

**Warum A.** So liest man es, und im `Schedule` steht es schon so; zwei Schreibweisen für dieselbe Uhrzeit gäbe es nur unter B. Tippfehler fallen vor dem Start auf. **Was A kostet.** Eine Uhrzeit ist nicht mit einer Dauer zu verwechseln, sieht aber so aus: `00:10` ist zehn Minuten nach Mitternacht, nicht zehn Sekunden. Wer sie als Dauer benutzt, bekommt einen Typfehler. Timecode wie `00:03:20:00` und Brüche wie `2/60` bleiben, wie du es entschieden hast.

### F4 Was für ein Wert ist ein Zeitpunkt? (K4)

**Der Fall.** Eine Wetterstation schreibt `wetter.json`: `{"zeit": 1797965241123, "temp": 21.5}`. Die Zahl sind Millisekunden seit 1970, hier der 22.12.2026, 19:47:21. In einen `Int` passt sie nicht, und in Text verpackt gibt `parse-int` `(None)`. Das Programm soll zeigen, wie alt die Messung ist, und nach zehn Minuten sagen, dass sie veraltet ist.

**A (Empfehlung): ein eigener Typ, `WallTime`,** ein Zeitpunkt auf der Uhr der Wand, neben `ShowTime`, einem Zeitpunkt der Show. Man nennt ihn als Typ des Feldes, und der Host liest die große Zahl hinein:

```fuga
(defrecord Messung (zeit WallTime) (temp Float))
(File wetter :file "wetter.json" :type (Option Messung) :else (None) :watch true)
(match (file wetter)
  ((Some m) (if (< (- wall-clock m.zeit) (seconds 600.0)) (format "{} Grad" m.temp) "veraltet"))
  ((None)   "keine Messung"))
```

Zwei Zeitpunkte voneinander abgezogen ergeben eine `Duration`, wie bei `ShowTime`. Dazu die Teile, die man braucht: `m.zeit.date`, `m.zeit.time`.

**B: derselbe Typ wie `now`.** Ein Typ weniger zu lernen. Aber `now` zählt ab dem Beginn der Show und die Uhr der Wand ab 1970.

**C: ganze Zahlen mit 64 Bit.** Man rechnet selbst: `(- jetzt m.zeit)` in Millisekunden.

| Geschrieben, um 19:47:33 | A | B | C |
| --- | --- | --- | --- |
| Alter der Messung | 11,9 s | 11,9 s | 11877, und man muss wissen, dass es Millisekunden sind |
| aus Versehen `(- now m.zeit)` | Fehler vor dem Start, `E-TYP-09` | kein Fehler, aber eine Dauer ohne Sinn: Die zwei Uhren liegen 57 Jahre auseinander | eine große Zahl, ohne Fehler |
| die Station schickt Sekunden statt Millisekunden | der Host erkennt es an der Größe der Zahl (P2) | ebenso | die Messung ist angeblich 57 Jahre alt |
| welcher Tag war das? | `m.zeit.date` | `m.zeit.date`; `now.date` wäre der 1.1.1970 | selbst rechnen, mit Zeitzone und Sommerzeit |

**Warum A.** Die zwei Uhren zu verwechseln ist der Fehler, der hier wehtut, und nur A meldet ihn. Der Name sagt, welche Uhr gemeint ist. **Was A kostet.** Ein Typ mehr, und mit `Date` und `TimeOfDay` für den Tag und die Uhrzeit sind es drei (P1).

### F5 Eine Zeile einer Datei ist kaputt (K5)

**Der Fall.** `i04`, die Infotafel. Um 17:50 speichert jemand eine neue `termine.csv`, mit einem Buchstaben, wo eine Null stehen sollte:

```
um;was
18:00;Führung
19:3o;Konzert
21:00;Nachtführung
```

Vorher standen darin 18:00 Führung und 20:00 Lesung.

**A (Empfehlung): Die ganze Datei gilt nicht.** Die Tafel zeigt weiter den alten Stand, `(ok? termine)` ist falsch, und die Meldung nennt Datei, Zeile und Grund: „termine.csv, Zeile 3: ‚19:3o‘ ist keine Uhrzeit“. Wer die heilen Zeilen will, sagt es im Typ: `:type (List (Result Termin))` liefert je Zeile ein `(Ok …)` oder `(Err …)`, und `(oks (file termine))` nimmt die heilen (`Result` und `oks` bringt das Paket „Löcher und Fehler“, Pull Request 407).

**B: Die Zeile fällt weg.** Alle anderen gelten sofort, und es gibt eine Meldung.

| | A | B |
| --- | --- | --- |
| Tafel ab 17:50 | 18:00 Führung, 20:00 Lesung | 18:00 Führung, 21:00 Nachtführung |
| Was daran falsch ist | die abgesagte Lesung steht noch da | das Konzert fehlt, und an der Tafel merkt es niemand |
| nach dem Verbessern | alle drei neuen Termine | ebenso |
| beim ersten Start, wenn es noch keinen alten Stand gibt | `:else`, hier keine Termine | die zwei heilen |

**Warum A.** So hast du es für Dateien schon gewollt: „ein fehlgeschlagenes Neuladen behält das Alte“ (E18 Regel 9). Eine halbe Datei zu zeigen ist schlimmer als eine alte, weil eine Lücke nicht auffällt. **Was A kostet.** Ein Tippfehler hält alle Änderungen der Datei auf, bis jemand die Meldung liest.

### F6 Jemand legt im Museum ein Foto in den Ordner (K6)

**Der Fall.** `i02`, die Diashow aus `fotos/`. Sie läuft im Museum, im Modus `:installation`. Jemand kopiert ein Foto in den Ordner.

**Was gilt.** E18 Regel 9 lädt Dateien beim Entwickeln von selbst neu, in `:show` nicht, und für `:installation` gilt dasselbe wie für `:show`. Der Grund: In einer Show soll sich nichts ändern, was niemand ändern wollte.

**A (Empfehlung): Es erscheint, wenn das Programm es erlaubt.** Mit `:watch true` liest der Host den Ordner auch in der Show neu; `i04` schreibt es an seinen Terminen schon so. Steht an `Images` oder `File` nichts dazu, sagt `check`, dass zu Hause neu geladen wird und in der Show nicht (`W-HINWEIS-25`).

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

**Warum A.** Ein Protokoll ohne Uhrzeit braucht fast niemand, und dass sie fehlt, merkt man erst, wenn es zu spät ist. Hat der Record selbst ein Feld vom Typ `WallTime`, kommt keine zweite Spalte dazu: Dann hat jemand an die Zeit gedacht. **Was A kostet.** Eine Spalte steht in der Datei, die im Record nicht steht; liest man das Protokoll mit `File` zurück, übergeht der Host sie, wie jede Spalte, die der Record nicht nennt.

## Wurzeln und Konflikte ohne Karte

**W1 `File` neben `Stored`.** Beide geben einen Wert aus einer Datei. Empfehlung: zwei Arten, denn sie unterscheiden sich darin, wem die Datei gehört. In ein `Stored` schreibt nur das Programm; der Host wählt die Form, und sie ist bitgleich ([[STORE-20]]). Eine Datei hinter `File` schreibt jemand anders: ein Mensch, eine Tabelle, ein anderes Programm. Das Programm liest sie nur, und sie kann sich ändern, während es läuft. `g09-csv` nimmt heute `Stored` und bekommt `File`.

**W2 Wie man liest.** Der Korpus liest `(play film)`, `(texture film)`, `(play-file "finale.wav")`, `(track Stueck bild)`, `film.audio` und `termine`. Empfehlung: `(texture film t)`, `(texture bilder i)` und `(texture logo)` für Bilder, `(audio film t)` und `(audio musik t)` für Ton, `(file termine)` für Daten, so wie `(stored x)` und `(control x)`. Die Arten heißen `Video`, `Sound`, `Image`, `Images` und `File`. `(play film :else …)` aus NE1 und die Art `Media` waren Beispiele für den Ersatz; der Satz dahinter gilt weiter, geschrieben `(texture film t :else …)`. Ein Name allein (`termine`) liest nichts: In diesem Programm steht jedes Lesen von außen in einer Klammer, die es sagt.

**W3 Der Decoder.** E18 Regel 1 führt ihn als nativen Operator mit Zustand an einer Stelle im Programm. Unter K1 A hat ein Film keinen Zustand im Programm; der Host hält Decoder und geladene Bilder im Vorrat, wie eine Datei. Die Zeile der Tabelle gilt dann für Decoder von Strömen (Kamera, Netz), nicht für Filme. Unter K1 C bliebe sie.

**W4 `:else` muss dastehen.** An einem `File` stehen `:type` und `:else`; fehlt eines, ist es `E-FORM-03`, wie an einem `Stored` ([[STORE-09]]). NE1 lässt ohne Ersatz den neutralen Wert des Typs gelten; für einen eigenen Record gibt es keinen, und deine Karte K2 vom 22.12. will am Sensor denselben Grundsatz. Bilder und Filme brauchen keines: Ihr neutraler Wert ist durchsichtig, bei Ton Stille.

**W5 Fotos verschiedener Größe.** `i02` mischt zwei Fotos mit `mix`, und gemischt werden nur gleiche Größen ([[RASTER-25]]). Empfehlung: Alle Bilder eines `Images` haben dieselbe Größe: `:size`, sonst die Bezugsgröße der Island, die liest; der Host passt jedes ein, ganz und mit durchsichtigen Rändern, mit `:fit :cover` füllend. Das ist deine Karte K7 (ein Foto 3:2 mit Balken), einen Schritt früher. [[RASTER-27]] sagt „Umgerechnet wird nur am Ausgang“; eine Quelle ist davon nicht betroffen, weil NE1 und 6.2 sie in ihrer deklarierten Größe liefern lassen, wie die Kamera in Teil 1. Ein einzelnes `Image` und ein `Video` behalten ihre eigene Größe, denn SZ-08 rechnet mit den 3552 Pixeln seines Films.

**W6 Die Zeitzone** ist die, auf die der Rechner gestellt ist; ein Programm nennt keine. Eine Installation, die von Berlin nach Montreal reist, geht damit richtig, sobald der Rechner richtig geht. Sommerzeit rechnet der Host. Wer die Zeit eines anderen Orts zeigen will, braucht später einen Operator dafür; kein Programm des Korpus tut es.

**W7 `wall-clock` ist ein Name ohne Klammern,** wie `now` und `tick-dt`: ein Eingang des Ticks, der im ganzen Tick gleich bleibt. `i04` schreibt `(wall-clock)`, `35` `(wall-clock-text)`. Mit dem Namen gehen Feldpfade: `wall-clock.time`.

## Kleine Fragen

**P1 Drei Typen und ihre Teile.** `WallTime` ist ein Zeitpunkt, `Date` ein Tag im Kalender, `TimeOfDay` eine Uhrzeit. `t.date` und `t.time` geben den Tag und die Uhrzeit eines `WallTime`; `d.year`, `d.month`, `d.day` und `d.weekday` die Teile eines Tags, `c.hour`, `c.minute` und `c.second` die einer Uhrzeit. `Weekday` ist ein Enum, `(Monday)` bis `(Sunday)`. Ein `WallTime` zählt ganze Mikrosekunden seit 1970 in 64 Bit und reicht damit 292 000 Jahre in beide Richtungen.

**P2 Zeitpunkte von außen.** Nennt ein Feld in einer Datei oder ein Eintrag von `OscIn` oder `Serial` den Typ `WallTime`, passen eine Zahl und ein Text. Die Zahl zählt ab 1970 in UTC: unter 100 Milliarden sind es Sekunden, sonst Millisekunden. So gelesen reichen Sekunden bis ins Jahr 5138 und Millisekunden ab März 1973; dazwischen kann man sich nicht irren. Der Text ist `2026-12-22T19:47:21`, mit `Z` oder `+01:00` dahinter in der genannten Zone, sonst in der des Rechners; ein Leerzeichen statt des `T` geht auch. Ein `Date` ist `2026-12-24` oder `24.12.2026`, eine `TimeOfDay` `18:30`, `8:30` oder `18:30:05`. `12/24/2026` passt nicht, weil `03/04/2026` zwei Tage sein kann.

**P3 Rechnen.** `(- a b)` zweier `WallTime` ist eine `Duration`; plus oder minus eine `Duration` gibt wieder einen `WallTime`. `<` und `=` vergleichen zwei gleiche Typen. Eine `Duration` fasst 420 Tage; liegen zwei Zeitpunkte weiter auseinander, ist es die Grenze, mit einer Warnung, wie bei `(seconds x)` ([[TIME-17]]). Für Tage gibt es `(days-between a b)`: vom 22.12. bis zum 24.12. sind es 2. `(time-between? c a b)` ist wahr von a bis vor b, auch über Mitternacht. Zwei Zeilen, die man sonst falsch schreibt: „ab 18:30“ ist `(>= t.time 18:30)`, nicht `(and (>= t.time.hour 18) (>= t.time.minute 30))`, das um 19:10 falsch ist.

**P4 Zeit als Text.** `str` und `format` schreiben `2026-12-22 19:47:21`, `2026-12-22` und `19:47:21`. `(format-time x muster)` schreibt nach einem Muster aus `yyyy`, `MM`, `M`, `dd`, `d`, `HH`, `H`, `mm` und `ss`; jedes andere Zeichen, das kein Buchstabe ist, steht für sich. `(format-time uhr "d.M.yyyy, HH:mm")` ist `22.12.2026, 19:47`. Tag und Monat als Wort brauchen eine Sprache: `(format-time uhr "EEEE, d. MMMM" :lang "de")` ist `Dienstag, 22. Dezember`. Das Muster steht im Text des Aufrufs, wie bei `format`, und ein unbekannter Buchstabe ist `E-FORM-03`.

**P5 Zeit aus Text im Programm.** `(parse-time s)`, `(parse-date s)` und `(parse-wall-time s)` geben `(Some x)` oder `(None)`, wie `parse-int` seit deiner Karte 7 vom 22.12.; sie nehmen dieselben Formen wie P2, `parse-wall-time` auch die Zahl. `(parse-wall-time "1797965241123")` ist der 22.12.2026, 18:47:21 UTC.

**P6 Die Uhr stellen.** Ein Drehbuch stellt sie mit `;; @ 0 wall-clock 2026-12-24T17:59:50+01:00`; von da an läuft sie mit der Show. So probt man am Nachmittag, was um 18:00 geschieht, wie mit den Zeilen für einen Sensor (deine Karte K8). Ohne eine solche Zeile hält das Modell an `wall-clock` an, denn es weiß die Uhrzeit nicht.

**P7 Die Kurzform `:on`.** `(audio gong :on e)` und `(texture film :on e)` spielen bei jedem Event in `e` von vorn; davor ist der Ton still und das Bild durchsichtig. Genau: `t` ist die Summe von `tick-dt` seit dem letzten Tick mit einem Event in `e`. Zwei Drücke kurz hintereinander: Der zweite beginnt von vorn, der erste klingt nicht aus.

```fuga
(Gpio knopf :pin 17)
(Sound gong :file "gong.wav")
(AudioOut boxen)
(output boxen (audio gong :on (port knopf pressed)))
```

**P8 Ton in `main`.** `(audio film t)` hat in `main` und jeder Island im Bildtakt den Typ `Audio`: Ton, den der Host spielt. Man kann ihn mit einer Zahl malnehmen, zwei addieren und mit `if` und `match` wählen; `(silence)` ist Stille. Eine Lautstärke, die sich von Tick zu Tick ändert, gleitet. In einer Island im Sample-Takt oder mit `:block` ist `(audio film t)` `Stereo` oder `(Block Stereo n)`, und man kann damit rechnen wie mit einem Mikrofon. Ein Ton mit einem Kanal steht auf beiden.

**P9 Wie der Ton der Zeit folgt.** Rückt `t` so weit vor wie der Tick, spielt der Ton ohne Unterbrechung weiter; steht `t`, ist er still; springt `t`, springt er mit einer kurzen Blende. Zeitlupe und Rückwärts klingen damit zerhackt; Tonhöhe mitziehen kommt mit dem Paket zum Ton. Kommt ein Tick zu spät, spielt der Host weiter: Ein Ruckler im Bild ist keiner im Ton.

**P10 Der Ordner.** `(count bilder)` ist die Zahl der Bilder, ihre Folge die der Dateinamen, wobei Zahlen darin als Zahlen zählen: `bild2.jpg` vor `bild10.jpg`. `(texture bilder i)` zählt im Kreis, `i` 12 von 12 Bildern ist wieder das erste. Damit entfällt das `mod` in `i02` und der Sonderfall eines leeren Ordners; er liefert `:else`, sonst durchsichtig. Unterordner und andere Dateien zählen nicht. Kommt ein Foto dazu, verschieben sich die Nummern dahinter, und eine Diashow, die mit der Zeit zählt, springt einmal.

**P11 Farben.** Eine Datei nennt ihren Farbraum oder meint sRGB; der Host rechnet in den linearen Raum von `Color` um ([[RASTER-53]]). Ein Foto, unverändert ausgegeben, sieht damit aus wie in einem Bildprogramm. Die Lage im Bild ist die eines Fotos: Die erste Zeile liegt oben ([[RASTER-13]]), gedreht nach der Angabe der Kamera in der Datei (EXIF).

**P12 Welche Formate** der Host liest, gehört zur Engine und in ihr Handbuch: PNG, JPEG und WebP, HAP und H.264, WAV, FLAC und MP3 sind der Plan. Was er nicht lesen kann, meldet `check` vor dem Start wie eine Datei, die fehlt: mit dem Hinweis `W-HINWEIS-24`. Ein Hinweis und kein Fehler, weil SZ-05 will, dass die Show ohne den Film läuft.

**P13 Daten lesen.** Der Typ sagt, was herauskommt, die Endung, wie die Datei geschrieben ist. `String` ist der ganze Text, bei jeder Endung. `.json` liest Zahlen, Text, wahr und falsch, `null` als `(None)`, Listen, eine `Map` mit Texten als Schlüsseln, Records nach Feldnamen und einen Fall eines Enums ohne Payload nach seinem Namen. `.csv` liest eine Liste von Records: Die erste Zeile nennt die Spalten. Ein Feldname passt, wenn er ohne Leerzeichen, `-` und `_` und ohne Groß und Klein derselbe ist: `max-temp` nimmt „max_temp“, „maxTemp“ und „Max Temp“. Was der Record nicht nennt, übergeht der Host; fehlt ein Feld, gilt sein `:else` ([[REC-06]]), an einer `Option` `(None)`, sonst ist die Datei kaputt. Ein Trennzeichen ist Komma, Semikolon oder Tabulator, je nachdem, welches in der ersten Zeile am häufigsten steht; trennt kein Komma, darf eine Zahl `1,5` heißen. Damit gehen Tabellen, wie ein deutsches Excel sie schreibt. Text ist UTF-8, und wo er das nicht ist, Windows-1252.

**P14 Status.** `(ok? termine)` ist wahr, wenn die Datei da ist und ihr jetziger Inhalt gelesen werden konnte; `(ready? film)`, sobald das erste Mal etwas geladen war; `(age termine)` ist die Zeit seit dem letzten neuen Inhalt. An einem `Video` und einem `Sound` sagt `ready?`, dass der Host sofort spielen kann.

**P15 Wann ein neuer Inhalt gilt.** Erst, wenn sich die Datei eine halbe Sekunde lang nicht geändert hat; so sieht das Programm nie eine halb kopierte. Alles, was in einem Ordner in dieser Zeit dazukam, erscheint in einem Tick.

**P16 Das Protokoll als Datei.** `CsvLog` trennt mit Komma, mit `:separator ";"` so, dass ein deutsches Excel sie mit einem Doppelklick öffnet. Zahlen haben einen Punkt, Text steht in Anführungszeichen, wo er sie braucht. Der Host hängt an, was schon da ist, und schreibt spätestens nach einer Sekunde; fällt der Strom aus, fehlt höchstens diese. Passt die erste Zeile einer Datei nicht mehr zum Record, weil ein Feld dazukam, benennt er sie um (`besucher-1.csv`) und beginnt eine neue. Ist die Platte voll, hält er 10 000 Zeilen fest, und `(ok? protokoll)` ist falsch.

**P17 Ein Bild oder einen Text schreiben.** `(send (WriteImage "foto.png" bild) -> files)` und `(send (WriteText "liste.txt" s) -> files)`, wie in `35`. Der Host schreibt nebenher; `(port files results)` liefert, sobald er fertig ist, `(Ok pfad)` oder `(Err …)`. Gibt es die Datei schon, ist sie ersetzt, ganz oder gar nicht. Den Namen baut man mit der Uhr: `(format "foto-{}.png" (format-time wall-clock "yyyy-MM-dd_HH-mm-ss"))`. Zwei Bilder in derselben Sekunde heißen dann gleich; wer das fürchtet, nimmt eine Nummer dazu.

**P18 Wo Dateien liegen.** Ein Pfad zählt ab dem Ordner des Projekts; was ein Programm schreibt (`CsvLog`, `files`), liegt wie ein `Stored` in dessen Datenordner ([[STORE-10]]), damit es nicht in die Versionsverwaltung gerät. Ein absoluter Pfad und einer mit `..` sind `E-DATEI-02`: Auf dem Rechner im Museum heißt das Laufwerk anders. Große Medien auf einer zweiten Platte hängt man dort in den Ordner. Groß und klein zählen auf jedem System; steht `Fotos/` im Programm und `fotos/` auf der Platte, meldet es `check` auch unter Windows.

## Fragen an die Werkzeuge

**T1 Dateien im Modell.** Es öffnet keine. Ein Beispiel schreibt in sein Drehbuch, was darin steht, als fertigen Wert, wie bei einem Gerät: `;; @ 0 termine [(Termin :um 18:00 :was "Führung")]`, `;; @ 4 termine :gone`. Ohne Zeile fehlt die Datei. Einen Film nennt es mit seinen Maßen, `;; @ 0 film (Video :fps 25 :duration 4.0 :size 2 1)`; sein Bild n ist dann ein Grau vom Wert n, so dass man am Ergebnis sieht, welches Bild es ist. Ein Drehbuch, das einen neuen Satz bekommt, ist eine Änderung am Richter; sie steht im Pull Request unter „For Johannes“.

**T2 JSON und CSV lesen** ist eine Funktion von Text nach Wert. Das Modell bekommt sie in Python, mit Beispielen aus Text und Ergebnis, und die Engine wird dagegen verglichen.

## Folgerungen zum Bestätigen

- **Z1** In das Journal kommen die Uhr je Tick, wenn das Programm sie liest, der Inhalt einer Datendatei bis zur Obergrenze je Eintrag, darüber Länge und Hash, und von Bildern, Filmen und Tönen nur der Hash (8.2). Ein Nachspielen sieht dieselbe Uhrzeit und dieselben Daten, solange die Dateien noch da sind.
- **Z2** `wall-clock`, `file`, `texture`, `audio`, `count`, `duration` und `ended?` über einer Deklaration lesen ([[PURE-49]]); ein Operator, der eines davon ruft, ist nicht mehr umgebungsfrei ([[PURE-21]]).
- **Z3** Ein Nachspielen schreibt weder Protokoll noch Bilder ([[STORE-27]]).
- **Z4** `now` ist die Zeit für Bewegung, `wall-clock` die für den Kalender. Die Uhr der Wand darf springen, auch zurück, wenn der Rechner sie stellt; `now` nie.
- **Z5** `(rising (>= wall-clock.time 18:00))` ist einmal am Tag wahr, im ersten Tick ab 18:00; startet das Programm um 19:00, kommt an diesem Tag nichts, weil `rising` beim ersten Mal nicht feuert (B1 Regel 4). In der Nacht der Zeitumstellung gilt, was auf der Uhr steht: Am 28.03.2027 springt sie von 2:00 auf 3:00, und „ab 2:30“ beginnt um 3:00; am 31.10.2027 gibt es 2:30 zweimal, und `rising` ist zweimal wahr.
- **Z6** Nach einem Neustart beginnt eine Zeit im Film, die das Programm in `main` führt, von vorn, es sei denn, die Island trägt `:resume true` ([[STORE-22]]).
- **Z7** Ein Swap ändert an einem Film nichts, solange Name und Datei bleiben. Ändert sich die Datei, gilt der neue Inhalt an derselben Zeit.

## Neuer Wortlaut

Die Sätze unter den Empfehlungen. Der Bau legt sie als Regeln ab, einen Satz je Regel: Zeitpunkte, Tage und Uhrzeiten nach 74-time, alles andere ins neue Kapitel 87-files, der Ton in `main` nach 86-devices. Was unter einer anderen Antwort anders lautet, steht bei der Frage.

### Film, Bild und Ton

- **N1 (F1)** „`(texture v t)` ist das Bild des Films `v`, das zur Zeit `t` ab seinem Anfang steht, mit `t` als `Duration`.“ Bei 25 Bildern je Sekunde und `t` gleich 0, 1/60, 2/60, 3/60, 4/60 und 5/60 s sind es die Bilder 0, 0, 0, 1, 1 und 2.
- **N2 (F1)** „Ohne `t` gilt die Zeit, die `now` seit dem Beginn der Show zählt.“
- **N3 (F1)** „Vor dem Anfang eines Films gilt sein erstes Bild.“ `(texture film (- t (seconds 2.0)))` steht zwei Sekunden auf dem ersten Bild und läuft dann.
- **N4 (F2)** „Nach dem Ende eines Films gilt sein letztes Bild.“
- **N5 (F1)** „An einem Film oder Ton mit `:loop true` zählt `t` im Kreis.“ Ein Film von 4 s zeigt bei 9 s das Bild von 1 s.
- **N6 (F1)** „`(audio q t)` ist der Ton des Films oder Tons `q` ab der Stelle `t`.“
- **N7 (P9)** „Rückt `t` in einem Tick um höchstens 1 ms anders vor als die Zeit des Ticks, spielt der Ton ohne Unterbrechung weiter.“
- **N8 (P9)** „Rückt `t` nicht vor, ist er still.“
- **N9 (P9)** „Rückt `t` anders vor, spielt er ab der neuen Stelle, mit einer Blende von höchstens einem Block.“
- **N10 (F2)** „Vor dem Anfang und nach dem Ende ist er still.“
- **N11 (F1)** „`(ended? q t)` ist wahr, wenn `t` mindestens die Länge von `q` ist, und mit `:loop true` falsch.“
- **N12 (F1)** „`(duration q)` ist die Länge des Films oder Tons `q` als `Duration`.“
- **N13 (P7)** „In `(texture v :on e)` und `(audio q :on e)` ist `t` die Summe von `tick-dt` seit dem letzten Tick, dem ein Event in `e` zugestellt ist.“
- **N14 (P7)** „Vor dem ersten Event ist der Ton still und das Bild durchsichtig.“
- **N15 (P8)** „In einer Island, die weder im Sample-Takt läuft noch `:block` trägt, hat `(audio q t)` den Typ `Audio`, sonst `Stereo` oder `(Block Stereo n)`.“
- **N16 (P8)** „Ein Wert vom Typ `Audio` lässt sich mit einer Zahl malnehmen und zu einem anderen addieren, und jede andere Rechnung mit ihm ist `E-TYP-09`.“
- **N17 (P8)** „`(silence)` ist ein `Audio`, das still ist.“
- **N18 (P8)** „Ein Gerät der Art `AudioOut` nimmt auch `Audio`, und ein Faktor darin geht vom Wert des vorigen Ticks zu dem dieses Ticks in einer geraden Linie über.“
- **N19 (NE1 Punkt 2)** „Ist ein Bild oder Film nicht da oder noch nicht geladen, liefert `texture` den Wert hinter `:else`, sonst ein durchsichtiges Bild, und `audio` ist still.“
- **N20 (W5)** „Ein `Image` und ein `Video` haben ohne `:size` die Größe ihrer Datei.“
- **N21 (W5)** „Ein `Images` hat ohne `:size` die Bezugsgröße der Island, die es liest.“
- **N22 (W5)** „Hat eine Datei eine andere Größe, passt der Host ihr Bild mit `:fit :contain` ein, mit durchsichtigen Rändern, oder wie `:fit` an der Deklaration sagt.“
- **N23 (P10)** „`(count bs)` ist die Zahl der Bilder im Ordner eines `Images`.“
- **N24 (P10)** „Die Bilder eines Ordners stehen in der Folge ihrer Dateinamen, in der Ziffern hintereinander als eine Zahl zählen.“ `bild1`, `bild2`, `bild10`.
- **N25 (P10)** „`(texture bs i)` ist das Bild am Platz `i`, von 0 an und im Kreis gezählt.“ Bei drei Bildern sind `i` 3 und −3 das erste.
- **N26 (P10)** „An einem leeren Ordner liefert `(texture bs i)`, was N19 für ein Bild sagt, das nicht da ist.“
- **N27 (P11)** „Der Host rechnet die Farben einer Datei in den Raum von `Color` um; nennt sie keinen, sind sie sRGB.“ Ein Texel mit 188 von 255 ist 0.50.

```fuga
(Images bilder :folder "fotos/")
(let [takt  (/ (seconds now) 8.0)
      nr    (floor-int takt)
      phase (* 8.0 (fract takt))]
  (output main (mix (texture bilder nr) (texture bilder (+ nr 1)) (clamp (- phase 7.0) 0.0 1.0))))
```

Bei 20 s ist `nr` 2 und `phase` 4: das dritte Foto. Bei 23,5 s ist `phase` 7.5: das dritte und das vierte je zur Hälfte.

### Daten

- **N28 (W1)** „`(File x :file pfad :type T :else wert)` ist eine Quelle, deren Wert der Inhalt einer Datei ist, gelesen mit `(file x)`.“
- **N29 (W4)** „Fehlt an einem `File` `:type` oder `:else`, meldet der Prüfer `E-FORM-03`.“
- **N30 (NE1 Punkt 2)** „Bis zum ersten gelesenen Inhalt gilt `:else`, danach der letzte, der sich lesen ließ.“ Auch wenn die Datei danach verschwindet.
- **N31 (F5)** „Lässt sich ein Teil einer Datei nicht nach ihrem Typ lesen, gilt ihr ganzer Inhalt nicht, und die Meldung nennt Datei, Zeile und Grund.“
- **N32 (F5)** „Ist der Typ eine Liste von `Result`, wird ein Element, das sich nicht lesen lässt, ein `(Err …)`, und die übrigen gelten.“
- **N33 (P13)** „Der Typ hinter `:type` ist `String`, `Int`, `Float`, `Bool`, `WallTime`, `Date`, `TimeOfDay`, ein Vektor, `Color`, ein Enum ohne Payload oder ein Record, eine Liste, eine `Option`, ein `Result` oder eine `Map` mit `String` als Schlüssel aus solchen Typen; ein anderer ist `E-DATEI-01`.“
- **N34 (P13)** „Ist der Typ `String`, ist der Wert der ganze Text der Datei.“
- **N35 (P13)** „Sonst liest der Host eine Datei mit der Endung `.json` als JSON und eine mit `.csv` als Tabelle; eine andere Endung ist `E-DATEI-01`.“
- **N36 (P13)** „Aus einer Tabelle kommt eine Liste von Records, deren Felder die erste Zeile nennt; ein anderer Typ ist `E-DATEI-01`.“
- **N37 (P13)** „Ein Name in einer Datei meint ein Feld, wenn beide ohne Leerzeichen, `-` und `_` und in Kleinbuchstaben gleich sind.“
- **N38 (P13)** „Namen, zu denen es kein Feld gibt, übergeht der Host.“
- **N39 (P13)** „Fehlt ein Feld, gilt sein `:else` und an einer `Option` `(None)`; hat es keines, lässt sich der Record nicht lesen.“
- **N40 (P13)** „Eine leere Zelle einer Tabelle ist an einer `Option` `(None)`, an einem `String` der leere Text und sonst nicht zu lesen.“
- **N41 (P13)** „Das Trennzeichen einer Tabelle ist das häufigste unter Komma, Semikolon und Tabulator in der ersten Zeile.“
- **N42 (P13)** „Trennt nicht das Komma, darf eine Zahl ein Komma statt des Punkts haben.“
- **N43 (P13)** „Ein Text, der kein gültiges UTF-8 ist, gilt als Windows-1252.“
- **N44 (P15)** „Einen neuen Inhalt nimmt der Host, wenn sich die Datei oder der Ordner eine halbe Sekunde lang nicht geändert hat.“
- **N45 (E18 Regel 9)** „Ein neuer Inhalt kommt an wie eine Nachricht.“
- **N46 (F6)** „In `:show` und `:installation` liest der Host eine Datei oder einen Ordner nur mit `:watch true` neu.“
- **N47 (F6)** „Steht an einem `File` oder `Images` kein `:watch`, gibt `check` den Hinweis `W-HINWEIS-25`.“
- **N48 (P14)** „`(ok? q)` ist an einer Quelle aus einer Datei wahr, solange die Datei da ist und sich ihr Inhalt lesen ließ.“
- **N49 (P14)** „`(ready? q)` ist an ihr wahr, sobald ein Inhalt geladen ist.“
- **N50 (P14)** „`(age q)` ist an ihr die Zeit, seit ihr letzter Inhalt angekommen ist.“
- **N51 (P12)** „Fehlt eine Datei oder kann der Host sie nicht lesen, gibt `check` den Hinweis `W-HINWEIS-24`.“
- **N52 (P18)** „Ein Pfad zählt ab dem Ordner des Projekts; ein absoluter und einer mit `..` ist `E-DATEI-02`.“
- **N53 (P18)** „In einem Pfad zählen Groß- und Kleinbuchstaben auf jedem System.“
- **N54 (W2)** „Nennt `texture`, `audio`, `file`, `ended?`, `duration` oder `count` eine Deklaration, die das nicht liefert, meldet der Prüfer `E-DATEI-03`.“ `(audio bilder)` ist `E-DATEI-03`.

```fuga
(defrecord Termin (um TimeOfDay) (was String) (ort (Option String)))
(File termine :file "termine.csv" :type (List Termin) :else (list Termin) :watch true)
(for-each [t (file termine)] t.was)
```

| Inhalt von `termine.csv` | Wert |
| --- | --- |
| `Um;Was` und `18:00;Führung` | `["Führung"]`, mit `ort` `(None)` |
| `was,raum,um` und `Führung,7,18:00` | `["Führung"]`; `raum` übergangen |
| `Um;Was`, `18:00;Führung`, `19:3o;Konzert` | der vorige Wert, zu Beginn `[]`; `(ok? termine)` falsch |
| `18:00;Führung`, ohne Kopfzeile | ebenso: Die erste Zeile nennt keine Spalte `um` |

### Schreiben

- **N55 (F7)** „`(CsvLog p :file pfad :type R)` nimmt Nachrichten vom Typ `R`, einem Record, und hängt für jede eine Zeile an die Datei.“
- **N56 (F7)** „Hat `R` kein Feld vom Typ `WallTime`, steht in jeder Zeile zuerst eine Spalte `time` mit der Uhr der Wand im sendenden Tick.“
- **N57 (P16)** „Die Felder von `R` sind `Int`, `Float`, `Bool`, `String`, `WallTime`, `Date`, `TimeOfDay` oder ein Enum ohne Payload, dazu eine `Option` davon; ein anderer Typ ist `E-DATEI-01`.“
- **N58 (P16)** „Die erste Zeile der Datei nennt die Felder in ihrer Folge.“
- **N59 (P16)** „Nennt die erste Zeile einer vorhandenen Datei andere Felder, benennt der Host sie um und beginnt eine neue.“
- **N60 (P16)** „Was gesendet ist, steht spätestens nach einer Sekunde in der Datei.“
- **N61 (P17)** „Das Ziel `files` nimmt `(WriteImage pfad bild)` und `(WriteText pfad text)`.“
- **N62 (P17)** „Ist eine Datei geschrieben oder nicht zu schreiben, liefert `(port files results)` ein Event `(Ok pfad)` oder `(Err fehler)`.“
- **N63 (P17)** „Eine Datei, die es schon gibt, ersetzt der Host ganz oder gar nicht.“
- **N64 (P18)** „Was ein Programm schreibt, liegt im Datenordner des Projekts.“

### Uhrzeit und Datum

- **N65 (F4)** „Die Bibliothek hat die Typen `WallTime`, einen Zeitpunkt der Wanduhr in ganzen Mikrosekunden seit dem 1.1.1970, 0 Uhr UTC, `Date`, einen Tag des Kalenders, und `TimeOfDay`, eine Uhrzeit in ganzen Mikrosekunden seit 0 Uhr.“
- **N66 (W7)** „`wall-clock` ist der `WallTime`, den die Uhr des Rechners zu Beginn des Ticks zeigt.“
- **N67 (P1, W6)** „`t.date` und `t.time` sind der Tag und die Uhrzeit eines `WallTime` in der Zeitzone des Rechners.“
- **N68 (P1)** „Ein `Date` hat die Felder `year`, `month` und `day` vom Typ `Int` und `weekday` vom Typ `Weekday`, eine `TimeOfDay` die Felder `hour`, `minute` und `second` vom Typ `Int`.“
- **N69 (F3)** „`hh:mm` und `hh:mm:ss` sind eine `TimeOfDay` und `jjjj-mm-tt` ein `Date`, wenn es sie gibt.“ `24:00` und `2026-02-30` gibt es nicht; sie sind `E-BLATT-01`.
- **N70 (P3)** „Zwei `WallTime` voneinander abgezogen ergeben eine `Duration`, ein `WallTime` und eine `Duration` mit `+` oder `-` einen `WallTime`, auf die nächste Mikrosekunde gerundet.“
- **N71 (P3)** „Liegt eine solche `Duration` außerhalb ihres Bereichs, ist sie die nähere Grenze, mit einer Warnung zur Laufzeit.“
- **N72 (P3)** „`WallTime`, `Date` und `TimeOfDay` haben `Eq`, `Ord` und `Hash`.“
- **N73 (P3)** „`(time-between? c a b)` ist wahr, wenn `c` nicht vor `a` und vor `b` liegt, und wenn `b` vor `a` liegt, auch über 0 Uhr hinweg.“
- **N74 (P3)** „`(days-between a b)` ist die Zahl der Tage vom `Date` `a` bis zum `Date` `b`, negativ, wenn `b` davor liegt.“
- **N75 (P2)** „Wo der Host einen `WallTime` liest, zählt eine Zahl ab 1970, UTC: mit einem Betrag unter 100 000 000 000 in Sekunden, sonst in Millisekunden.“
- **N76 (P2, P5)** „Welche Texte der Host als `WallTime`, `Date` und `TimeOfDay` liest, sagt die Tabelle unten, und `parse-wall-time`, `parse-date` und `parse-time` geben für sie `(Some x)` und für jeden anderen `(None)`.“
- **N77 (P4)** „`(format-time x muster)` ersetzt in `muster` die Buchstaben der Tabelle unten durch die Teile von `x`; ein anderer Buchstabe, einer, dessen Teil `x` nicht hat, und ein `muster`, das kein String im Text ist, sind `E-FORM-03`.“
- **N78 (P4)** „`EEEE` und `MMMM` brauchen `:lang` mit einem Kürzel im Text und sind sonst `E-FORM-03`.“

| Typ | Texte |
| --- | --- |
| `WallTime` | `2026-12-22T19:47:21`, auch ohne Sekunden, mit Bruchteilen, mit Leerzeichen statt `T`, dahinter `Z`, `+01:00` oder nichts; dazu die Zahl als Text |
| `Date` | `2026-12-24`, `24.12.2026` |
| `TimeOfDay` | `18:30`, `8:30`, `18:30:05` |

| Muster | steht für | an |
| --- | --- | --- |
| `yyyy`, `MM`, `M`, `dd`, `d` | Jahr, Monat und Tag, mit oder ohne führende Null | `WallTime`, `Date` |
| `EEEE`, `MMMM` | Wochentag und Monat als Wort | `WallTime`, `Date` |
| `HH`, `H`, `mm`, `ss` | Stunde von 0 bis 23, Minute, Sekunde | `WallTime`, `TimeOfDay` |

```fuga
[(time-between? wall-clock.time 18:30 01:00) (time-between? wall-clock.time 10:00 18:00)]
;; @ 0 wall-clock 2026-12-22T18:29:59.990+01:00
```

[F F] in Tick 0, [W F] ab Tick 1: Der liegt bei 18:30:00,007. Am Tag um 12:00 wäre es [F W].

```fuga
(match wall-clock.date.weekday
  ((Monday) "geschlossen")
  (_ (if (time-between? wall-clock.time 10:00 18:00) "offen" "geschlossen")))
```

Dienstag, 22.12.2026, 19:47 Uhr: „geschlossen“; am selben Tag um 17:59 Uhr „offen“.

### Codes

| Code | Wann | Reparatur |
| --- | --- | --- |
| `E-DATEI-01` | ein Typ oder eine Endung, die keine Datei hergibt (N33, N35, N36, N57) | Typ oder Endung ändern; die Meldung nennt, was geht |
| `E-DATEI-02` | ein absoluter Pfad oder einer mit `..` (N52) | den Pfad ab dem Projekt schreiben |
| `E-DATEI-03` | gelesen wird, was die Deklaration nicht liefert (N54) | die Meldung nennt, was sie liefert |
| `W-HINWEIS-24` | eine Datei fehlt oder ist nicht zu lesen (N51) | die Datei hinlegen, oder so lassen |
| `W-HINWEIS-25` | `File` oder `Images` ohne `:watch` (N47) | `:watch true` oder `:watch false` schreiben |

Eine Angabe, die eine Art nicht kennt, ist `E-GERAET-01`, und eine Deklaration ohne `:file` oder `:folder` ist nicht eingerichtet, `W-HINWEIS-23`, beides wie bei Geräten (N57 und N58 in Teil 1).

| Art | Angaben | liefert |
| --- | --- | --- |
| `Image` | `:file`, `:size`, `:fit`, `:watch`, `:preload` | `(texture x)` |
| `Images` | `:folder`, `:size`, `:fit`, `:watch` | `(texture x i)`, `(count x)` |
| `Video` | `:file`, `:loop` (sonst falsch), `:size`, `:fit`, `:watch`, `:preload` | `(texture x t)`, `(audio x t)`, `(ended? x t)`, `(duration x)` |
| `Sound` | `:file`, `:loop` (sonst falsch), `:watch`, `:preload` | `(audio x t)`, `(ended? x t)`, `(duration x)` |
| `File` | `:file`, `:type`, `:else`, `:watch` | `(file x)` |
| `CsvLog` | `:file`, `:type`, `:separator` (sonst `","`) | nimmt `R` |

## Was das aus den Programmen macht

| Programm | was sich ändert | was danach noch fehlt |
| --- | --- | --- |
| `i02-diashow` | die Schleife oben: `floor-int` und `fract`, kein `count` und kein `mod` | nichts |
| `i03-sensor` | das Programm unter F1 | nichts; `Serial` und `AudioOut` bringt Teil 1 |
| `i04-uhr` | `:else (list Termin)`, `(um TimeOfDay)`, und `(first (filter (file termine) (fn [t] (> t.um wall-clock.time))))` nimmt den nächsten Termin statt des ersten | `Font`, `layout`, `draw-text` |
| `i08-exponat` | siehe unten: „heute“ beginnt um Mitternacht von vorn, was heute im Programm fehlt | nichts |
| `g09-csv` | `File` mit `:type (List Zeile)`, die Datei bekommt eine Kopfzeile; drei Zeilen Zerlegen fallen weg | nichts |
| SZ-07 | `(Sound musik :file "finale.wav")`, `(audio musik l.t)`, `(ended? musik l.t)`; die Island `klang` fällt weg | `:fallback`, `text` |
| SZ-08 | nichts | nichts aus diesem Paket |
| SZ-05, SZ-11, 10, 29 | `Media` heißt `Video` oder `Sound` | `Timeline` und `Clip` |
| 19 | `(texture film :else (testbild "Film fehlt"))` statt `try` | `WebSocket` |
| 35 | `(format-time wall-clock "yyyy-MM-dd_HH-mm-ss")`; das Sichern der Striche ist ein `Save` | nichts |
| 37 | `(texture finale :else (fill …))` statt `(if (ready? finale) …)` | `Budget` |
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
- [[STORE-10]] und [[STORE-09]] bleiben.
- Aus Teil 1: N8 und N9 lassen an `OscIn` und `Serial` auch `WallTime`, `Date` und `TimeOfDay` zu; N76 lässt `Audio` an `AudioOut` zu; N49 bekommt seine anderen Quellen.
- Im Paket Text und Daten bekommen `WallTime`, `Date` und `TimeOfDay` einen Text (dort N11 und N12), und `count`, dort über Listen, zählt auch die Bilder eines Ordners.

## Belege

Gerechnet am 22.12.2026. Den Automaten unter F1 hat das Modell gerechnet (`python model/spec.py run` auf `main` bei 83a459c, zehn Ticks je Sekunde, `time-true` von Hand nach N20 des Pakets „Operatoren mit Zustand“): Die Stelle im Film ist 0 bei 0:10, 45,0 s bei 0:55, 70,0 s bei 1:20 und 100,0 s bei 1:50, einen Tick danach ist es schwarz, und bei 5:00 ist sie wieder 0.

Alle anderen Ergebnisse sind von Hand gerechnet.
