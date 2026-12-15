# Speichern und Laden: Fragen zum Entscheiden

Paket Speichern und Laden, [Issue #210](https://github.com/fugator/fugator/issues/210). Stand vor der ersten Karte: 14.12.2026, geprüft an `main` bei ec8a2da (721360c danach ändert nur die Grenzen der Checks). Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Worum es geht

**Umfang.** Das Paket fragt, welcher Zustand einen Neustart des Hosts oder einen Swap übersteht, und zwar in drei Teilen:

1. **`Stored`**: der Speicherplatz des Hosts, den ein Programm über Neustarts hinweg führt. kern 4.2 Nr. 3, E6, aus E17 Regel 11 die Sätze 1 und 3, aus `nd-abschluss.md` N11 (`:else`) und N19 Punkt 4 Satz 1, dazu die Nachträge in kern 1.3 und kern 7 Nr. 6.
2. **Neustart und Wiederaufnahme (`:resume`)**: was eine Island behält, wenn der Host neu startet, mit und ohne `:resume`; `(entered?)` danach; ein geänderter Startwert. kern 4.2 Nr. 4 und Nr. 5 Satz 1, kern 4.4 Nr. 4, NE 6.2 (die Liste der Entscheidung, „Was bleibt“ und Fall 10), aus `nd-abschluss.md` N12 Punkt 3 und N19 Punkt 3.
3. **Zellen beim Swap**: welche Zelle ihren Wert behält, wenn das Programm sich im Betrieb ändert, so weit es Block 1 von `nd-abschluss.md` sagt: die Invarianten 1, 2, 5 und 7 aus N1, die Schritte 2, 3, 4 und 6 der Zuordnung (N2 bis N5) und `every-when` nach einem Swap (N6); dazu E16 Regel 1 und 6, kern 4.1 Nr. 7, kern 7 Nr. 19, die Kästen `swap-entry` und `resume-entry` in 46-entered und die zweite Hälfte von [[EACH-29]].

Nicht hierher gehören: was um einen Swap herum geschieht (Plan, Bericht, wer bestätigt, Bewährungszeit, Rückfall, Stände), wie alte Werte eine neue Gestalt bekommen (E17 außer Regel 11 Sätze 1 und 3, `Migrate`), Zustand auf der GPU bei Swap und Wiederaufnahme, Dateien, die der Host nicht lesen kann, Ressourcen, die Show-Engine und die Zuordnungshinweise (`:was` an Zellen, `:keep`, `Moved`, `Keep`). Der Abschnitt „Nicht in diesem Paket“ nennt jedes einzeln, mit dem Grund; wo das Modell daran anhält, hält es an einem Kasten für diesen Teil an (ADR-0043 Satz 6). Wo `kern.md` anders formuliert als `korpus/befunde.md`, gilt der Wortlaut dort; so sagt es die Vorrede von `kern.md`: „Der Wortlaut der Entscheidungen bleibt in `korpus/befunde.md`; bei Abweichung gilt er.“

**Wörter.** Zu seinen Blöcken 1 bis 3 sagt `nd-abschluss.md`: „Die Blöcke 1 bis 3 stehen noch in den Wörtern von vor N23 (etwa Beobachtungsfenster, Zurückspulen, Wiedergabe, Abzweigung, Herkunft, Zustand neu starten); es gilt die Tabelle in N23. Umgeschrieben wird beim Schreiben der Spezifikation (Schritt 5).“ Dieses Dokument schreibt deshalb die Wörter aus N23: Swap zurücknehmen, Replay (als Verb nachspielen), Zustand zurücksetzen, Zuordnungshinweis, Bewährungszeit, Bericht; „Neustart“ heißt nur der Neustart des Hosts. Wo ein Satz im Abschnitt „Wortlaut“ sonst im Wortlaut der Quelle steht, sagt er, welches Wort er tauscht, und die Entscheidung nennt es.

**Stand.** Auf `main` bei ec8a2da kennt das Modell nichts davon. Zu `(Stored besucher :type Int :else 0)` sagt `spec.py run` `not determined  library: Operator Stored in Zeile 1`, zu `(stored besucher)` ebenso `library`; ein Lauf hat eine Fassung des Programms und beginnt mit leeren Zellen. Von den Sätzen in kern 4.2 haben Nr. 2 bis 5 keine Regel (`spec.py sources`: 39 von 110 nummerierten Sätzen des Kerns haben eine), von kern 7 fehlt unter anderem Nr. 19. Schon da sind: [[PREV-06]] (entschieden: der Startwert ist faul), [[ENTER-03]] (`proposed`: „Auf oberster Ebene ist `(entered?)` wahr im ersten Tick und für neu eingespielten Code, nicht nach `:resume`.“, mit den Kästen `swap-entry` und `resume-entry`; das Modell führt ein Bit je Kontext), [[EACH-29]] (entschieden: der Rang zählt auch beim Swap; Kasten `swap-entry`), [[EFFECT-01]] (`proposed`: `Save` ist eine Wirkung; das Modell kennt `Save` nicht) und [[PURE-21]] (`proposed`: E-FREI-01 an `:else` von `Stored`; das Modell kennt `Stored` nicht). [[NR-47]] (welcher Code, wo der Host eine Deklaration außerhalb eines Ticks auswertet) gehört dem Paket Restfragen.

Das Paket baut auf zwei Pull Requests auf: Islands (Pull Request 165, seit 0acfb44 auf `main`: `:resume` am Kopf hält am Kasten `journal`, [[ISLAND-12]]; Ports, Zustellung, `:replicate :exact`) und Typen, Records und `match` (Pull Request 191, noch offen: Records, Enums, Listen und der Code `E-TYP-09`). Gebaut wird erst, wenn auch 191 auf `main` ist. Bis dahin rechnet das Modell keines der Beispiele unten selbst. Wo ein Beispiel nur Zellen braucht, habe ich seine Werte mit `spec.py run` an einem Programm nachgerechnet, das den Swap oder den Neustart ausschreibt: Der Tick, in dem er geschieht, steht dort als Bedingung über einem Zähler `t`, ein Neustart ohne `:resume` als `reset-when` (Abschnitt „Belege“). Die übrigen Werte sind von Hand nach den Sätzen der Empfehlungen gerechnet; das steht jeweils dabei.

**So liest du es.** Sechs Punkte bekommen eine Karte: zwei Wurzeln (F1, F2), drei Zweifel (F3 bis F5) und eine Frage an die Werkzeuge (T1). Die kleinen Fragen P1 bis P16, die Folgerungen Z1 bis Z9 und der Wortlaut N1 bis N57 bekommen keine eigene Karte: Sie folgen entschiedenem Text, oder sie ergänzen ihn, wo keiner spricht, ohne etwas Entschiedenes zu ändern (ADR-0047 Satz 1 und 2). Was keine Karte bekommt, entscheidest du mit dem Merge des Pull Requests dieses Pakets; die Entscheidung nennt jeden dieser Punkte einzeln.

Die Beispiele schreiben einen Neustart und einen Swap so, wie T1 es vorschlägt: alles in einem Block, und eine Zeile `;; === restart 3` oder `;; === swap 3` sagt, dass nach dem dritten Tick der Host neu startet oder der Swap auf die Fassung darunter geschieht. Steht unter `;; === restart 3` kein Programm, startet dieselbe Fassung neu. Ticks zählen ab 1 und laufen nach einem Swap weiter; nach einem Neustart zählt jeder Lauf ab 1, und die Tabellen nennen die Läufe getrennt. Ein Zähler `t` ist `(+ (prev t 0) 1)`. Wo eine Island nötig ist, rechnet sie mit `:tick 1`, einem Tick je Sekunde. Vor dem ersten Lauf ist nichts gespeichert.

**Zusagen.** ZS-10 (Noch einmal gleich, entschieden) hält unter jeder Empfehlung, wenn man den Inhalt der `Stored` zu Beginn eines Ticks zum „Zustand davor“ zählt: Unter F1 A hängt, was `(stored x)` gibt, nur am Inhalt beim Start und an den `Save` des Laufs, und im Tick ist es fest (kern 1.3, Nachtrag). Die Begründung in seiner Note, „`tick` liest nichts außer Programm und Zellen“, muss dann auch den Inhalt der `Stored` nennen; das ändert eine entschiedene Note, und die Entscheidung nennt es. Unter F1 B bliebe es so; unter F1 C hinge es daran, wann der Host fertig geschrieben hat, und das Journal müsste es festhalten (kern 7 Nr. 6). ZS-19 (Nie im selben Tick) hält: Unter F1 A sieht keine Island ein `Save` im selben Tick, auch die speichernde nicht. ZS-25 (Einmal und nie verloren, Pull Request 165) spricht von einem Lauf, wie der Treiber `islands.py`, der es prüft: Ein Neustart ohne `:resume` beginnt einen neuen Lauf, in dem keine Nachricht des alten ankommt (Z3); mit `:resume` liest eine Island, was ihr Journal festhält (kern 7 Nr. 6), im Modell so, als hätte sie nicht angehalten (Z4). Nachrichten, deren Typ ein Swap ändert, gehören zu E17 Regel 12 (Gestalt, nicht hier). Die fünf Gesetze ZS-20 bis ZS-24 (`proposed`) umhüllen ein Programm in einem Lauf einer Fassung; `(stored x)` ist im Tick fest, und `Save` ist eine Wirkung, die sie nicht vergleichen. Neue Zusagen bringt das Paket vier, alle aus N1 (Z6): ZS-26 Null-Swap, ZS-27 Frisch gleich, ZS-28 Hin und zurück und ZS-29 Wiederaufnahme gleich. Keine Empfehlung ändert den Text einer versiegelten Entscheidung. Der Bau ändert die Beispiele zweier Regeln, deren Halt eine versiegelte Entscheidung festhält: [[ISLAND-12]] (`:resume` hält heute am Kasten `journal`, ADR-0056) und [[EACH-29]] (ADR-0052, Halt am Kasten `swap-entry`); die Entscheidung dieses Pakets nennt beide. Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

## Einteilung: welche Punkte eine Karte bekommen

Eine eigene Karte bekommen die Wurzelfragen, die Widersprüche und die Zweifel (ADR-0047 Satz 1 und 2), dazu eine Änderung an dem, was geprüft wird (AGENTS.md Regel 18). Die Karten kommen in der Reihenfolge der Tabelle, eine nach der anderen, und erst, wenn du sagst, dass du bereit bist.

| Karte | Punkt | Art | entschiedener Text, den er berührt |
| --- | --- | --- | --- |
| 1 | F1 Ab wann `(stored x)` ein `Save` zeigt | Wurzel: trägt N3 bis N5 und jedes Beispiel, das im selben Lauf speichert und liest | E6: „lesen mit `(stored x)` (zuletzt gesicherter Inhalt)“; kern 1.3 (Nachtrag vom 03.12.2026): `Stored` ist im Tick fest; kern 7 Nr. 6 (Nachtrag): das Journal einer nicht exakten Island hält fest, was sie von `Stored` liest |
| 2 | F2 Welche Typen ein `Stored` halten kann | Wurzel: trägt die Prüfung jedes `:type`, `E-SPEICHER-01`, und verengt das T aus kern 4.2 Nr. 3 | kern 4.2 Nr. 3 (`:type T` ohne Einschränkung); E6: „Fuga-Text im Datenordner des Projekts.“; NF Schritt 1: keine Funktionen in `Stored`; B1 Regel 1 (CPU fest, GPU flüchtig) |
| 3 | F3 Ob eine exakte Island ohne `:resume` wieder aufnimmt | Zweifel: zwei Stellen desselben entschiedenen Abschnitts lesen sich verschieden | kern 4.2 Nr. 4 (`:resume`); NE 6.2 „Was bleibt“: „die exakte Welt (sie kommt aus dem Journal wieder)“; NE 6.2, Liste der Entscheidung, Punkt 5 und Fall 10 |
| 4 | F4 Ob neu geschriebenes `(entered?)` nach einem Swap eintritt | Zweifel: kern 4.4 Nr. 4 verweist auf E16 Regel 6, und die gibt B; B1 Regel 4 liest sich wie A | kern 4.4 Nr. 4 und 5; E16 Regel 6: „Zugeordneter Kontext: kein Eintritt. Neuer Kontext: Eintritt.“; N1 Invariante 2; B1 Regeln 2 und 4 |
| 5 | F5 Ob ein `every-when`-Körper nach dem Swap läuft, wenn nur ein Name, den er liest, neuen Code hat | Zweifel: zwei Lesarten mit verschiedenen Werten | N6; kern 7 Nr. 14, Nr. 19 Satz 1 („oder einen seiner Eingänge“) und Nr. 20; E16 Regel 7 (alt, durch N6 ersetzt) |
| 6 | T1 Wie ein Beispiel einen Neustart und einen Swap schreibt | Werkzeug: was geprüft wird, ändert sich; das ist ein Vorschlag wie eine Entscheidung (AGENTS.md Regel 18), wie ADR-0062 im Paket Raster und ADR-0075 im Paket Module | [[ADR-0033]] (welche Programme für die Klasse zählen), `docs/conventions.md` (Kopfzeile eines Beispiels) |

Ohne Karte bleiben P1 bis P16, die Folgerungen und der übrige Wortlaut. Drei davon sehen nach einer Karte aus und bekommen keine:

- P3 (`:was` an `Stored` gilt bei jedem Start, nicht nur in einem Swap): B2 Regel 6 zählt auf, wo `:was` nur in dem Swap wirkt, der es einführt: „Das gilt für Zellen, Operatoren, Islands, Controls und Cues.“ Und für gespeicherte Daten das Gegenteil: „An Feldern gespeicherter Typen bleibt es nach E17 ein dauerhafter Alias.“ `Stored` steht nicht in der ersten Aufzählung und ist gespeicherte Daten wie die zweite; die Empfehlung folgt dem Satz, der dazu passt.
- P14 (`:else` liest nichts): [[PURE-21]] nennt die Stelle ausdrücklich, und jede Antwort auf [[NR-47]] lässt ihr `E-FREI-01`.
- P15 (`Stored` und Swap über Module): folgt der Karte F4 des Pakets Module und den Schritten der Zuordnung.

Wo kein Text spricht und auch keine Lesart trägt, hält das Modell nach dem Bau an einem Kasten an (Abschnitt „Was der Bau rechnet“); eine neue offene Frage braucht das Paket bisher nicht. Die Nummern NR-110 bis NR-119 sind für den Bau reserviert; NR-110 bekäme F3, wenn du dort C wählst.

## Was schon gilt

| Satz | Quelle | im Korpus |
| --- | --- | --- |
| `(Stored x :type T :else wert)` ist ein getypter Speicherplatz des Hosts; gelesen mit `(stored x)`, geschrieben mit der Wirkung `(Save x wert)`; in `:exact`-Islands steht jede Änderung im Journal | kern 4.2 Nr. 3, E6 | `35-speichern`, SZ-05 |
| `Stored` ist Fuga-Text im Datenordner des Projekts; `(stored x)` liest den zuletzt gesicherten Inhalt | E6 | `35-speichern` (mit `:file`) |
| `:else` gilt nur, wenn nichts vorhanden ist („`Stored` ohne Datei“); vorhanden, aber nicht lesbar ist ein Fehler beim Start; ein umbenannter Name braucht `:was`; verschwindet ein Name und kommt einer mit gleichem Typ dazu, meldet es der Compiler; der Compiler warnt, wo ein Hinweis nur am Swap nicht reicht | E17 Regel 11, N11 | |
| `:else` an `Stored` ist umgebungsfrei: rein, und es liest nichts | NF Schritt 2 (U5), kern 9.1; [[PURE-21]] | |
| Was Fuga-Code liest, ist im Tick fest, auch `Stored` | kern 1.3, Nachtrag vom 03.12.2026 | |
| Eine nicht exakte Island hält im Journal fest, was sie von `Stored` liest | kern 7 Nr. 6, Nachtrag vom 03.12.2026; NE 8.2 | |
| Funktionen stehen nicht in Zellen, Ports und `Stored` | NF Schritt 1 (Vorgabe aus ND) | |
| `Save` ist eine Wirkung | kern 1.3, [[EFFECT-01]] | |
| `Save` ist kein Fall der Ticks, die nichts ausführen: `Stored` ist Host-Zustand; in `:exact`-Islands gehört sein Inhalt zum Snapshot; ein `Save` aus einer nicht exakten Island wird nicht zurückgenommen | N19 Punkt 4 | |
| `:resume true` an der Island: Start aus Snapshot und Journal; CPU-Zustand zugesichert, GPU-Zustand auf Wunsch; ein Snapshot schlägt `Stored`; die Show-Zeit läuft weiter, wo sie stand | kern 4.2 Nr. 4, E6 | SZ-05, SZ-07 |
| Ein geänderter Startwert wirkt im Betrieb nicht von selbst | kern 4.2 Nr. 5, E6 | `20a`/`20b` (Startwert 50 auf 80) |
| Auf oberster Ebene ist `(entered?)` nicht wahr nach `:resume` | kern 4.4 Nr. 4, [[ENTER-03]] | SZ-05 |
| Nie von selbst angefasst: `Stored`, Zustand einer Island mit `:resume`, die exakte Welt, `:keep` | NE 6.2, Liste der Entscheidung, Punkt 5 | |
| Stromausfall: Start wie immer; `Stored` und `:resume` sind da | NE 6.2, Fall 10 | |
| Ein Start mit geändertem Programm ist erst Nachspielen und dann ein Swap beim Start; fehlt dabei eine Bestätigung, läuft die letzte bewährte Fassung | N12 Punkt 3 | `35-speichern` |
| Nachgespielte Ticks führen nichts aus | N19 Punkt 3 | |
| Getauscht werden nur Zellen und Host-Zustand; Zellen sind `prev`, gehaltene Werte von `every-when`, Instanzen von `for-each`, Bits von `entered?`, nativer Zustand | E16 Regel 1 | `swap-durchspiel.md` |
| Acht Invarianten des Swaps, jede als Test; darunter: eine reine Wertänderung ändert keine Zelle | N1 | |
| Zuordnung in sechs Schritten, für Text von außen und über Fassungen | N2 bis N5 | `20a`/`20b`, `aenderungen/aufgaben.md` |
| Eine Fassung ist der Stand der Quelltexte des Projekts | N21b | |
| Ein geänderter, reiner `every-when`-Körper läuft nach dem Swap einmal | N6 | |
| `entered?` ist eine Zelle; zugeordneter Kontext: kein Eintritt; neuer Kontext: Eintritt; das Bit ist Zustand des umgebenden Kontexts | E16 Regel 6, kern 4.4 Nr. 4 und 5 | |
| Jeder Verlust von nicht flüchtigem Zustand braucht eine Bestätigung am Swap; als Zustand zählt auch das Bit von `entered?` | B1 Regel 2, N2 bis N5 Schritt 6 | `16` (Automat `betrieb`) |
| Kanten-Operatoren feuern nie bei ihrer Entstehung | B1 Regel 4, kern 4.4 Nr. 6 | |
| Ein reiner Ausdruck wird nicht neu gerechnet, solange sich keiner seiner Eingänge geändert hat | kern 7 Nr. 14 | |
| Ein Swap zählt für einen Ausdruck nur als Änderung, wenn er dessen Code oder einen seiner Eingänge ändert | kern 7 Nr. 19 | |
| `every-when` hält genau | kern 7 Nr. 20 | |
| Beim Swap bekommt das zweite Element mit einem Schlüssel, was das zweite vorher hatte | [[EACH-29]] (ADR-0052) | |

## Wurzelfragen und Zweifel

### F1 Ab wann `(stored x)` ein `Save` zeigt (Karte 1)

**Empfehlung.** A: In der Island, die in ein `Stored` speichert, ist ein `Save` ab ihrem nächsten Tick zu sehen: `(stored x)` gibt dort den Inhalt, den ihr letztes `Save` vor diesem Tick hinterlassen hat, und davor den Inhalt beim Start. Eine andere Island sieht ein `Save` wie eine Nachricht an einen Wert-Port: ab ihrem ersten Tick, dem eine Nachricht aus dem speichernden Tick zugestellt wäre (kern 7 Nr. 6).

**Warum es offen ist.** E6 sagt, gelesen werde „mit `(stored x)` (zuletzt gesicherter Inhalt)“, aber nicht, wann ein `Save` als gesichert gilt. kern 1.3 (Nachtrag vom 03.12.2026) zählt `Stored` zu dem, was im Tick fest ist; das schließt nur aus, dass ein `Save` mitten im Tick sichtbar wird. Und kern 7 Nr. 6 lässt das Journal einer nicht exakten Island festhalten, was sie „sonst von außerhalb liest, soweit es leicht ist“, `Stored` eingeschlossen: Das passt zu jeder Antwort, verlangt aber keine. Die Islands geben das Vorbild: Ein Wert-Port liest den letzten Wert vor dem eigenen Tick ([[PORT-03]]), eine Island liest ihren eigenen Ausgang „frühestens einen Tick später“ ([[PORT-16]], Pull Request 165).

**Antworten.**

- **A** (Empfehlung) Ab dem nächsten Tick der speichernden Island; andere Islands wie bei einer Nachricht. Was `(stored x)` gibt, folgt dann aus dem Programm und dem Inhalt beim Start; das Modell kann es rechnen, in einer anderen Island so weit, wie es die Zustellung rechnet ([[ISLAND-03]]).
- **B** Erst beim nächsten Start: `(stored x)` gibt im ganzen Lauf den Inhalt beim Start, und `Save` schreibt für den nächsten Lauf. So liest es sich aus `35-speichern`, Befund N35.5 („der Host laedt die Datei VOR dem ersten Tick“), und ein `Stored` wäre dann nur ein Weg von einem Lauf zum nächsten.
- **C** Wann der Host fertig geschrieben hat: `(stored x)` zeigt ein `Save`, sobald der Host es gesichert hat, und das Journal hält fest, in welchem Tick. Für das Modell ist das nicht bestimmt; es hält an einem Kasten an.

**Beispiel.** `main` liest den Inhalt, speichert ihn um eins größer und gibt das Gelesene. Drei Ticks in Lauf 1, Neustart, drei Ticks in Lauf 2:

```fuga
(Stored n :type Int :else 0)

(let [v (stored n)]
  (Save n (+ v 1))
  v)
;; === restart 3
```

| Antwort | Lauf 1, Werte | `n` danach | Lauf 2, Werte | `n` danach |
| --- | --- | --- | --- | --- |
| A | 0, 1, 2 | 3 | 3, 4, 5 | 6 |
| B | 0, 0, 0 | 1 | 1, 1, 1 | 2 |
| C | nicht bestimmt | | | |

Eine zweite Island, die liest, was die erste speichert, beide mit `:tick 1` (von Hand nach den Antworten):

```fuga
(Stored n :type Int :else 0)

(defisland schreib :tick 1
  (let [k (+ (prev k 0) 1)]
    (Save n k)))

(defisland lies :tick 1
  :out [(o Int :init 0)]
  (send (stored n) -> o))
```

Unter A sendet `lies` 0, 1, 2, …: In seinem ersten Tick (Zeit 0) gilt der Inhalt beim Start, in seinem zweiten (Zeit 1) das `Save` aus dem ersten Tick von `schreib`, das zur selben Zeit 0 geschah und deshalb erst dem nächsten Tick zugestellt wäre. Unter B sendet `lies` im ganzen Lauf 0; unter C ist es nicht bestimmt.

Das Programm aus SZ-05 gibt unter A und B dasselbe, weil es `(stored besucher)` nur als Startwert eines `prev` liest (Z2). Verschieden werden die Antworten erst, wo ein Programm im selben Lauf speichert und liest, wie oben.

**Folgen.** Unter A gelten N3, N4 und N5. Unter B heißt N3: „`(stored x)` gibt im ganzen Lauf den Inhalt beim Start.“; N4 entfällt, und N5 sagt dann, was für den nächsten Lauf gilt. Unter C entfallen N3 und N4, und das Modell hält an jedem `(stored x)` an, vor dem im selben Lauf ein `Save` in dasselbe `Stored` stehen kann.

### F2 Welche Typen ein `Stored` halten kann (Karte 2)

**Empfehlung.** A: Ein `Stored` hält jeden Wert, der auf der CPU liegt, außer `Events`: Zahlen, `Bool`, `String`, `Keyword`, `Unit`, `Id`, Records, Enums und Listen, Pools mit `:domain :cpu` und Typen der Bibliothek, die auf der CPU liegen, wie `Vec2`, `Color` oder `ShowTime`. Was auf der GPU liegt, und `Events` meldet der Prüfer hinter `:type` mit `E-SPEICHER-01`. Einen Funktionstyp meldet er mit `E-FUNKTION-02`, wie eine Funktion in einer Zelle ([[FN-27]], Pull Request 191).

**Warum es offen ist.** kern 4.2 Nr. 3 schreibt `:type T` ohne Einschränkung; jede Antwort hier verengt dieses T, und die Entscheidung nennt das. Entschieden ist nur, was nicht geht: Funktionen (NF Schritt 1, Vorgabe aus ND: „Es gilt die erste Möglichkeit (nicht in Zellen, Ports, `Stored`)“). [[FN-27]] lässt Funktionstypen „in Feldern von Deklarationen“ zu; der Satz aus NF nimmt `Stored` davon aus, und `E-FUNKTION-02` ist der Code, den [[FN-27]] einer Funktion in einer Zelle gibt. E6 sagt, `Stored` sei „Fuga-Text im Datenordner des Projekts.“ B1 Regel 1 teilt Zustand nach dem Typ: „Die Klasse folgt dem Typ der Zelle.“ Werte auf der CPU (Zahlen, Records, Enums, Listen) sind dort fest, Werte auf der GPU (`Texture`, `GpuValue`, Pool ohne `:domain :cpu`) flüchtig, und kern 4.2 Nr. 4 bringt GPU-Zustand auch mit `:resume` nur „auf Wunsch“ zurück. Ob ein `Id`, ein Pool auf der CPU oder ein `Events`-Wert in einem `Stored` stehen darf, sagt kein Text.

Zum `Id`: `id-of` ist umgebungsfrei (kern 4.6 Nr. 2, Nachtrag: „`hash`, `id-of` und `event-id` sind es“) und gibt aus denselben Teilen dasselbe `Id`, auch nach einem Neustart. Ein `Id` aus `new-id` kommt dagegen „aus Session, logischer Island, Aufrufstelle samt Element-Schlüssel, Tick und Salz“ (E8); nach einem Neustart gleicht es keinem neuen mehr, bleibt aber es selbst. Die Prüfung der Typen sieht nicht, woher ein `Id` kommt; unter A darf es stehen.

**Antworten.**

- **A** (Empfehlung) Alles auf der CPU außer `Events`; GPU und `Events` `E-SPEICHER-01`; Funktionen `E-FUNKTION-02`. Grund: Was ein `Stored` hält, soll einen Neustart überstehen; das kann, was nach B1 Regel 1 fest ist. GPU-Werte sind flüchtig, und `Events` leben einen Tick.
- **B** Nur Typen mit einer Schreibweise im Text: Zahlen, `Bool`, `String`, `Keyword`, `Unit` und Records, Enums und Listen daraus; jeder andere Typ `E-SPEICHER-01`, Funktionen `E-FUNKTION-02`. Grund: E6 schreibt Fuga-Text. Kosten: `35-speichern` speichert `(List Stroke)`, und `Stroke` hat in `01-julia` die Felder `(id StrokeId)`, `(curve (Curve PenSample))`, `(color Color)` und `(born ShowTime)`, alles Typen der Bibliothek. Unter B hinge das Programm daran, ob die Bibliothek sie als Records aus Zahlen schreibt; ein `StrokeId`, das ein `Id` ist, wäre `E-SPEICHER-01`.
- **C** Alles außer Funktionen, auch GPU-Werte und `Events`. Dann muss das Paket Raster sagen, wie eine Textur oder ein Pool auf der GPU in den Datenordner kommt, und `Events` in einem `Stored` lebten länger als einen Tick.

**Beispiele.**

| Programm | A | B | C |
| --- | --- | --- | --- |
| `(defrecord Strich (x Float) (y Float))` und `(Stored striche :type (List Strich) :else [])` | sauber | sauber | sauber |
| `(Stored wer :type (Option Id) :else (None))` | sauber | `E-SPEICHER-01` in Zeile 1 | sauber |
| `(Stored klicks :type (Events Unit) :else [])` | `E-SPEICHER-01` in Zeile 1 | `E-SPEICHER-01` in Zeile 1 | sauber |
| `(Stored regel :type (Fn [Int] Int) :else (fn [x] x))` | `E-FUNKTION-02` in Zeile 1 | `E-FUNKTION-02` in Zeile 1 | `E-FUNKTION-02` in Zeile 1 |
| `(Stored letztes-bild :file "data/letztes-bild.strokes" :type (List Stroke) :else (list Stroke))` aus `35-speichern`, mit `Stroke` aus `01-julia` | sauber; das Modell hält an den Typen der Bibliothek an (`library`) | hängt an der Bibliothek; `E-SPEICHER-01`, wenn `StrokeId` ein `Id` ist | sauber, ebenso `library` |

### F3 Ob eine exakte Island ohne `:resume` wieder aufnimmt (Karte 3)

**Empfehlung.** A: Eine exakte Island (`:replicate :exact`, [[ISLAND-13]]) nimmt nach einem Neustart aus Snapshot und Journal wieder auf, auch ohne `:resume`. An ihr ändert `:resume true` nichts.

**Warum es offen ist.** kern 4.2 Nr. 4 nennt nur `:resume true` als Weg zum Start „aus Snapshot und Journal“. NE 6.2 sagt unter „Was bleibt“: „Nie von selbst angefasst wird, was auch ein Aus- und Einschalten überstanden hätte, und was geschützt ist: `Stored`, Zustand einer Island mit `:resume`, die exakte Welt (sie kommt aus dem Journal wieder), `:keep`.“ Danach übersteht die exakte Welt ein Aus- und Einschalten. Über diesem Text steht in NE 6.2 aber die Liste der Entscheidung, und „wo der Text weiter unten abweicht, gilt diese Liste“. Ihr Punkt 5 sagt nur: „Nie von selbst angefasst: `Stored`, Zustand einer Island mit `:resume`, die exakte Welt, `:keep`.“ Die Klammer fehlt dort, und beide Stellen sprechen davon, was die Leiter bei einem anhaltenden Fehler von selbst zurücksetzt, nicht vom Neustart. Im Fall 10 desselben Abschnitts steht: „Stromausfall: Start wie immer; `Stored` und `:resume` sind da.“ B1 Regel 3 gibt exaktem Zustand in der Spalte „Zurückspulbar“ ein Ja; N23 hat das Wort ersetzt („"Zurückspulen" (frei für Zeitachsen), "zurückspulbar" in B1“ ist dort, was es nicht mehr heißt), und gemeint ist „Swap zurücknehmen“, also der Swap, nicht der Neustart. Das Journal einer exakten Island gibt es ohnehin (kern 7 Nr. 6), und N1 Invariante 3 sagt: „Snapshot, Journal und die Folge der Fassungen ergeben in `:exact`-Islands denselben Zustand wie die Sitzung.“

**Antworten.**

- **A** (Empfehlung) Ja: Eine exakte Island nimmt immer wieder auf. Das folgt dem Satz „was auch ein Aus- und Einschalten überstanden hätte“ mit der Klammer, die sagt, wie; die Liste der Entscheidung kürzt ihn, ohne ihm zu widersprechen, und Fall 10 nennt dann nur, was der Autor selbst angesagt hat.
- **B** Nein: Nur `:resume true` nimmt wieder auf; eine exakte Island ohne `:resume` beginnt wie beim ersten Start. „Die exakte Welt“ in „Was bleibt“ meinte dann nur, was die Leiter bei einem anhaltenden Fehler nicht von selbst anfasst, und so sagt es die Liste der Entscheidung, die dort gilt.
- **C** Offen lassen: eine Frage (NR-110), an der das Modell bei jeder exakten Island ohne `:resume` nach einem Neustart anhält.

**Beispiel.** Drei Ticks in Lauf 1, Neustart, zwei Ticks in Lauf 2; die Werte sind, was `zaehler` in seinen Ticks sendet (von Hand nach den Antworten):

```fuga
(defisland zaehler :tick 1 :replicate :exact
  :out [(n Int :init 0)]
  (let [k (+ (prev k 0) 1)]
    (send k -> n)))
;; === restart 3
```

| Antwort | Lauf 1 | Lauf 2 |
| --- | --- | --- |
| A | 1, 2, 3 | 4, 5 |
| B | 1, 2, 3 | 1, 2 |
| C | 1, 2, 3 | nicht bestimmt (NR-110) |

Mit `:resume true` am Kopf gibt Lauf 2 unter jeder Antwort 4, 5.

**Folgen.** Unter A nimmt N21 exakte Islands aus, und N24 gilt. Unter B und C fehlt in N21 die Ausnahme, und N24 entfällt; unter C hält das Modell an NR-110 an.

### F4 Ob neu geschriebenes `(entered?)` nach einem Swap eintritt (Karte 4)

**Empfehlung.** B: Ein `(entered?)`, das ein Swap in einen zugeordneten Kontext schreibt, liest das Bit dieses Kontexts wie jedes andere `(entered?)` dort. Es tritt nur ein, wo der Kontext neu ist. In kern 4.4 Nr. 4 heißt „neu eingespielter Code“ dann Code in einem neuen Kontext, etwa in einem neuen Zweig, einem neuen Element oder einer neuen Island.

**Warum es ein Zweifel ist.** kern 4.4 Nr. 4: „Auf oberster Ebene ist `(entered?)` wahr im ersten Tick und für neu eingespielten Code, nicht nach `:resume` (E7; was ein Swap als Eintritt zählt, regelt E16 Regel 6).“ Der Satz verweist für den Swap selbst auf E16 Regel 6: „`entered?` ist eine Zelle.“ und „Zugeordneter Kontext: kein Eintritt. Neuer Kontext: Eintritt.“ kern 4.4 Nr. 5 sagt, wem die Zelle gehört: „Das Bit ist Zustand des umgebenden Kontexts.“ So rechnet auch das Modell heute ([[ENTER-03]]: ein Bit je Kontext). Schreibt jemand in eine laufende Island auf oberster Ebene ein neues `(when (entered?) …)`, ist der Kontext, die oberste Ebene der Island, zugeordnet, und sein Bit sagt: kein Eintritt. Das gibt B.

Für A spricht B1 Regel 4: „Kanten-Operatoren feuern nie bei ihrer Entstehung.“ und „Wer die Entstehung als Kante will, schreibt `(entered?)` dazu.“ Unter B hilft das nur, wo auch der Kontext neu ist; wer einer laufenden obersten Ebene ein `rising` mit `(entered?)` dazuschreibt, bekommt keine Kante. N1 Invariante 2 („Was ein Swap nicht zuordnet, beginnt wie bei einem frischen Start (Startwert, Eintritt).“) entscheidet nicht: Unter B wird das Bit mit seinem Kontext zugeordnet, unter A ist jedes `(entered?)` eine eigene Zelle, die neu sein kann.

**Antworten.**

- **A** Jedes `(entered?)` ist eine eigene Zelle und wird über seine Stelle zugeordnet (N2 bis N5 Schritt 4); ein neues tritt einmal ein, im ersten Tick, in dem es rechnet. Kosten: eine Ausnahme von E16 Regel 6 („Zugeordneter Kontext: kein Eintritt.“) und eine andere Lesart von kern 4.4 Nr. 5 als die des Modells. Und wer ein `(entered?)` löscht, verliert nicht flüchtigen Zustand; B1 Regel 2 zählt „das Bit von `entered?`“ dazu, also braucht der Swap eine Bestätigung, auch wo sonst nichts verloren geht.
- **B** (Empfehlung) Nur das Bit des Kontexts zählt, wie oben.

**Beispiel.** Fassung A bis Tick 3, dann Fassung B (nachgerechnet, Abschnitt „Belege“):

```fuga
(let [t (+ (prev t 0) 1)]
  t)
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (entered?) 100 t))
```

| Antwort | Tick 1 bis 3 | Tick 4 | Tick 5 |
| --- | --- | --- | --- |
| A | 1, 2, 3 | 100 | 5 |
| B | 1, 2, 3 | 4 | 5 |

Unter beiden Antworten tritt ein neuer Zweig bei seiner ersten Aktivierung ein (E16 Regel 6, „Neuer Kontext: Eintritt.“): Schreibt Fassung B `(if (< 3 t) (if (entered?) 100 t) t)`, gibt sie 1, 2, 3, 100, 5, 6. Ein zugeordneter Zweig, in dem nur ein Literal sich ändert, tritt nicht ein (Z8). Und umgekehrt: Löscht ein Swap das `(entered?)` aus Fassung B wieder, verliert er unter B nichts; unter A wird er ohne Bestätigung abgelehnt (P13).

**Folgen.** Unter B heißt N52: „Ein `(entered?)`, das ein Swap in einen zugeordneten Kontext schreibt, liest das Bit dieses Kontexts.“ Unter A heißt er: „Ein `(entered?)`, das der Swap nicht zuordnet, ist wahr im ersten Tick nach dem Swap, in dem es rechnet.“

### F5 Ob ein `every-when`-Körper nach dem Swap läuft, wenn nur ein Name, den er liest, neuen Code hat (Karte 5)

**Empfehlung.** A: Ein `every-when`-Körper gilt beim Swap als geändert, wenn der Swap seinen Code ändert: den Körper mit seinen Literalen oder etwas, das er aufruft. Was der Körper von außen liest, zählt wie in jedem Tick mit seinem Wert und nicht mit seinem Code.

**Warum es offen ist.** N6 sagt: „Nach einem Swap läuft ein geänderter `every-when`-Körper einmal, wenn er rein ist.“ Was „geändert“ heißt, sagte die erste Fassung, E16 Regel 7: „Inhalts-Hash des Körpers samt der aufgerufenen Definitionen“; N6 ersetzt diese Regel und sagt es nicht mehr. kern 7 Nr. 19 sagt seither für jeden Ausdruck: „Ein Swap zählt für einen Ausdruck nur dann als Änderung, wenn er dessen Code ändert (den Ausdruck oder etwas, das er aufruft) oder einen seiner Eingänge.“ Was Eingänge sind, sagt kern 7 Nr. 14: „Eingänge sind Argumente, Eingefangenes, Gelesenes und die Literale im Ausdruck.“ Liest ein Körper `x`, und ein Swap ändert den Code, der `x` rechnet, kann sich `x` ändern; ein Eingang hat sich nach kern 7 Nr. 14 geändert, wenn sein Wert sich ändert: „Ein Wert ändert sich, wenn er neu gerechnet oder neu geliefert wird und danach bitweise ein anderer ist als davor.“

Gegen B spricht, wovon kern 7 Nr. 19 handelt. Der Satz gehört zu „Rechnen nur bei Änderung“ (kern 7 Nr. 14): „Ein reiner Ausdruck wird nicht neu gerechnet, solange sich seit seiner letzten Auswertung keiner seiner Eingänge geändert hat; sein Wert bleibt stehen.“ Nr. 19 sagt mit „nur dann“, wann ein Swap einen stehenden Wert alt machen darf; es sagt nicht, wann ein `every-when` laufen muss. Und ein `every-when` hält genau, auch wenn seine Eingänge sich ändern: „`(every-when c körper)` hält genau, auch Kleines.“ (kern 7 Nr. 20); sein gehaltener Wert ist eine Zelle (E16 Regel 1). Unter B liefe der Körper nach einem neuen Code für `x`, nicht aber, wenn `x` in jedem Tick einen neuen Wert hat; beides ändert denselben Eingang.

**Antworten.**

- **A** (Empfehlung) Nur der eigene Code zählt: der Körper mit seinen Literalen (N6 Satz 4) und was er aufruft, wie E16 Regel 7. Ein neuer Code für `x` wirkt erst, wenn die Bedingung wieder wahr ist.
- **B** Auch ein Eingang zählt, dessen Code der Swap ändert. Wer den Code eines Eingangs ändert, sieht die Folge im ersten Tick nach dem Swap, wie bei einer Änderung im Körper.

**Beispiel.** Fassung A bis Tick 2, dann Fassung B, in der nur `x` anders rechnet. Der Körper `x` läuft im ersten Tick und wenn `t` 5 ist (beide Zeilen nachgerechnet, Abschnitt „Belege“):

```fuga
(let [t (+ (prev t 0) 1)
      x (* 10 t)
      h (every-when (= t 5) x)]
  h)
;; === swap 2
(let [t (+ (prev t 0) 1)
      x (* t t)
      h (every-when (= t 5) x)]
  h)
```

| Antwort | Tick 1, 2 | Tick 3 | Tick 4 | Tick 5 | Tick 6 |
| --- | --- | --- | --- | --- | --- |
| A | 10, 10 | 10 | 10 | 25 | 25 |
| B | 10, 10 | 9 | 9 | 25 | 25 |

Unter beiden Antworten läuft der Körper in Tick 3 einmal, wenn der Swap ihn selbst ändert: zu `(* 2 x)` gibt das 10, 10, 60, 60, 100, 100; ein anderes Literal im Körper, `(+ x 0)` zu `(+ x 1)`, gibt 10, 10, 31, 31, 51, 51 (N6 Satz 4). Ein Körper mit Zustand oder `send` wartet unter beiden Antworten auf seine Bedingung (N6).

**Folgen.** Unter A heißt N57: „Ein `every-when`-Körper ist nach einem Swap geändert, wenn der Swap seinen Code ändert: ihn selbst, seine Literale oder etwas, das er aufruft.“ Unter B kommt dazu: „… oder den Code eines Namens, den er liest.“

### T1 Wie ein Beispiel einen Neustart und einen Swap schreibt (Karte 6)

**Die Frage.** Ein Beispiel der Spezifikation ist heute ein Block ` ```fuga ` mit einem Programm, das ein Lauf einer Fassung rechnet; seine Kopfzeile nennt Befunde mit Zeile, Werte (`value=`) oder Wirkungen (`effects=`). Die Regeln dieses Pakets brauchen Läufe mit einem Neustart dazwischen und Swaps von einer Fassung zur nächsten, mit den Werten über beide hinweg.

**Antworten.**

- **A: ein Block, eine Trennzeile.** Ein Beispiel mit Neustart oder Swap steht in einem Block. Eine Zeile `;; === restart k` heißt: Nach dem Tick k startet der Host neu; darunter steht das Programm des nächsten Laufs oder nichts, dann startet dieselbe Fassung neu. Eine Zeile `;; === swap k` heißt: Nach dem Tick k geschieht der Swap auf die Fassung darunter. Ein `confirm` am Ende der Zeile bestätigt jeden Verlust dieses Swaps oder Starts. `value=` und `effects=` nennen die Ticks aller Läufe und Fassungen der Reihe nach; die Zeilen zählen durch den ganzen Block, die Trennzeilen mit, wie im Vorschlag T1 des Pakets Module, dessen Zeile `;; ---` innerhalb einer Fassung die Module trennt. Was ein Lauf in die `Stored` schreibt, liegt beim nächsten Lauf vor; vor dem ersten Lauf ist nichts gespeichert.
- **B: Sitzungen mit Funktionen des Kapitels.** Beispiele mit Neustart oder Swap stehen in ` ```pycon `-Blöcken, mit zwei Funktionen, die das Kapitel als Gerüst bringt, etwa `laeufe(programm, [3, 3])` für Läufe mit Neustart und `swap(alt, neu, nach=3, ticks=6)` für einen Swap; beide geben die Werte je Tick und den Inhalt der `Stored`. So zeigt [[ISLAND-03]] die Zustellung mit `deliver(f, s, c)`. Das braucht keine Entscheidung über das Werkzeug.

**Empfehlung A.** `risk` vergleicht, was ein ` ```fuga `-Block urteilt, vor und nach einer Änderung; ein ` ```pycon `-Block zählt für die Klasse nur, wo er an einer offenen Frage hielt ([[ADR-0033]]). Unter B bliebe es unbemerkt, wenn eine spätere Änderung am Modell die Werte eines Swaps ändert; unter A wird die Änderung Klasse B oder C, wie bei jedem anderen Beispiel. A bleibt bei einem Block je Programm wie T1 im Paket Module, und die Kopfzeile bleibt, wie sie ist. B ist einfacher zu bauen und braucht keinen neuen Prüfschritt.

**Beispiel unter A.** Das erste Beispiel aus F1 trüge unter F1 A die Kopfzeile `value=0,1,2,3,4,5`; unter B stünde dort `laeufe('(Stored n :type Int :else 0)\n(let [v (stored n)] (Save n (+ v 1)) v)', [3, 3])` mit der Antwort `[0, 1, 2, 3, 4, 5]`.

**Folge.** T1 ist ein Vorschlag an die Werkzeuge (Bereich `tooling`); er wird ADR-0076 und im Pull Request dieses Pakets eingetragen, wie [[ADR-0062]] im Paket Raster. Unter A bekommt der neue Prüfschritt einen Fehler in `model/selftest.py`, den er melden muss (AGENTS.md Regel 18): ein Beispiel mit der Zeile `;; === swop 3`, deren Wort `spec.py` nicht kennt.

## Kleine Fragen

Die Empfehlungen hier ändern keinen entschiedenen Text; sie sagen, was kein Text sagt, und folgen dabei einem Vorbild, das bei jeder steht. Die Beispiele zu jedem Satz stehen im Abschnitt „Wortlaut“.

**P1 Was an `Stored` stehen muss.** Empfehlung: `:type` und `:else` müssen stehen; fehlt eines, meldet der Prüfer `E-FORM-03`, wie eine Island ohne `:tick` ([[ISLAND-14]]). Grund: Jede Stelle, die `Stored` beschreibt, schreibt beide (kern 4.2 Nr. 3, E6, E17 Regel 11), und N11 gibt `:else` die Aufgabe „`Stored` ohne Datei“; ohne `:else` gäbe es beim ersten Start keinen Wert. Anders als [[PORT-30]] (ein Control ohne `:default`) gibt es hier keinen Port, an dem ein `:init` stehen könnte. `E-FORM-03` in Zeile 1:

```fuga
(Stored n :type Int)
```

**P2 `:file`.** Empfehlung: `:file` darf stehen, mit einem String-Literal, und nennt die Datei im Datenordner; ohne `:file` wählt der Host sie. Was dort steht, ändert keinen Wert des Programms, und das Modell kennt keine Dateien. Grund: `35-speichern` schreibt `(Stored letztes-bild :file "data/letztes-bild.strokes" :type (List Stroke) :else (list Stroke))`, E6 nennt nur den Datenordner, und W8 Regel 4 zählt „Namen und Pfade von Host-Zustand (`Stored`, Geräte)“ zur Struktur. Ein anderer Wert als ein String-Literal hinter `:file` ist `E-FORM-03`.

**P3 `:was` an `Stored`.** Empfehlung: `:was` nennt in einem Vektor frühere Namen, `(Stored besuche :type Int :else 0 :was [besucher])`, wie am Feld (kern 2 Nr. 3: „Angaben am Feld: `:else wert`, `:was [alt …]`“). Ist unter dem Namen nichts vorhanden, gilt der Inhalt unter dem ersten früheren Namen in der Folge des Vektors, unter dem etwas vorhanden ist. Es wirkt bei jedem Start, solange es steht, nicht nur in dem Swap, der es einführt. Grund: E17 Regel 11 („Umbenannter `Stored`-Name braucht `:was`“) sagt nicht, wie es geschrieben wird. B2 Regel 6 („`:was` wirkt nur in dem Swap, der es einführt.“) gilt nach ihrem eigenen Satz für „Zellen, Operatoren, Islands, Controls und Cues“; für gespeicherte Daten sagt sie: „An Feldern gespeicherter Typen bleibt es nach E17 ein dauerhafter Alias.“ Ein `Stored` ist gespeicherte Daten, und es hat kein Journal, das sich an den Swap erinnert (N12 Punkt 2). Beispiel unter N18.

**P4 Ein Name verschwindet, einer kommt dazu.** Empfehlung: Verschwindet zwischen zwei Fassungen ein `Stored`, und kommt eines mit anderem Namen und gleichem Typ ohne `:was` dazu, meldet der Prüfer `W-SPEICHER-01` (eine Warnung) am neuen. Grund: E17 Regel 11: „der Compiler meldet, wenn ein `Stored`-Name verschwindet und ein neuer mit gleichem Typ auftaucht“. Das Modell sieht zwei Fassungen nur bei einem Swap oder einem Start mit geändertem Programm (Z4). Beispiel unter N19.

**P5 Andere Angaben.** Empfehlung: Eine Angabe außer `:type`, `:else`, `:file` und `:was`, und eine Angabe zum zweiten Mal, meldet der Prüfer mit `E-FORM-03`, wie am Kopf einer Island ([[ISLAND-14]]) und an einem `defop` ([[DEFOP-21]]).

**P6 Zwei `Stored` mit demselben Namen.** Empfehlung: `E-NAME-02` am zweiten, wie zwei Islands ([[ISLAND-16]]) und zwei `defop` desselben Namens.

**P7 Wen `stored` und `Save` nennen.** Empfehlung: Hinter `stored` und als erstes Argument von `Save` steht der Name eines `Stored`; steht dort etwas anderes, meldet der Prüfer `E-SPEICHER-02`. Ein `(stored x)` ohne `Stored` namens `x` ist also kein unbekannter Name aus der Bibliothek, sondern ein Fehler des Programms, wie ein Port, den es nicht gibt ([[PORT-18]]).

**P8 Mehrere `Save` in einem Tick.** Empfehlung (unter F1 A): Speichert ein Tick mehrmals in dasselbe `Stored`, gilt das letzte `Save` in der Folge seiner Wirkungen ([[EFFECT-14]]). Vorbild: [[PORT-12]], „Sendet ein Tick mehrmals an denselben Wert-Port, liest `:latest` den letzten Wert in der Folge des Sendens.“

**P9 Mehrere Islands speichern in dasselbe `Stored`.** Empfehlung: In ein `Stored` speichert höchstens eine Island; speichern zwei, meldet der Prüfer `E-SPEICHER-03`. Lesen darf jede. Vorbild: [[PORT-10]] („Mehrere Schreiber: Wert-Port Fehler, Event-Port erlaubt.“) und [[PORT-11]]. Ohne die Regel hinge der Inhalt an der Folge zweier Islands im selben Augenblick ([[ISLAND-08]]) und an F1; mit ihr liest eine zweite Island ein `Stored` wie den Wert-Port der speichernden.

**P10 Bitgleich zurück.** Empfehlung: Was ein `Save` schreibt, liest `(stored x)` nach einem Neustart bitgleich. Grund: E6 schreibt Fuga-Text; ein `Float` in binary32 (ADR-0017) muss so geschrieben werden, dass er beim Lesen dieselben Bits ergibt, sonst hielte ZS-10 über einen Neustart nicht.

**P11 `tick-dt` nach einer Wiederaufnahme.** Empfehlung: Im ersten Tick nach einer Wiederaufnahme ist `tick-dt` ein Schritt des Takts der Island; die Zeit, in der der Host stand, zählt nicht. Grund: E6: „Die Show-Zeit läuft weiter, wo sie stand.“ Eine Pause nach E14 (`tick-dt` bis `:max-dt`) nennt E16 Regel 5 nur für die Rückkehr aus der Ablage.

**P12 Was hinter `:resume` steht.** Empfehlung: `true` oder `false`; `:resume false` gilt wie keine Angabe, jeder andere Wert ist `E-FORM-03`. Grund: kern 4.2 Nr. 4 schreibt „`:resume true`“.

**P13 Ein Verlust ohne Bestätigung.** Empfehlung: Ein Swap, der nicht flüchtigen Zustand verliert, ohne dass der Verlust bestätigt ist, wird abgelehnt; die alte Fassung läuft weiter. Beim Start mit geändertem Programm gilt der entschiedene Satz aus N12 Punkt 3: „Fehlt dabei eine Bestätigung, läuft die letzte bewährte Fassung (B1 Regel 3).“ Im Modell ist die letzte bewährte Fassung die, mit der der vorige Lauf endete. Grund: B1 Regel 2 („Jeder Verlust von nicht flüchtigem Zustand braucht eine Bestätigung am Swap“) und N1 Invariante 5 („eine Ablehnung ändert nichts“). Wer bestätigen darf, gehört nicht hierher (N20). Im Modell liegt jede Zelle auf der CPU (B1 Regel 1) und ist damit nicht flüchtig; ein Verlust ist nach B1 Regel 2 jede Zelle, die gelöscht oder nicht zuordenbar ist. Wo Zellen auf der GPU dazukommen, hält das Modell am Kasten `gpu-state` an.

**P14 `:else` liest nichts.** Folgt aus [[PURE-21]] (`proposed`), das der Bau für `Stored` baut: Was hinter `:else` liest, Zustand hat oder wirkt, meldet der Prüfer mit `E-FREI-01`, auch ein `(stored y)` hinter `:else` eines anderen `Stored`. [[NR-47]] fragt, welcher Code gilt, wo der Host eine Deklaration außerhalb eines Ticks auswertet, und der Host wertet `:else` beim Start aus. Die Stelle selbst hängt aber an keiner Antwort, weil [[PURE-21]] sie nennt:

| Antwort auf [[NR-47]] (Paket Restfragen, Karte 2) | `(stored a)` hinter `:else` |
| --- | --- |
| 1: `E-FREI-01` für alles, wo der Host auswertet | `E-FREI-01` |
| 2: `E-REIN-03` für Zustand und Wirkung, `E-FREI-01` für Gelesenes | `E-FREI-01` |
| 3: `E-REIN-03` für alles; „E-FREI-01 heißt dann nur die vier Stellen des vierten Punkts“, und `:else` an `Stored` ist eine davon | `E-FREI-01` |

Du hast am 15.12.2026 Antwort 1 gewählt (Pull Request 206, noch nicht auf `main`); P14 hängt daran nicht. Weil alle drei hier dasselbe geben, hält der Bau an dieser Stelle nicht an [[NR-47]] an; der Kasten `pure-places` in [[53-purity]] sagt dann, dass er die Stellen aus [[PURE-21]] ausnimmt. Für Zustand und Wirkung hinter `:else` gilt dasselbe unter den Antworten 1 und 3; unter Antwort 2 ebenso, solange das Paket Restfragen die Stellen aus [[PURE-21]] nicht mit meint, und so steht die Frage dort. `E-FREI-01` in Zeile 2:

```fuga
(Stored a :type Int :else 0)
(Stored b :type Int :else (stored a))
```

**P15 `Stored` und Swap über Module.** Das Paket Module fragt zurück, ob ein `Stored` den Namen seines Moduls trägt und was ein Swap als neuen Code zählt, wenn sich eine Datei ändert, die `use` einbindet. Empfehlung: Namen von `Stored` folgen der Karte F4 des Pakets Module. Unter ihrer Empfehlung A gilt: „Ein `Stored` ist eine Deklaration; sein Name ist im Programm eindeutig und braucht kein Modul.“ Dann ändert sich hier nichts, und ein `Stored`, das in ein anderes Modul wandert, behält seinen Inhalt; unter ihrer Antwort C ebenso. Unter ihrer Antwort B trüge der Name das Modul, und ein Umzug wäre eine Umbenennung, die `:was` braucht (N17). Wie das Segment „Operator“ einer Stelle nach N8 das Modul schreibt, gehört zu den Zuordnungshinweisen und damit nicht in dieses Paket (Abschnitt „Nicht in diesem Paket“); ohne Hinweis braucht die Zuordnung keine Stelle. Ein Swap gilt immer für die ganze Fassung, und „Eine Fassung ist der Stand der Quelltexte des Projekts, wie er bei einem Struktur-Swap eingereicht wurde.“ (N21b); eine geänderte Datei, die `use` einbindet, ist ein gewöhnlicher Swap. Wandert ein `defop` unverändert in ein anderes Modul, behält jede Instanz ihre Zellen: an einer Bindung über Schritt 3a, oder über 3c, wenn der Operator nun als ein anderer gilt („Bleibt an einer Bindung auf beiden Seiten genau eine Instanz übrig, ist es dieselbe, auch wenn der Operator anders heißt“); Aufrufe ohne Bindung über den unveränderten Aufruf (3b). Sein Code ist unverändert, solange seine Namen dasselbe meinen; meint ein Name im Körper nach dem Umzug einen anderen `defop` (Karte F1 des Pakets Module), hat der Swap etwas geändert, das er aufruft (kern 7 Nr. 19).

**P16 `tick-dt` im Lauf nach dem Swap.** N6 sagt vom Lauf eines geänderten Körpers nach dem Swap: „Er sieht das aufgelaufene `tick-dt`; die Summe läuft weiter.“ Empfehlung: Der Lauf nach dem Swap sieht die Summe seit dem letzten Lauf, und er setzt sie nicht zurück; der nächste Lauf auf seine Bedingung sieht die Summe seit dem letzten Lauf auf seine Bedingung. Grund: „läuft weiter“ sagt, dass die Summe nicht neu beginnt, und so hängt, was der Körper beim nächsten Mal rechnet, nicht daran, ob dazwischen ein Swap war. Die andere Lesart wäre: Der Lauf nach dem Swap zählt als letzter Lauf, und die Summe beginnt danach neu. Ich halte das nicht für zweifelhaft genug für eine Karte; wenn du es anders siehst, bekommt es eine. Von Hand, in einer Island mit `:tick 4` (Schritt 0.25): Der Körper `tick-dt` läuft in Tick 1 und wieder in Tick 5; Fassung B nach Tick 3 schreibt `(* 2.0 tick-dt)`. Er läuft in Tick 4 einmal und gibt 2 × 0.75 = 1.5, in Tick 5 2 × 1.0 = 2.0; unter der anderen Lesart in Tick 5 2 × 0.25 = 0.5.

## Folgerungen zum Bestätigen

**Z1 Lesen im Tick.** `(stored x)` hat den Typ T und ist im Tick fest (kern 1.3, Nachtrag); `wert` in `(Save x wert)` und hinter `:else` hat den Typ T, sonst `E-TYP-09` (Pull Request 191). `Save` hat den Typ `Unit`, wie [[EFFECT-19]] es für `send`, `output` und `emit` sagt, und steht, wo Wirkungen stehen dürfen ([[EFFECT-01]], [[EFFECT-18]]).

**Z2 Ein Startwert darf `Stored` lesen.** Der Startwert eines `prev` darf lesen ([[PREV-06]], kern 4.2 Nr. 1: „Quellen sind erlaubt“; das Paket Islands sagt es für `:init` am Leser: „rein, Lesen erlaubt“, [[PORT-31]]). So zählt SZ-05 seine Besucher über Neustarts: `heute (+ (prev heute (stored besucher)) (if neu 1 0))`. Weil der Startwert faul ist, liest er `(stored besucher)` nur im ersten Tick und nach einem Reset.

**Z3 Neustart ohne `:resume`.** Ohne `:resume` beginnt eine Island, die nicht exakt ist, nach einem Neustart wie beim ersten Start: jede Zelle mit ihrem Startwert, `(entered?)` auf oberster Ebene wahr; `Stored` behält seinen Inhalt. Quelle: NE 6.2, Fall 10, „Stromausfall: Start wie immer; `Stored` und `:resume` sind da.“ Für eine exakte Island sagt es F3. `main` hat keinen Kopf ([[ISLAND-15]]: „Eine Island heißt nicht `main` oder `system`“) und damit kein `:resume`: Sie beginnt nach jedem Neustart wie beim ersten Start. Eine Nachricht aus dem alten Lauf kommt im neuen nicht an.

**Z4 Wiederaufnahme.** Mit `:resume true` rechnet eine Island nach einem Neustart weiter, als hätte sie nach ihrem letzten gerechneten Tick nicht angehalten: Jede Zelle hat ihren Wert, jeder Kontext sein Bit, ein Startwert wird nicht noch einmal gelesen („ein Snapshot schlägt `Stored`“, kern 4.2 Nr. 4; E6: „Snapshot schlägt `Stored` (folgt aus der Faulheit).“), und `(entered?)` auf oberster Ebene ist falsch ([[ENTER-03]]). Ticks, die dabei nachgespielt werden, führen keine Wirkung aus (N19 Punkt 3); `Save` ist davon ausgenommen: „`Save` ist kein Fall davon: `Stored` ist Host-Zustand (E16 Regel 1).“ (N19 Punkt 4). Im Modell heißt das: Der Inhalt der `Stored` nach dem Neustart ist der, den der vorige Lauf hinterlassen hat, und ein nachgespielter Tick schreibt dasselbe noch einmal oder nichts („Ein `Save` aus einer nicht exakten Island wird nicht zurückgenommen.“). Ein Start mit geändertem Programm ist „erst Nachspielen und dann ein Swap beim Start“ (N12 Punkt 3); ohne `:resume` gibt es nichts nachzuspielen, und die neue Fassung beginnt wie beim ersten Start. GPU-Zustand nimmt das Modell nicht wieder auf („GPU-Zustand auf Wunsch“; Kasten `gpu-state`, siehe „Nicht in diesem Paket“).

Beispiel, SZ-05 verkleinert: Die Island zählt in jedem Tick einen Besucher, speichert nur in ihren ersten beiden Ticks und sendet `heute` und `(entered?)` (von Hand nach Z3, Z4 und F1 A):

```fuga
(Stored besucher :type Int :else 0)

(defisland logik :tick 1 :resume true
  :out [(zahl Int :init 0) (frisch Bool :init false)]
  (let [t     (+ (prev t 0) 1)
        heute (+ (prev heute (stored besucher)) 1)]
    (when (< t 3) (Save besucher heute))
    (send (entered?) -> frisch)
    (send heute -> zahl)))
;; === restart 3
```

| | Lauf 1, Tick 1 bis 3 | `besucher` danach | Lauf 2, Tick 1 und 2 | `besucher` danach |
| --- | --- | --- | --- | --- |
| mit `:resume true` | `zahl` 1, 2, 3; `frisch` wahr, falsch, falsch | 2 | `zahl` 4, 5; `frisch` falsch, falsch | 2 |
| ohne `:resume` | dasselbe | 2 | `zahl` 3, 4; `frisch` wahr, falsch | 4 |

Mit `:resume` zählt `t` in Lauf 2 weiter (4, 5), also speichert die Island dort nicht; ohne `:resume` beginnt `t` bei 1, `heute` beim gespeicherten Wert 2, und die ersten beiden Ticks speichern 3 und 4.

**Z5 Ein geänderter Startwert.** E6: „Ein geänderter Startwert wirkt im Betrieb nicht von selbst.“ kern 4.2 Nr. 5 sagt denselben ersten Satz und fügt an, „der Plan nennt ihn, und es gibt die Aktion "Zustand neu starten" (E6)“; E6 selbst sagt: „Der Swap-Bericht nennt ihn; die Aktion "Zustand neu starten" (Zelle oder Region) gibt es im Editor und über MCP, in `:exact`-Islands als Befehl im Journal.“ Wo die beiden abweichen, gilt E6 (Vorrede von `kern.md`). Regel wird hier nur der erste Satz; Bericht und Aktion (heute „Zustand zurücksetzen“, N23) gehören zum Ablauf eines Swaps. Im Modell: Der Swap ordnet die Zelle zu, und sie behält ihren Wert; ein Start ohne `:resume` nimmt den neuen Startwert, ein Start mit `:resume` nicht (Z4). Beispiel, `(prev n 0)` wird nach Tick 3 zu `(prev n 100)` (beide Zeilen nachgerechnet):

```fuga
(let [n (+ (prev n 0) 1)]
  n)
;; === swap 3
(let [n (+ (prev n 100) 1)]
  n)
```

| | Tick 1 bis 3 | danach |
| --- | --- | --- |
| `;; === swap 3` wie oben | 1, 2, 3 | 4, 5, 6 |
| `;; === restart 3` an derselben Stelle | 1, 2, 3 | Lauf 2: 101, 102, 103 |

**Z6 Vier Zusagen aus N1.** Aus den Invarianten in N1, die das Modell zeigen kann, werden Zusagen (`docs/spec/80-guarantees/`):

- ZS-26 Null-Swap (Invariante 1, Satz 1): „Ein Swap auf dieselbe oder eine gleichbedeutende Fassung (anders formatiert, `|>` statt verschachtelt, andere Kommentare) ändert weder Zustand noch Ausgabe.“ Prüfbar an jedem kleinen Programm: Der Swap von `p` auf `p` nach Tick k gibt dieselben Werte wie `p` allein.
- ZS-27 Frisch gleich (Invariante 2): „Was ein Swap nicht zuordnet, beginnt wie bei einem frischen Start (Startwert, Eintritt). Ein Swap, der nichts zuordnet, liefert dasselbe wie ein Start der neuen Fassung.“
- ZS-28 Hin und zurück (Invariante 7): „Von A nach B und zurück nach A ist jede Zelle wieder dieselbe, die es auf beiden Seiten gab.“
- ZS-29 Wiederaufnahme gleich: Ein Lauf mit Neustart nach k Ticks gibt in einer Island mit `:resume true`, die nichts von außerhalb liest, dieselben Werte und Wirkungen wie ein Lauf ohne Neustart, außer den Wirkungen nachgespielter Ticks. Das ist Invariante 3 („Snapshot, Journal und die Folge der Fassungen ergeben in `:exact`-Islands denselben Zustand wie die Sitzung.“) für eine Island, die nicht exakt ist und ihr Journal für sich führt, zusammen mit kern 4.2 Nr. 4 („CPU-Zustand zugesichert“); in eigenen Worten.

ZS-26 lässt sich an den kleinen Programmen prüfen (ADR-0048), sobald der Treiber einen Swap rechnen kann. ZS-29 braucht eine Island mit `:resume true`; `main` hat keinen Kopf, also prüfen es bis auf Weiteres Beispiele, und ein Treiber, der kleine Programme in eine solche Island stellt, ist Folgearbeit. ZS-27 und ZS-28 brauchen zwei Fassungen und bleiben bei Beispielen, bis ein Treiber Paare von Fassungen baut (Folgearbeit). Invariante 4 (ein Probelauf stört nicht) und 6 (Kein stiller Verlust, mit dem Plan) gehören zum Ablauf des Swaps, Invariante 8 zu den Ressourcen; Invariante 5 wird Regel N32, Satz 2 von Invariante 1 Regel N33.

**Z7 Zuordnung.** N2 bis N5 werden Regeln in einem neuen Kapitel `69-swap`, Schritt für Schritt, im Wortlaut (N34 bis N44). Sie gelten „für Text von außen und über Fassungen; innerhalb einer Sitzung trägt der Handle (W1)“; das Modell kennt keine Handles, es ordnet immer zwei Texte zu. Das Modell baut die Schritte 2, 3, 4 und 6. Schritt 1 (Zuordnungshinweise) hält am Kasten `hints`, Schritt 5 betrifft nur flüchtige Zellen, also Werte auf der GPU (B1 Regel 1), und hält mit dem Satz „Flüchtiges beginnt neu.“ aus Schritt 6 am Kasten `gpu-state`; eine Zelle, deren Typ sich ändert, hält am Kasten `shapes` (E17). Alle drei sind Teile außerhalb des Pakets. Dazu Invariante 1, Satz 2: „Eine reine Wertänderung ändert keine Zelle (W8).“ Gemeint ist der Swap selbst: Er lässt jede Zelle, wie sie ist, und was danach gerechnet wird, rechnet mit den neuen Werten. Dass ein `every-when`-Körper nach einer Wertänderung einmal läuft (N6 Satz 4), ist eine Rechnung im ersten Tick danach; W8 hat den Satz dafür selbst berichtigt: „"berührt keine Zelle" galt nicht für Show-Daten und nicht für `every-when` (jetzt Regeln 2, 3, 5)“. Beispiele, alle nachgerechnet, wo nichts anderes steht (Abschnitt „Belege“):

- *Wert geändert, Zelle bleibt* (Invariante 1 Satz 2, Schritt 4a). `(+ (prev n 0) 1)` wird nach Tick 3 zu `(+ (prev n 0) 2)`: 1, 2, 3, 5, 7, 9. Ein Start der neuen Fassung gäbe 2, 4, 6.
- *Neue Zelle beginnt frisch* (Schritt 6, ZS-27). Fassung B bindet dazu `m (+ (prev m 0) 10)` und gibt `(+ n m)`: 1, 2, 3, 14, 25, 36.
- *Ein `if` um die Stelle* (Schritt 4b). `a (+ (prev a 0) 1)` steht in Fassung B in einem Zweig, `(if (< t 100) (let [a (+ (prev a 0) 1)] a) 0)`: Der Name ist auf beiden Seiten eindeutig, die Zelle bleibt: 1, 2, 3, 4, 5, 6.
- *Umbenannte Bindung* (Schritt 6). `n` heißt in Fassung B `zahl`: Das ordnet niemand von selbst zu („Bewusst nicht von selbst zugeordnet: eine Zelle, die in einen neuen Operator herausgezogen wird (A4), eine umbenannte Bindung, eine umbenannte und zugleich geänderte Zelle (`dots` in `20b`).“). Mit `;; === swap 3` wird der Swap abgelehnt, und Fassung A läuft weiter: 1, 2, 3, 4, 5, 6 (P13). Mit `;; === swap 3 confirm` beginnt `zahl` neu: 1, 2, 3, 1, 2, 3.
- *Operator mit Zustand an seiner Bindung* (Schritt 3a). `(defop schritte [(d Int)] -> Int (let [n (+ (prev n 0) d)] n))`, gebunden als `s (schritte 1)`; Fassung B ändert den Körper zu `(+ (prev n 0) (* 2 d))`: Die Instanz an `s` bleibt, ihre Zelle `n` auch: 1, 2, 3, 5, 7, 9. Heißt der Operator in Fassung B `zaehle` und steht an `s` auf beiden Seiten nur eine Instanz, ist es dieselbe (Schritt 3c; von Hand).
- *Zwei Aufrufe ohne Bindung* (Schritt 3b). Fassung A: `(+ (schritte 1) (schritte 10))`, Fassung B: `(+ (schritte 10) (schritte 1))`. Literale zählen nicht, also unterscheidet der Aufruf die beiden nicht, und es zählt die Reihenfolge: Der erste Aufruf in B bekommt die Zelle des ersten in A. Nach Tick 3 hält der erste 3, der zweite 30; danach 13 + 31 = 44, dann 55, 66. Werte: 11, 22, 33, 44, 55, 66. Das ist der Satz aus B4, so wie er entschieden ist; wer die Zellen mit den Aufrufen tauschen will, bindet sie an Namen.
- *Elemente über ihren Schlüssel* (Schritt 3). `(for-each [x [1 2 3] :key x] (let [c (+ (prev c 0) x)] c))`, Fassung B rechnet `(* 2 x)` statt `x`, Swap nach Tick 2: [1|2|3], [2|4|6], [4|8|12], [6|12|18]. Bei gleichen Schlüsseln zählt der Rang ([[EACH-29]]).
- *Island über ihren Namen* (Schritt 2). Heißt die Island `zaehler` in Fassung B `zaehlwerk`, ist es eine neue Island; ihre Zellen beginnen neu, und die von `zaehler` sind ein Verlust (P13; von Hand).
- *Zweig eines `match`* (Schritt 4a): Die Stelle enthält den Fall, nicht seine Position. Vertauscht Fassung B die Zweige `((Hell) …)` und `((Dunkel) …)`, behält jeder Fall seine Zellen (von Hand).

**Z8 Eintritt beim Swap.** E16 Regel 6 wird in 46-entered drei Regeln: „`entered?` ist eine Zelle.“, „Zugeordneter Kontext: kein Eintritt.“ und „Neuer Kontext: Eintritt.“; der Kasten `swap-entry` geht. Was neu geschriebenes `(entered?)` tut, sagt F4. Beispiel (nachgerechnet): Fassung A `(let [t (+ (prev t 0) 1)] (if (< 2 t) (if (entered?) 100 t) 0))` gibt 0, 0, 100, 4, 5, 6. Ändert Fassung B nach Tick 4 nur `100` zu `200`, bleibt der Zweig zugeordnet und tritt nicht ein: 0, 0, 100, 4, 5, 6. „Aus der Ablage zurück“ gehört mit den Ständen zum Ablauf des Swaps. Der Kasten `resume-entry` geht mit Z4.

**Z9 `every-when` und kern 7 Nr. 19.** N6 wird Regel in 44-every-when, im Wortlaut, je Satz eine Regel; was „geändert“ heißt, sagt F5, und wie die Summe von `tick-dt` weiterläuft, P16. Die drei Sätze von kern 7 Nr. 19 werden Regeln in `69-swap`: Satz 1 (wann ein Swap als Änderung zählt) zeigt sich im Modell an `every-when`. Satz 2 („Was der Swap nicht berührt und was die Zuordnung wiederfindet, bleibt stehen; was die alte Fassung hielt, bleibt bis zum Ende der Bewährungszeit.“) zeigt sich nur in Werten, die gleich bleiben, weil das Modell immer neu rechnet („Gehalten gleich“, NF Schritt 3 Punkt 1); seine zweite Hälfte hält am Kasten `probation` (Ablauf eines Swaps). Satz 3 („`:const` gibt es nicht“) heißt, dass `:const` nirgends eine Angabe ist und, wo Angaben geprüft werden, `E-FORM-03` bekommt.

## Wortlaut der neuen Sätze

Kapitel `65-stored` (Speichern und Neustart, Präfix `STORE`), Kapitel `69-swap` (Swap, Präfix `SWAP`) und die übrigen Kapitel mit der nächsten freien Nummer beim Bau. Wo ein Satz entschiedenen Text zitiert, steht er im Wortlaut der Quelle, ohne die Klammer mit ihren Kennungen und mit den Wörtern aus N23, wo die Quelle noch die alten hat. Jeder Satz ist eine Regel und hat ein Beispiel mit seinem Ergebnis; die Beispiele schreiben Neustart und Swap wie T1 A und rechnen nach den Empfehlungen. Wo ein Wert mit `spec.py run` nachgerechnet ist, steht es im Abschnitt „Belege“; die übrigen sind von Hand.

`Stored` (65-stored):

- N1 (kern 4.2 Nr. 3, Satz 1) `(Stored x :type T :else wert)` ist ein getypter Speicherplatz des Hosts; gelesen wird mit `(stored x)`, geschrieben mit der Wirkung `(Save x wert)`. Beispiel: `(Stored n :type Int :else 0)` und `(stored n)` geben 0, 0, 0.
- N2 (kern 4.2 Nr. 3, Satz 2; Kasten `journal` aus Pull Request 165) In `:exact`-Islands steht jede Änderung im Journal. Beispiel: eine Island mit `:replicate :exact`, die `(Save n k)` schreibt, hält am Kasten `journal` an.
- N3 (F1 A) In der Island, die in `x` speichert, gibt `(stored x)` den Inhalt, den ihr letztes `Save` vor diesem Tick hinterlassen hat, und davor den Inhalt beim Start. Beispiel: das erste Beispiel in F1, 0, 1, 2, nach dem Neustart 3, 4, 5.
- N4 (F1 A) Eine andere Island sieht ein `Save` ab ihrem ersten Tick, dem eine Nachricht aus dem speichernden Tick zugestellt wäre, und davor den Inhalt beim Start. Beispiel: das zweite Beispiel in F1, `lies` sendet 0, 1, 2.
- N5 (P8) Speichert ein Tick mehrmals in dasselbe `Stored`, gilt das letzte `Save` in der Folge seiner Wirkungen. Beispiel: `(Stored n :type Int :else 0)` und `(let [v (stored n)] (Save n 1) (Save n 2) v)` geben 0, 2, 2.
- N6 (P9) In ein `Stored` speichert höchstens eine Island; speichern zwei, meldet der Prüfer `E-SPEICHER-03`. Beispiel: schreibt im zweiten Beispiel aus F1 auch `lies` ein `(Save n 0)`, meldet der Prüfer `E-SPEICHER-03` an der Zeile dieses `Save`.
- N7 (F2 A) Ein `Stored` hält jeden Wert, der auf der CPU liegt, außer `Events`; jeden anderen Typ hinter `:type` meldet der Prüfer mit `E-SPEICHER-01`. Beispiel: die Tabelle in F2, Spalte A; `(Stored klicks :type (Events Unit) :else [])` gibt `E-SPEICHER-01` in Zeile 1.
- N8 (NF Schritt 1, Vorgabe aus ND; Code wie [[FN-27]]) Ein Funktionstyp hinter `:type` eines `Stored` ist `E-FUNKTION-02`. Beispiel: `(Stored regel :type (Fn [Int] Int) :else (fn [x] x))` gibt `E-FUNKTION-02` in Zeile 1.
- N9 (P1) An jedem `Stored` stehen `:type` und `:else`; fehlt eines, meldet der Prüfer `E-FORM-03`. Beispiel: `(Stored n :type Int)` gibt `E-FORM-03` in Zeile 1, `(Stored n :else 0)` ebenso.
- N10 (P2) `:file` nennt mit einem String-Literal die Datei im Datenordner des Projekts; ohne `:file` wählt der Host sie. Beispiel: `(Stored n :file "zahl.fuga" :type Int :else 0)` und `(stored n)` geben 0, 0; mit `:file 3` gibt es `E-FORM-03` in Zeile 1.
- N11 (P5) Eine andere Angabe als `:type`, `:else`, `:file` und `:was` und eine Angabe zum zweiten Mal meldet der Prüfer mit `E-FORM-03`. Beispiel: `(Stored n :type Int :else 0 :const true)` und `(Stored n :type Int :type Int :else 0)` geben je `E-FORM-03` in Zeile 1.
- N12 (P6) Zwei `Stored` mit demselben Namen meldet der Prüfer mit `E-NAME-02` am zweiten. Beispiel: `(Stored n :type Int :else 0)` in Zeile 1 und `(Stored n :type Float :else 0.0)` in Zeile 2 geben `E-NAME-02` in Zeile 2.
- N13 (P7) Hinter `stored` und als erstes Argument von `Save` steht der Name eines `Stored`; sonst meldet der Prüfer `E-SPEICHER-02`. Beispiel: `(stored m)` ohne `Stored` namens `m` gibt `E-SPEICHER-02` in Zeile 1, ebenso `(Save 3 1)`.
- N14 (Z1) `(stored x)` hat den Typ T, und `wert` hat in `(Save x wert)` und hinter `:else` den Typ T. Beispiel: `(Stored n :type Int :else 0)` und `(Save n 1.5)` geben `E-TYP-09` in Zeile 2; `(Stored n :type Int :else 0.5)` gibt `E-TYP-09` in Zeile 1.
- N15 (Z1, Auslegung wie [[EFFECT-19]]) `Save` hat den Typ `Unit`. Beispiel: `(Stored n :type Int :else 0)` und `(let [a 2] (Save n a) a)` sind sauber und geben 2, 2 ([[LET-12]]).
- N16 (E17 Regel 11, Satz 1) `:else` gilt nur bei "nicht vorhanden". Beispiel: `(Stored n :type Int :else 0)` und `(let [v (stored n)] (Save n 5) v)` mit `;; === restart 1` geben 0 in Lauf 1 und 5 in Lauf 2, nicht 0.
- N17 (E17 Regel 11, Satz 3) Umbenannter `Stored`-Name braucht `:was`; der Compiler meldet, wenn ein `Stored`-Name verschwindet und ein neuer mit gleichem Typ auftaucht. Beispiel: unter N18 und N19.
- N18 (P3) `:was` nennt in einem Vektor frühere Namen; ist unter dem Namen nichts vorhanden, gilt der Inhalt unter dem ersten früheren Namen, unter dem etwas vorhanden ist. Beispiel, gibt 0 in Lauf 1 und 7 in Lauf 2:

  ```fuga
  (Stored besucher :type Int :else 0)
  (let [v (stored besucher)]
    (Save besucher 7)
    v)
  ;; === restart 1
  (Stored besuche :type Int :else 0 :was [besucher])
  (stored besuche)
  ```

- N19 (P4) Verschwindet zwischen zwei Fassungen ein `Stored` und kommt eines mit anderem Namen und gleichem Typ ohne `:was` dazu, meldet der Prüfer am neuen `W-SPEICHER-01`. Beispiel: dasselbe Programm ohne `:was [besucher]` gibt `W-SPEICHER-01` in Zeile 6 und 0 in Lauf 1 und in Lauf 2.
- N20 (P10) Was ein `Save` schreibt, liest `(stored x)` nach einem Neustart bitgleich. Beispiel: `(Stored x :type Float :else 0.0)` und `(let [v (stored x)] (Save x 0.625) v)` mit `;; === restart 1` geben 0.0 in Lauf 1 und 0.625 in Lauf 2.

Neustart (65-stored):

- N21 (Z3; den Einschub über exakte Islands nur unter F3 A) Ohne `:resume` beginnt eine Island, die nicht exakt ist, nach einem Neustart wie beim ersten Start; `Stored` behält seinen Inhalt. Beispiel: `(let [n (+ (prev n 0) 1)] n)` mit `;; === restart 3` gibt 1, 2, 3 und in Lauf 2 1, 2; die Island in Z4 ohne `:resume`.
- N22 (kern 4.2 Nr. 4; GPU-Zustand am Kasten `gpu-state`) `:resume true` an der Island: Start aus Snapshot und Journal; CPU-Zustand zugesichert, GPU-Zustand auf Wunsch; ein Snapshot schlägt `Stored`. Beispiel: die Island in Z4 mit `:resume true`: `zahl` 4, 5 in Lauf 2, obwohl `besucher` 2 hält.
- N23 (Z4, Auslegung von N22 für das Modell) Mit `:resume true` rechnet eine Island nach einem Neustart weiter, als hätte sie nach ihrem letzten gerechneten Tick nicht angehalten. Beispiel: die Island in F3 mit `:resume true` sendet 1, 2, 3 und in Lauf 2 4, 5.
- N24 (F3 A) Eine exakte Island nimmt nach einem Neustart auch ohne `:resume` aus Snapshot und Journal wieder auf. Beispiel: die Island in F3, Zeile A.
- N25 (P12) Hinter `:resume` steht `true` oder `false`; `:resume false` gilt wie keine Angabe. Beispiel: die Island in Z4 mit `:resume false` gibt in Lauf 2 `zahl` 3, 4; mit `:resume 1` gibt sie `E-FORM-03` an ihrem Kopf.
- N26 (P11) Im ersten Tick nach einer Wiederaufnahme ist `tick-dt` ein Schritt des Takts der Island. Beispiel: eine Island mit `:tick 4 :resume true`, die `tick-dt` sendet, sendet in Lauf 2 0.25 wie in jedem anderen Tick, gleich wie lange der Host stand.
- N27 (N19 Punkt 3, Satz 1; „wiedergegeben“, „Zurückspulen“ und „Wiedergabe“ getauscht nach N23; das Modell kennt davon nur `:resume`, die übrigen Fälle gehören zum Ablauf des Swaps) Wird ein Tick nachgespielt (Swap zurücknehmen, Rückfall, Nachzügler, `:resume`), wird nichts ausgeführt, auch nicht, was das Replay anders rechnet als das Original. Beispiel: Die Island in Z4 mit `:resume true` sendet in Lauf 2 nur in den Ticks 4 und 5; was sie bis Tick 3 gesendet hat, sendet sie nicht noch einmal.
- N28 (N19 Punkt 4, Satz 1) `Save` ist kein Fall davon: `Stored` ist Host-Zustand. Beispiel: In der Island in Z4 mit `:resume true` hält `besucher` nach dem Neustart 2, wie der erste Lauf es hinterließ.
- N29 (N12 Punkt 3, Satz 1) Ein Start mit geändertem Programm ist erst Nachspielen und dann ein Swap beim Start. Beispiel: Die Island aus F3 mit `:resume true`, ohne `:replicate :exact`, wird in Lauf 2 zu `(send (* 10 k) -> n)`: Sie sendet 40, 50; `k` ist zugeordnet und hält 3.
- N30 (N12 Punkt 3, Satz 2) Fehlt dabei eine Bestätigung, läuft die letzte bewährte Fassung. Beispiel: Heißt `k` in derselben Island in Lauf 2 `zahl`, ohne `confirm` an der Trennzeile, läuft die Fassung aus Lauf 1 weiter und sendet 4, 5; mit `;; === restart 3 confirm` läuft die neue, und `zahl` beginnt neu: 1, 2.
- N31 (E6 und kern 4.2 Nr. 5, je der erste Satz) Ein geänderter Startwert wirkt im Betrieb nicht von selbst. Beispiel: Z5, nach dem Swap 4, 5, 6.

Swap (69-swap):

- N32 (N1 Invariante 5, ohne den Satz zur Außenwelt) Für Programm und Zustand gilt ein Swap ganz oder gar nicht; eine Ablehnung ändert nichts. Beispiel: die umbenannte Bindung in Z7 ohne `confirm`: Fassung A läuft weiter, 1, 2, 3, 4, 5, 6, und keine Zelle bekommt etwas aus Fassung B.
- N33 (N1 Invariante 1, Satz 2) Eine reine Wertänderung ändert keine Zelle. Beispiel: Z7, *Wert geändert*: Nach dem Swap hält `n` 3, dann 5, 7, 9.
- N34 (N2 bis N5, Schritt 2) Islands über ihren Namen. Beispiel: Z7, *Island über ihren Namen*.
- N35 (Schritt 3a) Instanzen von Operatoren mit Zustand, von außen nach innen: (a) gleiche Bindung und gleicher Operator. Beispiel: Z7, *Operator mit Zustand an seiner Bindung*, 1, 2, 3, 5, 7, 9.
- N36 (Schritt 3b) (b) Unterscheidet sie nur eine Nummer (mehrere gleiche an einer Bindung, oder Aufrufe ohne Bindung): erst über den unveränderten Aufruf, Wert-Literale nicht mitgezählt, dann über die Reihenfolge der übrigen. Beispiel: Z7, *Zwei Aufrufe ohne Bindung*, 11, 22, 33, 44, 55, 66.
- N37 (Schritt 3c) (c) Bleibt an einer Bindung auf beiden Seiten genau eine Instanz übrig, ist es dieselbe, auch wenn der Operator anders heißt. Beispiel: `schritte` heißt in Fassung B `zaehle`, sonst gleich: 1, 2, 3, 4, 5, 6.
- N38 (Schritt 3, letzter Satz) Elemente eines `for-each` über ihren Schlüssel. Beispiel: Z7, *Elemente über ihren Schlüssel*.
- N39 (Schritt 4, Satz 1) Zellen innerhalb eines zugeordneten Körpers: (a) gleiche Stelle. Beispiel: Z7, *Wert geändert*.
- N40 (Schritt 4, Satz 2) Die Stelle enthält den Zweig immer; der Zweig eines `match` ist sein Fall, nicht seine Position. Beispiel: Z7, *Zweig eines `match`*: Steht im Fall `Hell` die Zelle `h (+ (prev h 0) 1)`, und vertauscht Fassung B die Zweige, zählt `h` weiter, wo es stand.
- N41 (Schritt 4, Satz 3) (b) Gleicher Name bei anderem Zweig, wenn der Name im Körper auf beiden Seiten eindeutig ist. Beispiel: Z7, *Ein `if` um die Stelle*, 1, 2, 3, 4, 5, 6.
- N42 (Schritt 4, Satz 4; Kasten `shapes`) In beiden Fällen nur bei verträglichem Typ, sonst entscheidet E17. Beispiel: `n (+ (prev n 0) 1)` wird nach Tick 3 zu `n (+ (prev n 0.0) 1.0)`: Das Modell hält am Kasten `shapes` an.
- N43 (Schritt 6, Satz 1, ohne den Teil zum Plan) Nicht Flüchtiges ist ein Verlust und braucht eine Bestätigung. Beispiel: Z7, *Umbenannte Bindung*.
- N44 (Schritt 6, Satz 3) Neue Zellen beginnen mit ihrem Startwert. Beispiel: Z7, *Neue Zelle beginnt frisch*, 1, 2, 3, 14, 25, 36.
- N45 (P13) Ein Swap mit einem Verlust, der nicht bestätigt ist, wird abgelehnt. Beispiel: Z7, *Umbenannte Bindung* ohne `confirm`, 1, 2, 3, 4, 5, 6.
- N46 (kern 7 Nr. 19, Satz 1) Ein Swap zählt für einen Ausdruck nur dann als Änderung, wenn er dessen Code ändert (den Ausdruck oder etwas, das er aufruft) oder einen seiner Eingänge. Beispiel: das Beispiel in F5; unter A läuft der Körper in Tick 3 nicht.
- N47 (kern 7 Nr. 19, Satz 2; die zweite Hälfte am Kasten `probation`) Was der Swap nicht berührt und was die Zuordnung wiederfindet, bleibt stehen; was die alte Fassung hielt, bleibt bis zum Ende der Bewährungszeit. Beispiel: Z7, *Ein `if` um die Stelle*: `a` steht nach dem Swap auf 3 und zählt weiter.
- N48 (kern 7 Nr. 19, Satz 3) `:const` gibt es nicht; gebacken wird beim Export. Beispiel: wie N11, `:const true` an `Stored` gibt `E-FORM-03`; ebenso am Kopf einer Island ([[ISLAND-14]]).

In 46-entered und 44-every-when:

- N49 (E16 Regel 6, Satz 1) `entered?` ist eine Zelle. Beispiel: Löscht ein Swap einen Zweig, der schon lief, verliert er mit ihm sein Bit (B1 Regel 2); ohne `confirm` wird er abgelehnt.
- N50 (E16 Regel 6, Satz 2) Zugeordneter Kontext: kein Eintritt. Beispiel: Z8, 0, 0, 100, 4, 5, 6.
- N51 (E16 Regel 6, Satz 3) Neuer Kontext: Eintritt. Beispiel: F4, der neue Zweig `(if (< 3 t) (if (entered?) 100 t) t)`, 1, 2, 3, 100, 5, 6.
- N52 (F4 B) Ein `(entered?)`, das ein Swap in einen zugeordneten Kontext schreibt, liest das Bit dieses Kontexts. Beispiel: F4, Zeile B, 1, 2, 3, 4, 5.
- N53 (N6, Satz 1) Nach einem Swap läuft ein geänderter `every-when`-Körper einmal, wenn er rein ist. Beispiel: F5, der Körper `(* 2 x)`, 10, 10, 60, 60, 100, 100.
- N54 (N6, Satz 2) Er sieht das aufgelaufene `tick-dt`; die Summe läuft weiter. Beispiel: P16, 1.5 in Tick 4, 2.0 in Tick 5.
- N55 (N6, Satz 3) Ein Körper mit Zustand oder `send` wartet auf seine Bedingung. Beispiel: Ein Körper `(let [c (+ (prev c 0) 1)] (* c x))` statt `x` in F5, der nach Tick 2 zu `(* c (+ x 1))` wird, läuft in Tick 3 nicht; er gibt 10, 10, 10, 10, 102, 102.
- N56 (N6, Satz 4) Dasselbe gilt für eine Wertänderung im Körper. Beispiel: F5, `(+ x 0)` zu `(+ x 1)`, 10, 10, 31, 31, 51, 51.
- N57 (F5 A) Ein `every-when`-Körper ist nach einem Swap geändert, wenn der Swap seinen Code ändert: ihn selbst, seine Literale oder etwas, das er aufruft. Beispiel: F5, Zeile A, 10, 10, 10, 10, 25, 25.

Dazu die Zusagen ZS-26 bis ZS-29 (Z6), im Wortlaut von N1 (ZS-29 in eigenen Worten, siehe dort), und für die Werkzeuge der Satz von T1 in ADR-0076: „Ein Beispiel mit Neustart oder Swap steht in einem Block; eine Zeile `;; === restart k` oder `;; === swap k` sagt, dass nach dem Tick k der Host neu startet oder der Swap auf die Fassung darunter geschieht.“ (unter T1 A; das ist ein Vorschlag, kein entschiedener Text).

**Neue Codes**: `E-SPEICHER-01` (Typ, den ein `Stored` nicht halten kann), `E-SPEICHER-02` (`stored` oder `Save` nennt kein `Stored`), `E-SPEICHER-03` (zwei Islands speichern in dasselbe `Stored`), `W-SPEICHER-01` (ein `Stored`-Name verschwindet, einer mit gleichem Typ kommt dazu). Die übrigen Befunde haben schon einen Code: `E-FORM-03`, `E-NAME-02`, `E-TYP-09`, `E-FUNKTION-02`, `E-FREI-01`.

**Neue Kästen**, alle für Teile außerhalb des Pakets (ADR-0043 Satz 6; der Abschnitt „Nicht in diesem Paket“ nennt, wohin sie gehören): `hints` (Zuordnungshinweise), `gpu-state` (Zustand auf der GPU bei Swap und Wiederaufnahme), `shapes` (Gestalt, E17), `probation` (Bewährungszeit). Die Kästen `swap-entry` und `resume-entry` in 46-entered gehen.

## Was der Bau rechnet

Nach dem Bau rechnet das Modell jedes Beispiel oben selbst, außer:

- Zuordnungshinweise: `:was` an einer Bindung oder einem `defop`, `:keep`, `Moved`, `Keep` halten am Kasten `hints`. Wo `:was` und `:keep` an einer Bindung eines `let` stehen, sagt kein Text; N8 sagt nur „an einer Definition“, und die Stelle in `Moved` und `Keep` hat eine „Vorläufige Schreibweise“: „Die endgültige Zeichenfolge legt Stufe 0 am Testkorpus aus Fassungspaaren fest.“ `:was` an `Stored` baut das Paket (P3).
- Eine Zelle, deren Typ sich beim Swap ändert, und ein `Stored`, dessen Typ sich zwischen zwei Läufen ändert: Kasten `shapes` (E17).
- Zellen auf der GPU beim Swap und bei der Wiederaufnahme, auch „Flüchtiges beginnt neu.“: Kasten `gpu-state`.
- Die Bewährungszeit (zweite Hälfte von N47): Kasten `probation`.
- Das Journal einer exakten Island und `Save` in ihr (N2): weiter Kasten `journal` (Pull Request 165); unter F3 A rechnet das Modell die Wiederaufnahme einer exakten Island trotzdem, weil sie ohne Eingang von außen dasselbe ergibt wie ein Lauf ohne Neustart (ZS-29).
- Ein `Stored`, das nicht auf oberster Ebene steht: Kasten `library`, wie jede Deklaration dort (Pull Request 165, [[61-ports]]).
- Typen der Bibliothek hinter `:type` (`Vec2`, `Color`, `StrokeId`): Kasten `library`, bis NM sie nennt.

## Nicht in diesem Paket

| Punkt | Wohin | Grund |
| --- | --- | --- |
| Ablauf eines Swaps: Plan und Bericht (auch was kern 4.2 Nr. 5 und E6 über einen geänderten Startwert anfügen, und der Teil von Schritt 6 „der Plan nennt Kandidaten und schlägt den Hinweis vor“), die Aktion „Zustand zurücksetzen“, wer einen Verlust bestätigt (N20, B1 Regel 3), Klassen außer „fest“, Probelauf (B1 Regel 5, Invariante 4), Bewährungszeit (Kasten `probation`), Rückfall, Swap zurücknehmen, Stände (N18), Angaben am Swap (N21c), Fassungen und git (N21b außer seinem ersten Satz), Cluster (N21), Invariante 6 | eigenes Paket „Ablauf eines Swaps“ (E19, Block 3) | Das Modell rechnet einen Swap als Schritt von einer Fassung zur nächsten; der Lebenslauf darum ist Runtime und Werkzeug |
| Gestalt alter Werte: Felder neu, entfernt, umbenannt, Typ geändert (E17 Regeln 1 bis 10 und 12), `:version`, `Migrate`, Enum-Fälle (N10), zwei Wege für alte Daten (N12 Punkt 1 und 2), E17 Regel 11 Satz 4 („Der Compiler weiß, welche Typen gespeichert werden, und warnt, wenn ein Hinweis nur am Swap dort nicht reicht.“), Schritt 4 Satz 4 dort, wo E17 entscheidet (Kasten `shapes`) | eigenes Paket „Gestalt“, mit dem, was Pull Request 191 für `:else`, `:was` und `:version` an Feldern offenlässt | Groß genug für sich. Beim Lesen fiel auf: E17 Regel 9 sagt „Beim Lesen von Platte braucht es keine“ (Bestätigung), N12 Punkt 2 sagt für gespeicherte Werte „was sich nicht zuordnen lässt, braucht eine Bestätigung“; das gehört dorthin |
| Zuordnungshinweise `:was` an Zellen und Operatoren, `:keep` (N7), `Moved`, `Keep` (N8), die Schreibweise einer Stelle, Schritt 1 der Zuordnung (Kasten `hints`) | mit „Ablauf eines Swaps“ | Die Schreibweise legt N8 „Stufe 0 am Testkorpus“ zu; ohne sie ist der Rest nicht zu prüfen |
| Zustand auf der GPU bei Swap und Wiederaufnahme: Schritt 5 der Zuordnung, „Flüchtiges beginnt neu.“, „GPU-Zustand auf Wunsch“ aus kern 4.2 Nr. 4, `:keep` und Snapshots auf der GPU, GPU-Zustand, der über `readback` fest wird (B1 Regel 1) (Kasten `gpu-state`) | mit dem Paket Raster und GPU nachgereicht, oder mit „Ablauf eines Swaps“ | Pull Request 181 hat Werte auf der GPU ins Modell gebracht, aber keinen Swap; was davon einen Neustart oder Swap übersteht, hängt an `:keep`, Snapshots und NE 6.4 |
| Dateien, die der Host nicht lesen kann: „Vorhanden, aber nicht lesbar ist ein Fehler beim Start und wird nie überschrieben.“ (E17 Regel 11 Satz 2) | NE, Werkzeuge | Das Modell hat keine Dateien und keinen Host, der scheitern kann |
| Ressourcen beim Swap (E18), `:preload`, native Operatoren in der Abzweigung (N13), nativer Zustand (kern 4.1 Nr. 9), Invariante 8 | NJ, Ressourcen | Das Modell kennt keine nativen Operatoren und keine Geräte |
| Zustand der Show-Engine (B2), Controls mit `:persist` (`35-speichern`, Befund N35.1), Show-Zeit | NK, NL | Die Show-Engine ist im Modell die Island `show` mit Controls ([[PORT-24]]); ihr Zustand gehört NK |
| Benannte Schritte eines Ablaufs (E16 Regel 8, N9) | NI | Die Form kommt aus NI |
| Die Leiter bei anhaltenden Fehlern, „Nie von selbst angefasst“ als Regel der Runtime, `--fresh`, Schutz vor Absturzschleifen, Trockenlauf mit eigener Kopie von `Stored` (V10), Stand eines überschriebenen `Stored` (G7 c) | NE, Werkzeuge | Runtime und Werkzeug; das Modell hat keinen Host |
| kern 4.2 Nr. 2 (Startwert pro Platz einer Sammlung) | schon in [[COLL-14]] und [[PURE-12]] | Nur `sources` zählt den Satz nicht, weil keine Regel ihn als Quelle nennt; das ist ein kleiner Nachtrag zu diesen Regeln |
| Wer `:default` eines Controls auswertet; welcher Code gilt, wo der Host eine Deklaration außerhalb eines Ticks auswertet, die [[PURE-21]] nicht nennt | [[NR-73]] (Islands), [[NR-47]] (Restfragen) | `:else` an `Stored` hängt an keiner Antwort (P14) |

## Belege

Nachgerechnet mit `python model/spec.py run --ticks n` auf `main` bei ec8a2da, an Programmen, die den Swap oder den Neustart ausschreiben:

| Beispiel | ausgeschriebenes Programm | Werte |
| --- | --- | --- |
| F4 A (das neue `(entered?)` wie in einem neuen Kontext) | `(let [t (+ (prev t 0) 1)] (if (< t 4) t (if (entered?) 100 t)))` | 1, 2, 3, 100, 5, 6 |
| F4 B (das Bit der obersten Ebene, später gelesen) | `(let [t (+ (prev t 0) 1) e (entered?)] (if (< t 4) t (if e 100 t)))` | 1, 2, 3, 4, 5, 6 |
| F4, neuer Zweig | `(let [t (+ (prev t 0) 1)] (if (< 3 t) (if (entered?) 100 t) t))` | 1, 2, 3, 100, 5, 6 |
| F5 A | `(let [t (+ (prev t 0) 1) x (if (< t 3) (* 10 t) (* t t)) h (every-when (= t 5) x)] h)` | 10, 10, 10, 10, 25, 25 |
| F5 B | `(let [t (+ (prev t 0) 1) x (if (< t 3) (* 10 t) (* t t)) h (every-when (if (= t 3) true (= t 5)) x)] h)` | 10, 10, 9, 9, 25, 25 |
| F5, Körper geändert | `(let [t (+ (prev t 0) 1) x (* 10 t) h (every-when (if (= t 3) true (= t 5)) (if (< t 3) x (* 2 x)))] h)` | 10, 10, 60, 60, 100, 100 |
| F5, Literal im Körper | `(let [t (+ (prev t 0) 1) x (* 10 t) h (every-when (if (= t 3) true (= t 5)) (if (< t 3) (+ x 0) (+ x 1)))] h)` | 10, 10, 31, 31, 51, 51 |
| Z5 Swap | `(let [t (+ (prev t 0) 1) n (+ (prev n (if (< t 4) 0 100)) 1)] n)` | 1, 2, 3, 4, 5, 6 |
| Z5 Neustart ohne `:resume` | `(let [t (+ (prev t 0) 1)] (reset-when (= t 4) (let [n (+ (prev n (if (< t 4) 0 100)) 1)] n)))` | 1, 2, 3, 101, 102, 103 |
| N21 | `(let [t (+ (prev t 0) 1)] (reset-when (= t 4) (let [n (+ (prev n 0) 1)] n)))` | 1, 2, 3, 1, 2, 3 |
| Z7 Wert geändert | `(let [t (+ (prev t 0) 1) n (+ (prev n 0) (if (< t 4) 1 2))] n)` | 1, 2, 3, 5, 7, 9 |
| Z7 neue Zelle | `(let [t (+ (prev t 0) 1) n (+ (prev n 0) 1) m (if (< t 4) 0 (+ (prev m 0) 10))] (if (< t 4) n (+ n m)))` | 1, 2, 3, 14, 25, 36 |
| Z7 ein `if` um die Stelle | `(let [t (+ (prev t 0) 1) a (+ (prev a 0) 1)] a)`; Name eindeutig, Zelle bleibt | 1, 2, 3, 4 |
| Z7 umbenannte Bindung, bestätigt | `(let [t (+ (prev t 0) 1) z (+ (prev z 0) 1)] (if (< t 4) z (let [zahl (+ (prev zahl 0) 1)] zahl)))` | 1, 2, 3, 1, 2, 3 |
| Z7 zwei Aufrufe | `(defop schritte [(d Int)] -> Int (let [n (+ (prev n 0) d)] n))` und `(let [t (+ (prev t 0) 1) a (schritte (if (< t 4) 1 10)) b (schritte (if (< t 4) 10 1))] (+ a b))` | 11, 22, 33, 44, 55, 66 |
| Z7 Elemente | `(let [t (+ (prev t 0) 1)] (for-each [x [1 2 3] :key x] (let [c (+ (prev c 0) (if (< t 3) x (* 2 x)))] c)))` | [1\|2\|3], [2\|4\|6], [4\|8\|12], [6\|12\|18] |
| Z8 | `(let [t (+ (prev t 0) 1)] (if (< 2 t) (if (entered?) 100 t) 0))` | 0, 0, 100, 4, 5, 6 |

Dazu N55: `(let [t (+ (prev t 0) 1) x (* 10 t) h (every-when (= t 5) (let [c (+ (prev c 0) 1)] (if (< t 3) (* c x) (* c (+ x 1)))))] h)` gibt 10, 10, 10, 10, 102, 102. Die übrigen Werte (F1, F3, Z4, P3, P8, P16, N16 bis N30, Z7 Operator, Island und `match`, N37) sind von Hand nach den Sätzen der Empfehlungen gerechnet; der Bau rechnet sie nach.

Gelesen: `kern.md` 1.3, 1.4, 1.5, 2, 4.1, 4.2, 4.4, 4.6, 7; `korpus/befunde.md` E6, E8, E16 bis E19, B1, B2, W1, W8; `nd-abschluss.md` Blöcke 1 bis 4, N23 und die Nachträge; `ne-abschluss.md` 6.2, 6.4, 8.2; `nf-abschluss.md` Schritte 1 bis 3; `korpus/01-julia.fuga`, `35-speichern.fuga`, `20a-hotswap-vorher.fuga`, `20b-hotswap-nachher.fuga`, `swap-durchspiel.md`, `aenderungen/aufgaben.md`; SZ-05, SZ-06, SZ-07; [[NR-47]], [[PURE-21]], [[ZS-10]]; die Branches der Pakete Islands (165), Typen (191), Übergänge (199), Restfragen (206) und Module (212).

## Was danach passiert

1. Eine Durchsicht mit frischem Kontext hat jeden Punkt gegen den entschiedenen Text gehalten; ihre 25 Einwände sind eingearbeitet (Pull Request 211, Abschnitt „Review“).
2. Die Karten kommen, wenn du sagst, dass du bereit bist, nach denen der Pakete Übergänge und Restfragen: sechs, eine nach der anderen.
3. Danach, wenn auch Pull Request 191 auf `main` ist, baut der Pull Request dieses Pakets die Entscheidung ADR-0074 mit ADR-0076 für T1, die Regeln mit ihren Beispielen, die Zusagen ZS-26 bis ZS-29 und den Code: die Deklaration `Stored`, Läufe mit Neustart und den Swap im Modell. Davor prüft ein Review mit frischem Kontext den ganzen Pull Request. Der Pull Request ist dann Klasse C, und gemergt wird nur auf dein „merge PR 211“.
