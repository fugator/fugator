# Timecode: Fragen zum Entscheiden

Paket Timecode, [Issue #1304](https://github.com/fugator/fugator/issues/1304). Stand vor der ersten Karte: 30.12.2026, geprüft auf `main` a811c2b63. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Das Paket sagt, wie eine Show einem Timecode folgt, den der Ton schickt. Dazu kommen eine Art von Gerät, `Timecode`, und ein Operator, `position`:

   ```fuga
   (Timecode tc :source :ltc)
   (texture stueck.bild (position tc))
   ```

   `(position tc)` ist die Stelle im Stück, die der Timecode nennt. Damit liest man eine `Timeline`, einen Film oder einen Ton, wie heute mit `playhead`.
2. LTC (Timecode als Tonsignal) und MIDI-Timecode unterscheiden sich nur in einem Wort, `:source :ltc` oder `:source :mtc`. Alles andere gilt für beide.
3. Drei Punkte bekommen eine Karte: was die Show tut, wenn kein Timecode mehr kommt (K1), was sie tut, wenn er woanders weitergeht (K2), und was zu sehen ist, bevor der erste kommt (K3). Überall empfehle ich A.
4. Ohne Karte entscheidet dein Merge zwei Wurzeln, 13 kleine Fragen und sechs Folgerungen. 25 Sätze kommen neu dazu.
5. `10-video`, `29-springen` und `SZ-05` halten danach nicht mehr am Timecode. Was sie sonst noch aufhält, steht unter „Belege“.

## Worum es geht

**Umfang.** Eine Art aus der Liste, die das Paket „Geräte und Ausgänge“ auf später geschoben hat: „Tracker, NDI und Spout, Timecode, HTTP, WebSocket, Webseite, Laser, Motoren | spätere Pakete. Sie bringen neue Arten nach denselben Sätzen, keine neue Form“ (`packages/geraete-und-ausgaenge.md`, Grenze). Auch das Paket zur Timeline nennt „ein Gerät für Timecode“ als offen (`packages/timeline-und-zustaende.md`, „Nicht in diesem Paket“).

**Grenze.**

| Was | Wohin |
| --- | --- |
| Was eine Simulation nach einem Sprung tut (`on-seek`), etwa Funken, die nach dem Sprung aussehen sollen, als liefen sie schon länger | eine eigene Frage, seit Langem offen (NI, N29.1). Bis dahin laufen sie einfach weiter |
| MIDI-Clock, Takte und Schläge, Ableton Link | ein eigenes Paket; `ClockReading` steht dem nicht im Weg |
| Timecode senden | kommt, wenn eine Show ihn braucht |
| NDI | ein eigenes Paket |
| Mit welchem Code die Engine das Signal liest | Issues für die Engine. Ein Probebau ohne fremde Crate liest beide Arten (siehe „Belege“) |

**Womit ich gerechnet habe.** Mit einem Probebau in einer Kopie des Modells: die Art `Timecode`, der Record nach N2 und der Operator nach N5 bis N8. Die Ergebnisse unter A sind vom Modell gerechnet, die unter B und C von Hand, ebenso alles, was der Host tut, bevor er liefert. `main` rechnet mit 60 Hz. Im Drehbuch heißt `;; @ k`: nach k/120 Sekunden; `main` sieht es im ersten Tick danach, bei k = 2 in Tick 2 ([[ISLAND-03]], [[SRC-06]]).

**So liest du es.** Eine Karte bekommt, was man beim Schreiben oder auf der Bühne spürt (ADR-0079). Alles andere steht hier mit Empfehlung und Grund, und dein Merge entscheidet es.

**Zusagen.** Was der Timecode liefert, ist ein Eingang des Ticks wie bei jedem Gerät ([[ISLAND-35]]) und steht im Journal; `position` rechnet nur daraus und aus der Zeit des Ticks. Ein Replay gibt darum dieselben Stellen, ohne dass ein Timecode läuft ([[ZS-10]]). Zugestellt wird wie bisher ([[ZS-19]], [[ZS-25]]).

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Karte | Programm von der Bühne | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| F1 Es kommt kein Timecode mehr | **K1** | `SZ-05`, `10-video` | A: Film, Licht und Ton laufen zwei Sekunden weiter und bleiben dann stehen. B: Sie laufen weiter, bis wieder Timecode kommt. C: Sie bleiben sofort stehen | keiner; [[DEVICE-40]] gilt unter jeder Antwort |
| F2 Der Timecode geht woanders weiter | **K2** | `SZ-05`, `29-springen` | A: Die Show ist sofort dort. B: Bis zwei Sekunden Abstand holt sie ein, 5 % schneller oder langsamer | keiner |
| F3 Es kam noch kein Timecode | **K3** | `10-video` | A: Die Wand ist schwarz. B: Sie zeigt schon das erste Bild des Intros | keiner |
| W1, W2 | keine | | Wurzeln, die auf der Bühne niemand merkt | jeweils genannt |
| P1 bis P13, Z1 bis Z6 | keine | | kleine Fragen und Folgerungen | |

Ein Zweifel steht dabei: `:fps`, `:input`, `:on-loss` und `:then` stehen heute in drei Programmen des Korpus und sind nach P1, P2 und P12 Fehler. Nach dem Buchstaben von ADR-0079 wäre das eine Karte wert. Ich habe keine daraus gemacht, denn auf der Bühne ändert sich nichts, und beim Schreiben fällt nur etwas weg. Sag es, wenn du eine willst.

## Fragen mit Karte

### F1 Es kommt kein Timecode mehr (K1)

**Warum es offen ist.** Drückt der Ton auf Stopp, hört der Timecode auf. Rutscht das Kabel heraus, hört er genauso auf: LTC ist dann still, und bei MIDI-Timecode kommen keine Nachrichten mehr. Fugator kann beides nicht unterscheiden und braucht eine Antwort für beides.

**Antworten.**

- **A (Empfehlung) Kurz weiterlaufen, dann stehen bleiben.** Die Show läuft zwei Sekunden weiter, als käme der Timecode noch. Kommt bis dahin keiner, bleibt alles stehen: Der Film zeigt sein letztes Bild, der Ton ist still ([[FILE-10]]), das Licht hält. Wie lange, steht am Gerät: `:freewheel 5`.
- **B Weiterlaufen, bis wieder Timecode kommt.** Wer stehen bleiben will, schreibt `:freewheel 2` dazu.
- **C Sofort stehen bleiben.** Wer einen Wackler überbrücken will, schreibt `:freewheel 2` dazu.

**Am Programm der Bühne.** `SZ-05`, das Theaterstück auf Timecode, mit `(Timecode tc :source :ltc)`:

| | A | B | C |
| --- | --- | --- | --- |
| Das Kabel wackelt für eine halbe Sekunde | nichts zu sehen | nichts zu sehen | Bild und Ton stocken eine halbe Sekunde und springen dann ein Stück vor |
| In der Vorstellung ist das Kabel bei 1:00 ab, um 1:20 steckt es wieder | läuft bis 1:02, steht, springt auf 1:20 | läuft durch, nichts zu sehen | steht ab 1:00, springt auf 1:20 |
| In der Probe drückt der Ton bei 1:00 auf Stopp | läuft bis 1:02 und steht | Film und Licht laufen ohne den Ton weiter, bis das Stück aus ist | steht bei 1:00 |
| Eine Marke bei 1:10 löst einen Lichtwechsel aus, das Kabel ist von 1:00 bis 1:20 ab | der Lichtwechsel fällt aus | er kommt | er fällt aus |
| Der Ton stoppt bei 1:00 und fährt dort wieder los, eine Marke steht bei 1:01 | sie zündet zweimal | sie zündet zweimal | sie zündet einmal |

Dasselbe klein gerechnet, mit einer Stelle in Bildern zu 1/60 s. Der Timecode nennt bei k = 2 zehn Sekunden und danach nichts mehr; statt zwei Sekunden läuft es hier 0,05 s weiter, also drei Ticks:

```fuga
(Timecode tc :source :ltc :freewheel 0.05)
(round-int (* 60.0 (seconds (position tc))))
;; @ 2 tc clock (ClockReading :at (seconds 10) :speed 1.0)
```

In den Ticks 0 und 1 kam noch nichts (K3); danach:

| | Ticks 2 bis 7 |
| --- | --- |
| A | `601` `602` `603` `603` `603` `603` |
| B, ohne `:freewheel` | `601` `602` `603` `604` `605` `606` |
| C, ohne `:freewheel`, bei 25 Bildern | `601` `602` `602` `602` `602` `602` |

**Grund für A.** Ein Wackler ist kurz, ein Stopp ist lang; zwei Sekunden trennen beides gut. So machen es auch andere: QLab bietet dafür 0 bis 2 Sekunden an.

**Gegenposition.** Für eine Vorstellung, die nie anhält, ist B sicherer: Bricht der Timecode weg, merkt es niemand im Saal, und kein Lichtwechsel fällt aus. Nutzer von Resolume beklagen genau das andere, dort bleibt das Bild stehen. Unter A schreibt man für so eine Show eine große Zahl, `:freewheel 3600`. Lichtwechsel, die auch nach einem Ausfall stimmen müssen, gehören unter A und C in eine Spur statt an eine Marke (Z1). C steht genau dort, wo der Ton gestoppt hat; dafür sieht man jeden Wackler. Ganz ohne Spanne geht es auch dort nicht, denn zwischen zwei Bildern des Timecodes muss die Stelle weiterlaufen, sonst ruckelt alles.

**Sätze:** N5 und N7. Unter B fällt N7 weg, und in N5 steht „und trägt es `:freewheel`, höchstens so viel, wie es an Sekunden nennt“. Unter C lautet N7 „Ohne `:freewheel` ist es die Dauer eines Bilds des Timecodes“.

### F2 Der Timecode geht woanders weiter (K2)

**Warum es offen ist.** In der Probe geht die Regie von 2:10 zurück auf 0:30. Oder der Timecode war drei Sekunden weg, die Show steht seit einer Sekunde und ist nun etwas hinterher. In beiden Fällen nennt der Timecode eine andere Stelle als die, an der die Show ist.

**Antworten.**

- **A (Empfehlung) Sofort hin.** Sobald der Sprung erkannt ist, nach 0,1 bis 0,2 Sekunden, ist die Show dort, wo der Timecode ist.
- **B Kleine Abstände einholen.** Bis zwei Sekunden Abstand läuft die Show 5 % schneller oder langsamer, bis sie wieder stimmt. Ist der Timecode weiter weg, springt sie wie unter A.

**Am Programm der Bühne.** Wieder `SZ-05`:

| | A | B |
| --- | --- | --- |
| Von 2:10 zurück auf 0:30 | nach 0,1 bis 0,2 s bei 0:30 | ebenso |
| Der Timecode war drei Sekunden weg | ein Schnitt um eine Sekunde nach vorn, dann stimmt alles | kein Schnitt, aber 20 Sekunden lang passt das Bild nicht zur Musik |
| Eine Marke liegt in dieser Sekunde | sie zündet nicht | sie zündet |
| Ton aus Fugator | springt einmal, mit einer sehr kurzen Blende ([[FILE-09]]) | läuft in seinem Takt und springt in den 20 Sekunden etwa 25-mal, jedes Mal um 40 ms ([[FILE-08]]) |

Klein gerechnet: Der Timecode steht kurz vor 2:10 und geht dann auf 0:30.

```fuga
(Timecode tc :source :ltc)
(Timeline stueck
  (Track teil (Key 0:00 1) (Key 0:30 2) (Key 2:10 3))
  (Marker sturm 2:10))
(let [k (position tc)]
  [(track stueck.teil k) (if (passed? stueck.sturm k) 1 0)])
;; @ 2 tc clock (ClockReading :at (seconds 129.96) :speed 1.0)
;; @ 14 tc clock (ClockReading :at (seconds 30) :speed 1.0)
```

Unter A und B: `[1|0]` `[1|0]` `[2|0]` `[2|0]` `[3|1]` `[3|0]` `[3|0]` `[3|0]` `[2|0]`. Die Marke bei 2:10 zündet einmal und beim Sprung zurück nicht ([[LINE-27]]).

Und wo die Antworten sich unterscheiden, in Bildern zu 1/60 s: Die Show steht bei 10,0 s, und der Timecode kommt bei k = 8 eine Zehntelsekunde weiter vorn wieder. Eine Marke liegt bei 10,05 s.

```fuga
(Timecode tc :source :ltc :freewheel 0)
(Timeline stueck (Marker blitz 0:10.05))
(let [k (position tc)]
  [(round-int (* 60.0 (seconds k))) (if (passed? stueck.blitz k) 1 0)])
;; @ 2 tc clock (ClockReading :at (seconds 10) :speed 0.0)
;; @ 8 tc clock (ClockReading :at (seconds 10.1) :speed 0.0)
```

A: `600` in Tick 2 bis 4, dann `606`, und die Marke zündet nie. Unter B ginge es von `600` aus mit 5 % mehr Tempo hinterher, und die Marke zündet, wenn die Show über 10,05 s läuft.

**Grund für A.** Wer mit Timecode arbeitet, will, dass Bild und Ton zusammenpassen. Ein kurzer Schnitt stört weniger als 20 Sekunden daneben.

**Gegenposition.** Bei einer ruhigen Projektion ohne Musik sieht man unter A einen Schnitt, unter B nichts. Wer das will, kann es selbst weich machen, indem das Programm zwischen den Bildern überblendet.

**Sätze:** N18 und N19. Unter B steht dort „zwei Sekunden“ statt „zwei Bilder“, und ein weiterer Satz begrenzt den Ausgleich auf 5 %.

### F3 Es kam noch kein Timecode (K3)

**Warum es offen ist.** Das Programm läuft, das Publikum kommt herein, der Ton hat noch nicht auf Start gedrückt. `(position tc)` muss trotzdem etwas sagen. Dasselbe gilt für einen Moment nach einem Neustart.

**Antworten.**

- **A (Empfehlung) Die Show steht vor ihrem Anfang.** Kein Film und kein Ton der Timeline gilt schon, die Wand ist schwarz.
- **B Die Show steht am Anfang, bei 0:00.** Das erste Bild ist schon zu sehen und wartet.

**Am Programm der Bühne.** `10-video` beginnt mit `(Clip intro 0:00)`:

| | A | B |
| --- | --- | --- |
| Beim Einlass | schwarz | das erste Bild des Intros steht |
| Der Rechner startet mitten im Stück neu | schwarz, bis nach 0,1 bis 0,2 s der Timecode gelesen ist | kurz das erste Bild des Intros |
| Eine Marke bei 0:00 | zündet nicht von selbst | zündet, sobald das Programm läuft, lange vor dem Start |
| Der Timecode beginnt bei 10:00:00:00, das Programm zieht zehn Stunden ab | schwarz | schwarz |

Klein gerechnet, ob ein `Clip` ab 0:00 schon gilt und ob die Marke zündet; Timecode kommt bei k = 2:

```fuga
(Timecode tc :source :ltc)
(Timeline stueck (Marker los 0:00))
(let [k (position tc)]
  [(if (< k (seconds 0)) 0 1) (if (passed? stueck.los k) 1 0)])
;; @ 2 tc clock (ClockReading :at (seconds 0.2) :speed 1.0)
```

A: `[0|0]` `[0|0]` `[1|0]` `[1|0]`. B: `[1|1]` `[1|0]` `[1|0]` `[1|0]`.

**Grund für A.** Niemand soll das Stück sehen, bevor es beginnt. Wer beim Einlass etwas zeigen will, fragt `(ready? tc)` und zeigt es.

**Gegenposition.** In der Probe sieht man unter B sofort, dass alles da ist, auch ohne Ton. Unter A ist eine schwarze Wand auch dann schwarz, wenn etwas kaputt ist. Und wer einen Film ohne Timeline liest, `(texture film (position tc))`, sieht unter beiden Antworten das erste Bild ([[FILE-03]]).

**Sätze:** N8. Unter B steht dort `(seconds 0)`. Damit auch abgezogene Stunden nichts ändern, liegt „vor dem Anfang“ unter A 24 Stunden vor null.

## Wurzeln und Konflikte ohne Karte

**W1 `Timecode` ist ein Gerät wie die anderen, und `position` liest es.** Drei Programme im Korpus schreiben `(Timecode tc :source :ltc …)` und `(position tc)`. Empfehlung: So bleibt es. `position` fragt nach dem Gerät mit diesem Namen, wie `age` ([[DEVICE-47]]). Eine neue Form ist es nicht, nur ein neuer Operator. Mit einer `Timeline` ist nichts weiter zu verbinden: Sie wird an einer Stelle gelesen, und woher die kommt, ist ihr gleich ([[LINE-09]]). Wer den Timecode am Pult übersteuern will, schreibt `(if (control von-hand) lauf (position tc))`. Sätze N1, N5, N9 und N10.

**W2 Die Stelle rechnet das Programm, das Gerät sagt nur den letzten Stand.** Ein Timecode nennt 24 bis 30 Stellen je Sekunde, ein Bild braucht 60 oder mehr. Empfehlung: Zu jedem Bild des Timecodes liefert das Gerät ein `ClockReading`, eine Stelle und wie schnell sie gerade läuft, und `position` rechnet daraus die Stelle für genau diesen Tick. Verworfen: Das Gerät liefert die Stelle 120-mal je Sekunde als Zahl, wie `level` ([[DEVICE-19]]). Bei einem Schirm mit 144 Hz käme dann manchmal zweimal dieselbe Stelle, und der Ton würde in diesem Tick stumm, weil er wartet, wenn die Zeit steht ([[FILE-10]]). Sätze N1 bis N6.

## Kleine Fragen

**P1 Woher das Signal kommt.** Empfehlung: `:source` nennt die Art und fehlt nie, `:device` das Gerät wie überall, und `:channel` den Kanal der Tonkarte, ohne Angabe den ersten. LTC liegt oft auf dem rechten Kanal neben der Musik, also `:channel 2`. Ohne `:device` hört `:ltc` auf den Standardeingang und `:mtc` auf das MIDI-Gerät, das zuerst Timecode sendet; schweigt es zwei Sekunden, darf ein anderes übernehmen. So streiten nie zwei um die Show. Bei `:mtc` gibt es keinen `:channel`. Verworfen: `:input line-in` wie in `10-video`, der Verweis auf ein `AudioIn`; dieses kennt nur einen oder zwei Kanäle ([[DEVICE-22]]), und jedes andere Gerät nennt seine Quelle selbst. Sätze N11 bis N14; die Angaben stehen in der Tabelle der Arten.

**P2 Bilder je Sekunde muss man nicht angeben.** Empfehlung: `:fps` gibt es nicht. MIDI-Timecode sagt es selbst, und bei LTC misst es das Gerät, spätestens nach einer Sekunde sicher. Erkannt werden 24, 25 und 30 und die Fassungen 23,976 und 29,97. Verworfen: `:fps 25` wie im Korpus. Es wäre nur eine Gelegenheit, sich zu irren.

**P3 Welche Zeit ein Timecode nennt.** Empfehlung: Stunden, Minuten und Sekunden, wie sie dastehen, und das Bild als Bruchteil. `01:02:03:04` ist bei 25 Bildern 3723,16 s. Bei Drop-Frame (29,97 Bilder, das amerikanische Fernsehen) fehlen einzelne Nummern; dort zählen die Bilder, damit die Stelle nicht jede Minute hüpft. Sie weicht dann um höchstens zwei Bilder von dem ab, was dasteht. Sätze N15 und N16.

**P4 Der Timecode beginnt selten bei null.** Oft beginnt er bei 10:00:00:00, oder jedes Lied hat seine eigene Stunde. Empfehlung: Man zieht es ab, `(- (position tc) (seconds 36000))`. Eine Angabe am Gerät braucht es nicht, sie würde bei mehreren Liedern auch nicht reichen. Vor dem Anfang ist die Stelle dann negativ, und kein `Clip` gilt ([[LINE-15]]). Bei Drop-Frame liegt `10:00:00;00` 0,036 s vor zehn Stunden, das Stück beginnt dort also ein Bild später.

**P5 Was `(port tc clock)` sagt, bevor etwas kommt.** Empfehlung: denselben Stand, aus dem `position` rechnet, also die Stelle aus K3 mit `speed` 0.0. Ein `:init` am Leser braucht es nicht, wie bei `bodies` ([[TRACK-10]]). Satz N8.

**P6 Woran man merkt, dass er fehlt.** Empfehlung: wie bei jedem Gerät. `(ok? tc)` sagt, ob der Eingang da ist, und mit `:timeout 0.5` auch, ob in der letzten halben Sekunde Timecode kam ([[DEVICE-45]]). Das ist unabhängig von `:freewheel`: Die Show kann noch weiterlaufen, während `ok?` schon falsch ist, etwa für eine Warnung am Pult.

**P7 Kleine Ungenauigkeiten sieht man nicht.** Zwei Uhren laufen nie genau gleich. Empfehlung: Ist die Stelle höchstens zwei Bilder des Timecodes daneben, gleicht das Gerät es über die Geschwindigkeit aus. Dabei geht die Stelle nie zurück, solange der Timecode vorwärts läuft; sonst könnte eine Marke zweimal zünden ([[LINE-26]]). In einer Island im Sample-Takt kommt jeder Stand einen Block später an ([[ISLAND-32]]); dort kann die Stelle um Bruchteile einer Millisekunde zurückgehen. Sätze N17 und N18.

**P8 Ein falsch gelesenes Bild ist kein Sprung.** Empfehlung: Ein Sprung zählt erst, wenn das nächste Bild ihn bestätigt. Das verhindert, dass ein Knacken in der Leitung die Show wirft. Mit dem Lesen zusammen dauert ein Sprung dadurch bei LTC etwa 0,1 s und bei MIDI-Timecode etwa 0,2 s. Aus demselben Grund zählt auch das allererste Bild erst mit dem zweiten. Sätze N20 und N21.

**P9 Der Timecode steht, sendet aber weiter.** Manche Geräte wiederholen bei Pause dasselbe Bild. Empfehlung: Dann steht die Stelle, wo sie ist, ohne die zwei Sekunden aus K1. Rückwärts geht auch: `speed` ist dann negativ. Satz N22.

**P10 `:freewheel 0` und Unsinn.** Empfehlung: Jede Zahl ab 0 geht; eine negative ist `E-GERAET-02`. Eine andere Art als `:ltc` und `:mtc` ist es auch, ebenso ein Kanal, der keine ganze Zahl ab 1 ist. Sätze N11, N12 und N14.

**P11 Wie genau gerechnet wird.** Empfehlung: `at` ist genau, das Produkt aus `speed` und der Zeit wird einmal auf die nächste Einheit der Show-Zeit gerundet, bei Gleichstand auf die gerade, wie jede Zeit aus einer `Float` ([[TIME-11]]). Satz N6.

**P12 `:on-loss` und `:then` gibt es nicht.** Der Korpus schreibt `:on-loss :freewheel :then :pause`. Empfehlung: Beides sagt schon `:freewheel` mit seiner Zahl. Was außerdem geschehen soll, sagt das Programm mit `ok?` (P6).

**P13 Langes Weiterlaufen, und die Regie fährt an eine Stelle.** Bleiben drei Bilder aus, liefert das Gerät noch einen Stand ohne den Ausgleich aus P7; sonst liefe die Show in einer langen Pause langsam davon. Im Probebau ist sie so nach 20 Sekunden ohne Signal höchstens 24 ms daneben. MIDI-Timecode kennt außerdem eine Nachricht, die eine ganze Zeit auf einmal nennt; Geräte senden sie, wenn jemand bei stehendem Band an eine Stelle fährt. Empfehlung: Die Show geht sofort dorthin und steht. Sätze N23 bis N25.

## Folgerungen zum Bestätigen

- **Z1** Marken zünden, wenn der Timecode über sie läuft. Springt er über eine hinweg, zündet sie nicht ([[LINE-27]]). Was auch nach einem Sprung gelten soll, etwa die Lichtstimmung, gehört in eine Spur.
- **Z2** Nach einem Neustart des Rechners ist die Show an der richtigen Stelle, sobald der Timecode wieder gelesen ist; bis dahin gilt, was K3 sagt ([[DEVICE-56]]). Im Probebau dauert das bei LTC rund 0,1 s und bei MIDI-Timecode rund 0,2 s.
- **Z3** Verschwindet das Gerät, gilt dasselbe wie bei einem Ausfall: Der letzte Stand bleibt ([[DEVICE-40]]), und `:freewheel` zählt.
- **Z4** Um Mitternacht springt ein Timecode von 23:59:59 auf 0, und die Show springt mit.
- **Z5** Ändert ein Swap `:source`, `:device`, `:channel` oder `:freewheel`, öffnet der Host das Gerät neu ([[DEVICE-54]]), und der letzte Stand bleibt, bis wieder einer kommt. Wird `:freewheel` größer, nachdem die Show stehen geblieben ist, läuft sie nicht nach, sondern springt vor, denn die Zeit ist inzwischen vergangen. `:freewheel 2` auszuschreiben ändert nichts.
- **Z6** Ein Programm, das selbst `position` oder `ClockReading` definiert, behält seine Definition, wie bei `TouchPoint` ([[DEVICE-39]]).

## Neuer Wortlaut

Der Bau legt die Sätze als Regeln `TC-01` bis `TC-25` in [[86-devices]] ab, einen Satz je Regel. Was der Host tut, bevor er liefert (N2 und N15 bis N25), zeigt eine Funktion des Modells in einer Sitzung, wie bei den anderen Geräten.

- **N1 (W1)** „Ein Gerät der Art `Timecode` hat einen Ausgang `clock` vom Typ `ClockReading`.“
- **N2 (W2)** „Zu jedem Bild des Timecodes, das zählt, liefert ein `Timecode` ein `ClockReading`.“
- **N3 (W2)** „Das Modul `input` der Bibliothek hat den Record `ClockReading` mit den Feldern `at Duration` und `speed Float`.“
- **N4 (W2)** „`at` ist die Stelle zu der Zeit, zu der das Gerät liefert, und `speed` sagt, um wie viele Sekunden sie in einer Sekunde der Show weitergeht.“
- **N5 (F1, W2)** „`(position g)` ist das `at` des letzten `ClockReading` von `g`, das in diesem oder einem früheren Tick zugestellt ist, und dazu `speed` mal die Zeit von seiner Sendezeit bis zur Zeit des Ticks, von ihr höchstens so viel, wie `:freewheel` an Sekunden nennt.“
- **N6 (P11)** „Was zu `at` dazukommt, ist auf die nächste ganze Zahl von Einheiten gerundet, bei Gleichstand auf die gerade.“
- **N7 (F1)** „Ohne `:freewheel` sind es 2 Sekunden.“
- **N8 (F3, P5)** „Vor der ersten Nachricht ist `clock` `(ClockReading :at (seconds -86400) :speed 0.0)`.“
- **N9 (W1)** „`position` liest.“
- **N10 (W1)** „Nennt `position` keinen `Timecode`, meldet der Prüfer `E-GERAET-03`.“
- **N11 (P1, P10)** „Hinter `:source` eines `Timecode` steht `:ltc` für ein Tonsignal oder `:mtc` für MIDI; sonst meldet der Prüfer `E-GERAET-02`.“
- **N12 (P1, P10)** „`:channel` eines `Timecode` ist die Nummer des Kanals am Toneingang, eine ganze Zahl ab 1; sonst meldet der Prüfer `E-GERAET-02`.“
- **N13 (P1)** „`:channel` neben `:source :mtc` meldet der Prüfer mit `E-GERAET-01`.“
- **N14 (P10)** „Eine negative Zahl hinter `:freewheel` meldet der Prüfer mit `E-GERAET-02`.“
- **N15 (P3)** „Ein Timecode nennt die Zeit aus seinen Stunden, Minuten und Sekunden und der Nummer seines Bilds, geteilt durch die 24, 25 oder 30 Nummern einer Sekunde.“
- **N16 (P3)** „Ein Timecode mit Drop-Frame nennt die Zahl seiner Bilder seit null mal 1001/30000 Sekunden.“
- **N17 (P7)** „Solange der Timecode vorwärts läuft und nicht springt, geht `position` in einer Island außerhalb des Sample-Takts nicht zurück, sobald das Gerät weiß, wie viele Bilder eine Sekunde hat.“
- **N18 (F2, P7)** „Nennt ein Bild eine Stelle, die höchstens zwei Bilder von der entfernt ist, die das vorige `ClockReading` ohne die Grenze aus `:freewheel` für jetzt ergibt, liefert das Gerät als `at` diese und gleicht den Abstand über `speed` aus.“
- **N19 (F2)** „Ist sie weiter entfernt, ist `at` die Stelle des Timecodes.“
- **N20 (P8)** „Ein Bild, das nicht an die vorigen anschließt, zählt erst, wenn das nächste an es anschließt.“
- **N21 (P8)** „Das erste Bild nach dem Öffnen zählt erst mit dem zweiten.“
- **N22 (P9)** „Nennt ein Bild dieselbe Zeit wie das vorige, ist `speed` 0.0.“
- **N23 (P13)** „Bleiben nach einem Bild drei aus, liefert das Gerät einmal ein `ClockReading`, in dessen `speed` kein Ausgleich mehr steckt.“
- **N24 (P13)** „Nennt eine Nachricht von MIDI eine ganze Zeit auf einmal, ist `at` diese Zeit und `speed` 0.0.“
- **N25 (P1)** „Ohne `:device` folgt ein `Timecode` mit `:source :mtc` dem Gerät, das zuerst sendet, bis es 2 Sekunden schweigt.“

**Beispiele.** Zu N1 bis N6 und N8 stehen sie unter F1, F2 und F3. Rückwärts und stehend, wieder in Bildern zu 1/60 s:

```fuga
(Timecode tc :source :mtc)
(round-int (* 60.0 (seconds (position tc))))
;; @ 2 tc clock (ClockReading :at (seconds 10) :speed -1.0)
;; @ 8 tc clock (ClockReading :at (seconds 5) :speed 0.0)
```

Ab Tick 2: `599` `598` `597` `300` `300`

Zu P6, das Gerät verschwindet bei k = 8; `ok?` ist schon vorher falsch, weil seit 0,03 s nichts kam:

```fuga
(Timecode tc :source :ltc :timeout 0.03 :freewheel 0.05)
[(if (ok? tc) 1 0) (round-int (* 60.0 (seconds (position tc))))]
;; @ 2 tc clock (ClockReading :at (seconds 10) :speed 1.0)
;; @ 8 tc :gone
```

Ab Tick 2: `[1|601]` `[0|602]` `[0|603]` `[0|603]`

Zu P4: `(seconds (- (position tc) (seconds 36000)))` ist vor dem ersten Bild −122400.0 und bei `10:00:01:00` 1.0. Erst abziehen, dann `seconds`: Eine `Float` kennt bei zehn Stunden nur noch Schritte von 4 ms.

Zu N7: Nennt der Timecode einmal 10 s und schweigt dann, ist die Stelle drei Sekunden später 12 s. Zu N9: Im `:init` im Kopf einer Island ist `(position tc)` `E-FREI-01` ([[PORT-22]]). Zu N10: `(position mic)` mit `(AudioIn mic)` ist `E-GERAET-03`. Zu N11: `(Timecode tc)` ist nicht eingerichtet und nicht da, mit dem Hinweis `W-HINWEIS-23` ([[DEVICE-58]]); `(Timecode tc :source :vitc)` ist `E-GERAET-02`. Zu N12: `:source :ltc :channel 0` ist `E-GERAET-02`, `:channel 2` geht. Zu N13: `:source :mtc :channel 2` ist `E-GERAET-01`. Zu N14: `:freewheel -1` ist `E-GERAET-02`, `:freewheel 0` geht. Zu P2 und P12: `:fps 25` und `:on-loss :freewheel` sind `E-GERAET-01` ([[DEVICE-57]]).

Zu N15: `01:02:03:04` ist bei 25 Bildern 3723,16 s. Zu N16: `00:01:00;02` ist das Bild 1800, also 60,06 s, und das Bild davor, `00:00:59;29`, liegt 1001/30000 s früher.

Zu N17 bis N22, bei 25 Bildern je Sekunde; jedes Bild kommt 40 ms nach dem vorigen:

| Der Timecode nennt | was das Gerät daraus macht |
| --- | --- |
| 10,00 10,04 10,08 | Das erste zählt mit dem zweiten; danach `speed` 1.0 |
| 10,00 10,04 77,00 10,12 10,16 | läuft ohne Sprung durch, 77,00 zählt nie |
| 10,00 10,04 77,00 77,04 | springt mit dem vierten Bild |
| 10,00 10,04, dann schließt es mit 10,14 10,18 an, 60 ms weiter vorn | kein Sprung; `speed` ist kurz größer als 1.0, bis der Abstand aufgeholt ist |
| 10,00 10,04 10,08 10,08 | steht; `at` bleibt, wo `position` gerade ist, höchstens ein Bild weiter |

Zu N23: Kommt nach 10,08 nichts mehr, liefert das Gerät 120 ms nach dem letzten Bild noch einen Stand mit `speed` 1.0; erst ab dann zählt `:freewheel`. Zu N24: Die Nachricht `F0 7F 7F 01 01 20 00 1E 00 F7` nennt bei 25 Bildern 0:00:30:00; die Stelle ist 30 s und steht. Zu N25: Senden zwei Geräte, eines bei 10 s und eines bei 77 s, bleibt die Show bei dem, das zuerst da war.

## Was der Bau an entschiedenen Regeln ändert

- Kein entschiedener Satz ändert sich. Die Tabelle der Arten in [[86-devices]] bekommt eine Zeile, und der Code, der `age` als Lesen kennt ([[PORT-22]], [[INCR-09]], [[DEVICE-49]], [[70-modules]]), nennt auch `position`.
- Im Korpus fallen `:input`, `:fps` und `:on-loss :freewheel :then :pause` weg: in `10-video` (Zeile 9; `line-in` in Zeile 8 fällt mit weg), `29-springen` (Zeile 10) und `SZ-05` (Zeile 4), dazu die Seite von `SZ-05`.

## Belege

**Das Signal.** Ein Probebau in Rust, ohne fremde Crate, erzeugt LTC und MIDI-Timecode und liest sie wieder (30.12.2026). Gemessen ist der größte Abstand zwischen `position` und der wahren Stelle ab der ersten Sekunde, gefragt 1000-mal je Sekunde:

| | bis zur ersten Stelle | größter Abstand | Schritt zurück |
| --- | --- | --- | --- |
| LTC, sechs Bildraten, 44,1 bis 96 kHz, leise, verrauscht, verpolt | 0,09 bis 0,12 s | 0,02 ms | keiner |
| MIDI-Timecode, sechs Bildraten, jede Nachricht bis 1 ms zu spät | 0,18 bis 0,22 s | 1,2 ms | keiner |
| MIDI-Timecode, jede Nachricht bis 5 ms zu spät | 0,18 bis 0,23 s | 5 ms | keiner |

- Läuft ein Band 6 % zu schnell, folgt `position` bei LTC auf 0,01 ms genau. Ist es 10 % zu langsam, hält das Gerät 25 Bilder anfangs für 24, und die Stelle ist in den ersten ein bis zwei Sekunden bis zu 83 ms daneben und geht einmal um 87 ms zurück, sobald es das merkt. Darum nennt N12 diese Ausnahme.
- 10 von 500 Bildern falsch gelesen: kein Sprung. Zehn Minuten Rauschen, Töne und Schläge: kein einziges Bild gelesen.
- Gegenprobe mit libltc 1.3.2, einem fremden Programm für LTC, in beide Richtungen: dieselben Bilder, vorwärts wie rückwärts, bis auf das allererste oder letzte einer Aufnahme.
- **Nicht geprüft** ist ein echtes Tonpult, ein Kabel und eine echte MIDI-Schnittstelle.

**Die Programme** halten auf `main` am `Timecode` und an `position`. Nach dem Bau hält `10-video` noch an `Go` und `color-grade`, `29-springen` an `on-seek`, `Go` und `add`, und `SZ-05` an `spark-field`, `on-seek`, `add` und der Nachricht `Info`.

**Andere Programme.** QLab lässt für den Stopp wählen zwischen Pause, Stopp und Weiterlaufen und überbrückt 0 bis 2 Sekunden ([Handbuch](https://qlab.app/docs/v5/fundamentals/cue-lists/)). Resolume bleibt beim letzten Bild stehen, und Nutzer wünschen sich die Wahl ([Forum](https://www.resolume.com/forum/viewtopic.php?p=74835)).
