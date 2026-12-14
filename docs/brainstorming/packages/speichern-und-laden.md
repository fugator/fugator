# Speichern und Laden: Fragen zum Entscheiden

Paket Speichern und Laden, [Issue #210](https://github.com/fugator/fugator/issues/210). Stand vor der ersten Karte: 14.12.2026, geprüft an `main` bei ec8a2da. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Worum es geht

**Umfang.** Das Paket fragt, welcher Zustand einen Neustart des Hosts oder einen Swap übersteht, und zwar in drei Teilen:

1. **`Stored`**: der Speicherplatz des Hosts, den ein Programm über Neustarts hinweg führt. kern 4.2 Nr. 3, E6, aus E17 nur Regel 11 (was `Stored` angeht), aus `nd-abschluss.md` N11 (`:else`) und die Nachträge in kern 1.3 und kern 7 Nr. 6.
2. **Neustart und Wiederaufnahme (`:resume`)**: was eine Island behält, wenn der Host neu startet, mit und ohne `:resume`; `(entered?)` danach; ein geänderter Startwert. kern 4.2 Nr. 4 und 5, kern 4.4 Nr. 4, NE 6.2 („Was bleibt“ und der Stromausfall), aus `nd-abschluss.md` N12 Punkt 3 und N19 Punkt 3.
3. **Zellen beim Swap**: welche Zelle ihren Wert behält, wenn das Programm sich im Betrieb ändert, so weit es Block 1 von `nd-abschluss.md` sagt (die Invarianten 1, 2, 5 und 7 aus N1, die Zuordnung N2 bis N5, `every-when` in N6), dazu E16 Regel 1 und 6, kern 4.1 Nr. 7 und kern 7 Nr. 19, die Kästen `swap-entry` und `resume-entry` in 46-entered und die zweite Hälfte von [[EACH-29]].

Was um einen Swap herum geschieht (Plan, wer bestätigt, Bewährungszeit, Rückfall, Stände), wie alte Werte eine neue Gestalt bekommen (E17 außer Regel 11, `Migrate`), Ressourcen, die Show-Engine und die Zuordnungshinweise mit einer Stelle (`Moved`, `Keep`) gehören nicht hierher; der Abschnitt „Nicht in diesem Paket“ nennt sie einzeln, mit dem Grund. Wo `kern.md` anders formuliert als `korpus/befunde.md`, gilt der Wortlaut dort; so sagt es die Vorrede von `kern.md`: „Der Wortlaut der Entscheidungen bleibt in `korpus/befunde.md`; bei Abweichung gilt er.“

**Stand.** Auf `main` bei ec8a2da kennt das Modell nichts davon. Zu `(Stored besucher :type Int :else 0)` sagt `spec.py run` `not determined  library: Operator Stored in Zeile 1`, zu `(stored besucher)` ebenso `library`; ein Lauf hat eine Fassung des Programms und beginnt mit leeren Zellen. Von den Sätzen in kern 4.2 haben Nr. 2 bis 5 keine Regel (`spec.py sources`: 39 von 110 nummerierten Sätzen des Kerns haben eine), von kern 7 fehlt unter anderem Nr. 19. Schon da sind: [[PREV-06]] (entschieden: der Startwert ist faul), [[ENTER-03]] (`proposed`: „Auf oberster Ebene ist `(entered?)` wahr im ersten Tick und für neu eingespielten Code, nicht nach `:resume`.“, mit den Kästen `swap-entry` und `resume-entry`), [[EACH-29]] (entschieden: der Rang zählt auch beim Swap; Kasten `swap-entry`), [[EFFECT-01]] (`proposed`: `Save` ist eine Wirkung; das Modell kennt `Save` nicht) und [[PURE-21]] (`proposed`: E-FREI-01 an `:else` von `Stored`; das Modell kennt `Stored` nicht). [[NR-47]] (welcher Code, wo der Host eine Deklaration außerhalb eines Ticks auswertet) gehört dem Paket Restfragen.

Das Paket baut auf zwei offenen Pull Requests auf: Islands (Pull Request 165: `:resume` am Kopf hält dort am Kasten `journal`, [[ISLAND-12]]; Ports, Zustellung, `:replicate :exact`) und Typen, Records und `match` (Pull Request 191: Records, Enums, Listen und der Code `E-TYP-09`). Gebaut wird erst, wenn beide auf `main` sind. Bis dahin rechnet das Modell keines der Beispiele unten selbst. Wo ein Beispiel nur Zellen braucht, habe ich seine Werte mit `spec.py run` an einem Programm nachgerechnet, das den Swap oder den Neustart ausschreibt: Der Tick, in dem er geschieht, steht dort als Bedingung über einem Zähler `t` (Abschnitt „Belege“). Die übrigen Werte sind von Hand nach den Sätzen der Empfehlungen gerechnet; das steht jeweils dabei.

**So liest du es.** F1 bis F5 sind Wurzelfragen, Widersprüche und Zweifel; sie bekommen je eine Karte, fünf zusammen. Die kleinen Fragen P1 bis P16, die Folgerungen Z1 bis Z9 und der Wortlaut N1 bis N44 bekommen keine eigene Karte: Sie folgen entschiedenem Text, oder sie ergänzen ihn, wo keiner spricht, ohne etwas Entschiedenes zu ändern (ADR-0047 Satz 1 und 2). Was keine Karte bekommt, entscheidest du mit dem Merge des Pull Requests dieses Pakets; die Entscheidung nennt jeden dieser Punkte einzeln.

Die Beispiele schreiben einen Neustart als zwei Läufe hintereinander, „Lauf 1“ und „Lauf 2“, mit demselben Inhalt der `Stored` dazwischen, und einen Swap als zwei Fassungen, „Fassung A“ und „Fassung B“, mit dem Tick, nach dem umgeschaltet wird. Ticks zählen ab 1 und laufen nach einem Swap weiter; nach einem Neustart zählt jeder Lauf ab 1. Ein Zähler `t` ist `(+ (prev t 0) 1)`. Wo eine Island nötig ist, rechnet sie mit `:tick 1`, einem Tick je Sekunde.

**Zusagen.** ZS-10 (Noch einmal gleich) hält unter jeder Empfehlung, wenn man den Inhalt der `Stored` beim Start zum Anfang des Laufs zählt: Unter F1 A hängt, was `(stored x)` gibt, nur an diesem Inhalt und an den `Save` des Laufs. Unter F1 B oder C bliebe das so; unter einer Antwort, die den Host entscheiden ließe, wann ein `Save` sichtbar wird, hinge es an der Platte, und das Journal müsste es festhalten (kern 7 Nr. 6). ZS-19 (Nie im selben Tick) hält: Unter F1 A sieht keine Island ein `Save` im selben Tick, auch die speichernde nicht. Die fünf Gesetze ZS-20 bis ZS-24 (`proposed`) umhüllen ein Programm; `(stored x)` ist im Tick fest, und `Save` ist eine Wirkung, die sie nicht vergleichen. Neue Zusagen bringt das Paket vier, alle aus N1 (Z6): ZS-26 Null-Swap, ZS-27 Frisch gleich, ZS-28 Hin und zurück und ZS-29 Wiederaufnahme gleich. Keine Empfehlung ändert den Text einer versiegelten Entscheidung. Der Bau ändert die Beispiele zweier Regeln, deren Halt eine versiegelte Entscheidung festhält: [[ISLAND-12]] (`:resume` hält heute am Kasten `journal`, ADR-0056) und [[EACH-29]] (ADR-0052, Halt am Kasten `swap-entry`); die Entscheidung dieses Pakets nennt beide. Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

## Einteilung: welche Punkte eine Karte bekommen

Eine eigene Karte bekommen die Wurzelfragen, die Widersprüche und die Zweifel (ADR-0047 Satz 1 und 2). Die Karten kommen in der Reihenfolge der Tabelle, eine nach der anderen, und erst, wenn du sagst, dass du bereit bist.

| Karte | Punkt | Art | entschiedener Text, den er berührt |
| --- | --- | --- | --- |
| 1 | F1 Ab wann `(stored x)` ein `Save` zeigt | Wurzel: trägt P8, N3 bis N5 und jedes Beispiel, das im selben Lauf speichert und liest | E6: „lesen mit `(stored x)` (zuletzt gesicherter Inhalt)“; kern 1.3 (Nachtrag vom 03.12.2026): `Stored` ist im Tick fest; kern 7 Nr. 6 (Nachtrag): das Journal einer nicht exakten Island hält fest, was sie von `Stored` liest |
| 2 | F2 Welche Typen ein `Stored` halten kann | Wurzel: trägt die Prüfung jedes `:type` und `E-SPEICHER-01` | E6: „Fuga-Text im Datenordner des Projekts.“; NF (`nf-abschluss.md`): keine Funktionen in `Stored`; B1 Regel 1: „CPU-Werte (Zahlen, Records, Enums, Listen)“ |
| 3 | F3 Ob eine exakte Island ohne `:resume` wieder aufnimmt | Zweifel: zwei Stellen desselben entschiedenen Abschnitts lesen sich verschieden | kern 4.2 Nr. 4 (`:resume`); NE 6.2 „Was bleibt“: „die exakte Welt (sie kommt aus dem Journal wieder)“; NE 6.2, Fall 10: „Stromausfall: Start wie immer; `Stored` und `:resume` sind da.“ |
| 4 | F4 Ob neu geschriebenes `(entered?)` nach einem Swap eintritt | Widerspruch | kern 4.4 Nr. 4: „wahr … für neu eingespielten Code“; kern 4.4 Nr. 5: „Das Bit ist Zustand des umgebenden Kontexts.“; E16 Regel 6: „Zugeordneter Kontext: kein Eintritt.“; N1 Invariante 2; B1 Regel 4 |
| 5 | F5 Ob ein `every-when`-Körper nach dem Swap läuft, wenn nur ein Name, den er liest, neuen Code hat | Zweifel: zwei Lesarten mit verschiedenen Werten | N6: „Nach einem Swap läuft ein geänderter `every-when`-Körper einmal, wenn er rein ist.“; kern 7 Nr. 19 Satz 1 („oder einen seiner Eingänge“); E16 Regel 7 (alt, durch N6 ersetzt) |

Ohne Karte bleiben P1 bis P16, die Folgerungen und der übrige Wortlaut. Wo kein Text spricht und auch keine Lesart trägt, hält das Modell nach dem Bau an einem Kasten an (Abschnitt „Was der Bau rechnet“); eine neue offene Frage braucht das Paket bisher nicht.

## Was schon gilt

| Satz | Quelle | im Korpus |
| --- | --- | --- |
| `(Stored x :type T :else wert)` ist ein getypter Speicherplatz des Hosts; gelesen mit `(stored x)`, geschrieben mit der Wirkung `(Save x wert)`; in `:exact`-Islands steht jede Änderung im Journal | kern 4.2 Nr. 3, E6 | `35-speichern`, SZ-05 |
| `Stored` ist Fuga-Text im Datenordner des Projekts; `(stored x)` liest den zuletzt gesicherten Inhalt | E6 | `35-speichern` (mit `:file`) |
| `:else` gilt nur, wenn nichts vorhanden ist („`Stored` ohne Datei“); vorhanden, aber nicht lesbar ist ein Fehler beim Start; ein umbenannter Name braucht `:was`; verschwindet ein Name und kommt einer mit gleichem Typ dazu, meldet es der Compiler | E17 Regel 11, N11 | |
| `:else` an `Stored` ist umgebungsfrei: rein, und es liest nichts | NF Schritt 2 (U5), kern 9.1; [[PURE-21]] | |
| Was Fuga-Code liest, ist im Tick fest, auch `Stored` | kern 1.3, Nachtrag vom 03.12.2026 | |
| Eine nicht exakte Island hält im Journal fest, was sie von `Stored` liest | kern 7 Nr. 6, Nachtrag vom 03.12.2026; NE 8.2 | |
| Funktionen stehen nicht in Zellen, Ports und `Stored` | NF Schritt 1 (Vorgabe aus ND) | |
| `Save` ist eine Wirkung | kern 1.3, [[EFFECT-01]] | |
| `:resume true` an der Island: Start aus Snapshot und Journal; CPU-Zustand zugesichert, GPU-Zustand auf Wunsch; ein Snapshot schlägt `Stored`; die Show-Zeit läuft weiter, wo sie stand | kern 4.2 Nr. 4, E6 | SZ-05, SZ-07 |
| Ein geänderter Startwert wirkt im Betrieb nicht von selbst | kern 4.2 Nr. 5, E6 | `20a`/`20b` (Startwert 50 auf 80) |
| Auf oberster Ebene ist `(entered?)` nicht wahr nach `:resume` | kern 4.4 Nr. 4, [[ENTER-03]] | SZ-05 |
| Nie von selbst angefasst wird, was auch ein Aus- und Einschalten überstanden hätte: `Stored`, Zustand einer Island mit `:resume`, die exakte Welt; Stromausfall: Start wie immer | NE 6.2 | |
| Ein Start mit geändertem Programm ist erst Nachspielen und dann ein Swap beim Start | N12 Punkt 3 | `35-speichern` |
| Nachgespielte Ticks führen nichts aus; `Save` ist Host-Zustand und kein Fall davon | N19 Punkt 3 und 4 | |
| Getauscht werden nur Zellen und Host-Zustand; Zellen sind `prev`, gehaltene Werte von `every-when`, Instanzen von `for-each`, Bits von `entered?`, nativer Zustand | E16 Regel 1 | `swap-durchspiel.md` |
| Acht Invarianten des Swaps, jede als Test | N1 | |
| Zuordnung in sechs Schritten | N2 bis N5 | `20a`/`20b`, `aenderungen/aufgaben.md` |
| Ein geänderter, reiner `every-when`-Körper läuft nach dem Swap einmal | N6 | |
| `entered?` ist eine Zelle; zugeordneter Kontext: kein Eintritt; neuer Kontext: Eintritt | E16 Regel 6, kern 4.4 Nr. 4 | |
| Jeder Verlust von nicht flüchtigem Zustand braucht eine Bestätigung am Swap | B1 Regel 2, N2 bis N5 Schritt 6 | `16` (Automat `betrieb`) |
| Ein Swap zählt für einen Ausdruck nur als Änderung, wenn er dessen Code oder einen seiner Eingänge ändert | kern 7 Nr. 19 | |
| Beim Swap bekommt das zweite Element mit einem Schlüssel, was das zweite vorher hatte | [[EACH-29]] (ADR-0052) | |

## Wurzelfragen, Widersprüche und Zweifel

### F1 Ab wann `(stored x)` ein `Save` zeigt (Karte 1)

**Empfehlung.** A: Ein `Save` ist ab dem nächsten Tick der Island zu sehen, die speichert. `(stored x)` gibt den Inhalt, den das letzte `Save` vor diesem Tick hinterlassen hat, und vor dem ersten `Save` den Inhalt beim Start. Eine andere Island sieht ein `Save` wie eine Nachricht an einen Wert-Port: ab ihrem ersten Tick, dem eine Nachricht aus dem speichernden Tick zugestellt wäre (kern 7 Nr. 6).

**Warum es offen ist.** E6 sagt, gelesen werde „mit `(stored x)` (zuletzt gesicherter Inhalt)“, aber nicht, wann ein `Save` als gesichert gilt. kern 1.3 (Nachtrag vom 03.12.2026) zählt `Stored` zu dem, was im Tick fest ist; das schließt nur aus, dass ein `Save` mitten im Tick sichtbar wird. Und kern 7 Nr. 6 lässt das Journal einer nicht exakten Island festhalten, was sie „sonst von außerhalb liest, soweit es leicht ist (… `Stored` …)“: Das passt zu jeder Antwort, verlangt aber keine. Die Islands geben das Vorbild: Ein Wert-Port liest den letzten Wert vor dem eigenen Tick ([[PORT-03]]), eine Island liest ihren eigenen Ausgang „frühestens einen Tick später“ ([[PORT-16]], Pull Request 165).

**Antworten.**

- **A** (Empfehlung) Ab dem nächsten Tick der speichernden Island; andere Islands wie bei einer Nachricht. Was `(stored x)` gibt, folgt dann aus dem Programm und dem Inhalt beim Start; das Modell kann es rechnen.
- **B** Erst beim nächsten Start: `(stored x)` gibt im ganzen Lauf den Inhalt beim Start, und `Save` schreibt für den nächsten Lauf. So liest es sich aus `35-speichern`, Befund N35.5 („der Host laedt die Datei VOR dem ersten Tick“), und ein `Stored` wäre dann nur ein Weg von einem Lauf zum nächsten.
- **C** Wann der Host fertig geschrieben hat: `(stored x)` zeigt ein `Save`, sobald der Host es gesichert hat, und das Journal hält fest, in welchem Tick. Für das Modell ist das nicht bestimmt; es hält an einem Kasten an.

**Beispiel.** `main` liest den Inhalt, speichert ihn um eins größer und gibt das Gelesene. Drei Ticks in Lauf 1, Neustart, drei Ticks in Lauf 2; vor Lauf 1 ist nichts gespeichert.

```fuga
(Stored n :type Int :else 0)

(let [v (stored n)]
  (Save n (+ v 1))
  v)
```

| Antwort | Lauf 1, Werte | `n` danach | Lauf 2, Werte | `n` danach |
| --- | --- | --- | --- | --- |
| A | 0, 1, 2 | 3 | 3, 4, 5 | 6 |
| B | 0, 0, 0 | 1 | 1, 1, 1 | 2 |
| C | nicht bestimmt | | | |

Das Programm aus SZ-05 gibt unter A und B dasselbe, weil es `(stored besucher)` nur als Startwert eines `prev` liest (Z2). Verschieden werden die Antworten erst, wo ein Programm im selben Lauf speichert und liest, wie oben, oder wo eine zweite Island liest, was die erste speichert.

**Folgen.** Unter A gelten N3 bis N5. Unter B heißt N3: `(stored x)` gibt im ganzen Lauf den Inhalt beim Start; N4 entfällt, und N5 sagt dann, was für den nächsten Lauf gilt. Unter C entfallen N3 und N4, und das Modell hält an jedem `(stored x)` an, vor dem im selben Lauf ein `Save` in dasselbe `Stored` stehen kann.

### F2 Welche Typen ein `Stored` halten kann (Karte 2)

**Empfehlung.** A: Ein `Stored` hält nur Werte aus Zahlen (`Int`, `Float`), `Bool`, `String`, `Keyword` und `Unit` und Records, Enums und Listen daraus. Jeden anderen Typ hinter `:type` meldet der Prüfer mit `E-SPEICHER-01`: Funktionen, `Events`, `Id`, Pools, Raster und alles, was auf der GPU liegt.

**Warum es offen ist.** Entschieden ist nur, was nicht geht: Funktionen (NF Schritt 1, Vorgabe aus ND: „Es gilt die erste Möglichkeit (nicht in Zellen, Ports, `Stored`)“). E6 sagt, `Stored` sei „Fuga-Text im Datenordner des Projekts“, und B1 Regel 1 zählt als CPU-Werte „Zahlen, Records, Enums, Listen“; GPU-Werte sind dort flüchtig. Ob ein `Id`, ein Pool, ein `Events`-Wert oder eine Textur in einem `Stored` stehen darf, sagt kein Text. Ein `Id` hat keine Schreibweise im Text (W1: „IDs in der Datei“ sind „Handles im Modell“), und ein `:else` vom Typ `Id` ließe sich nicht umgebungsfrei schreiben, weil `new-id` Zustand hat.

**Antworten.**

- **A** (Empfehlung) Zahlen, `Bool`, `String`, `Keyword`, `Unit` und Records, Enums und Listen daraus; sonst `E-SPEICHER-01`.
- **B** Wie A, und dazu `Id` (in einem `Option`, weil `:else` sonst nicht geht). Dann muss jemand sagen, ob ein gespeichertes `Id` nach einem Neustart noch dasselbe meint; `new-id` bildet seine Ids „aus Session, logischer Island, Aufrufstelle samt Element-Schlüssel, Tick und Salz“ (E8).
- **C** Alles außer Funktionen. Dann muss das Paket Raster sagen, wie eine Textur oder ein Pool auf der GPU in den Datenordner kommt, und `Events` in einem `Stored` lebten länger als einen Tick.

**Beispiele.** Unter A:

```fuga
(defrecord Strich (x Float) (y Float))

(Stored striche :type (List Strich) :else [])
(Stored zuletzt :type (Option Strich) :else (None))
```

ist sauber. `E-SPEICHER-01` in Zeile 1, unter A und B:

```fuga
(Stored regel :type (Fn [Int] Int) :else (fn [x] x))
```

`E-SPEICHER-01` in Zeile 1 unter A, sauber unter B:

```fuga
(Stored wer :type (Option Id) :else (None))
```

`E-SPEICHER-01` in Zeile 1 unter A und B, sauber unter C:

```fuga
(Stored klicks :type (Events Unit) :else [])
```

### F3 Ob eine exakte Island ohne `:resume` wieder aufnimmt (Karte 3)

**Empfehlung.** A: Eine exakte Island (`:replicate :exact`, [[ISLAND-13]]) nimmt nach einem Neustart aus Snapshot und Journal wieder auf, auch ohne `:resume`. An ihr ändert `:resume true` nichts.

**Warum es offen ist.** kern 4.2 Nr. 4 nennt nur `:resume true` als Weg zum „Start aus Snapshot und Journal“. NE 6.2 sagt aber unter „Was bleibt“: „Nie von selbst angefasst wird, was auch ein Aus- und Einschalten überstanden hätte, und was geschützt ist: `Stored`, Zustand einer Island mit `:resume`, die exakte Welt (sie kommt aus dem Journal wieder), `:keep`.“ Danach übersteht die exakte Welt ein Aus- und Einschalten. Derselbe Abschnitt sagt im Fall 10 aber nur: „Stromausfall: Start wie immer; `Stored` und `:resume` sind da.“ B1 nennt exakten Zustand „zurückspulbar“, und das Journal einer exakten Island gibt es ohnehin (kern 7 Nr. 6).

**Antworten.**

- **A** (Empfehlung) Ja: Eine exakte Island nimmt immer wieder auf. Das folgt dem Satz „sie kommt aus dem Journal wieder“; Fall 10 nennt dann nur, was der Autor selbst angesagt hat.
- **B** Nein: Nur `:resume true` nimmt wieder auf; eine exakte Island ohne `:resume` beginnt wie beim ersten Start. „Die exakte Welt“ in „Was bleibt“ meinte dann nur, was ein Swap oder ein Fehler nicht von selbst anfasst.
- **C** Offen lassen: eine Frage (NR-110), an der das Modell bei jeder exakten Island ohne `:resume` nach einem Neustart anhält.

**Beispiel.** Drei Ticks in Lauf 1, Neustart, zwei Ticks in Lauf 2; die Werte sind, was `zaehler` in seinen Ticks sendet (von Hand nach den Antworten):

```fuga
(defisland zaehler :tick 1 :replicate :exact
  :out [(n Int :init 0)]
  (let [k (+ (prev k 0) 1)]
    (send k -> n)))
```

| Antwort | Lauf 1 | Lauf 2 |
| --- | --- | --- |
| A | 1, 2, 3 | 4, 5 |
| B | 1, 2, 3 | 1, 2 |

Mit `:resume true` am Kopf gibt Lauf 2 unter jeder Antwort 4, 5.

### F4 Ob neu geschriebenes `(entered?)` nach einem Swap eintritt (Karte 4)

**Empfehlung.** A: Ein `(entered?)`, das der Swap nicht zuordnet, ist wahr im ersten Tick nach dem Swap, in dem es rechnet; ein zugeordnetes liest das Bit seines Kontexts. Das gilt auf oberster Ebene wie in jedem Zweig.

**Warum es ein Widerspruch ist.** kern 4.4 Nr. 4: „Auf oberster Ebene ist `(entered?)` wahr im ersten Tick und für neu eingespielten Code, nicht nach `:resume` (E7; was ein Swap als Eintritt zählt, regelt E16 Regel 6).“ E16 Regel 6 sagt: „`entered?` ist eine Zelle.“ und „Zugeordneter Kontext: kein Eintritt. Neuer Kontext: Eintritt.“ kern 4.4 Nr. 5 sagt: „Das Bit ist Zustand des umgebenden Kontexts.“ Schreibt jemand in eine laufende Island auf oberster Ebene ein neues `(when (entered?) …)`, ist der Kontext, die oberste Ebene der Island, zugeordnet; nach Nr. 5 und Regel 6 tritt nichts ein. Nach „für neu eingespielten Code“ in Nr. 4 tritt er ein. Für den Eintritt sprechen auch N1 Invariante 2 („Was ein Swap nicht zuordnet, beginnt wie bei einem frischen Start (Startwert, Eintritt).“), wenn das neue `(entered?)` als Zelle nicht zugeordnet ist, und B1 Regel 4: „Kanten-Operatoren feuern nie bei ihrer Entstehung.“ und „Wer die Entstehung als Kante will, schreibt `(entered?)` dazu.“ Das hilft nur, wenn ein neues `(entered?)` bei seiner Entstehung wahr ist.

**Antworten.**

- **A** (Empfehlung) Ein nicht zugeordnetes `(entered?)` tritt ein, einmal, im ersten Tick, in dem es rechnet. Ein `(entered?)` wird zugeordnet wie eine Zelle, über seine Stelle (N2 bis N5 Schritt 4).
- **B** Nur das Bit des Kontexts zählt: In einem zugeordneten Kontext ist auch ein neu geschriebenes `(entered?)` falsch. „Neu eingespielter Code“ in kern 4.4 Nr. 4 hieße dann Code in einem neuen Kontext, etwa in einer neuen Island.

**Beispiel.** Fassung A bis Tick 3, dann Fassung B (Werte von Hand nach den Antworten; Fassung A allein gibt 1, 2, 3, 4, 5):

```fuga
(let [t (+ (prev t 0) 1)]
  t)
```

```fuga
(let [t (+ (prev t 0) 1)]
  (if (entered?) 100 t))
```

| Antwort | Tick 1 bis 3 | Tick 4 | Tick 5 |
| --- | --- | --- | --- |
| A | 1, 2, 3 | 100 | 5 |
| B | 1, 2, 3 | 4 | 5 |

In einem Zweig, der schon lief, ist es dasselbe. Unter beiden Antworten tritt ein neuer Zweig bei seiner ersten Aktivierung ein (E16 Regel 6, „Neuer Kontext: Eintritt.“), und ein zugeordneter Zweig, in dem nur ein Literal sich ändert, tritt nicht ein (Z8).

### F5 Ob ein `every-when`-Körper nach dem Swap läuft, wenn nur ein Name, den er liest, neuen Code hat (Karte 5)

**Empfehlung.** B: Ja. Ein `every-when`-Körper gilt beim Swap als geändert, wenn der Swap seinen Code ändert, etwas, das er aufruft, oder einen seiner Eingänge; dann läuft er nach N6 einmal, wenn er rein ist. Eingänge sind die Namen, die er von außen liest, und was sie ihrerseits lesen, bis zu einer Zelle, einem Port oder einem Wert, den der Host liefert.

**Warum es offen ist.** N6 sagt: „Nach einem Swap läuft ein geänderter `every-when`-Körper einmal, wenn er rein ist.“ Was „geändert“ heißt, sagte die erste Fassung, E16 Regel 7: „Inhalts-Hash des Körpers samt der aufgerufenen Definitionen“; N6 ersetzt diese Regel und sagt es nicht mehr. kern 7 Nr. 19 sagt seither für jeden Ausdruck: „Ein Swap zählt für einen Ausdruck nur dann als Änderung, wenn er dessen Code ändert (den Ausdruck oder etwas, das er aufruft) oder einen seiner Eingänge.“ Eingänge sind nach NF Schritt 3 Punkt 2 „seine Argumente, was er einfängt, was er liest (Schritt 2) und die Literale in ihm“. Liest ein Körper `x`, und ein Swap ändert den Code, der `x` rechnet, hat der Swap einen Eingang des Körpers geändert, nicht aber seinen Code.

**Antworten.**

- **A** Nur der eigene Code zählt: der Körper, was er aufruft, und seine Literale (wie E16 Regel 7). Ein neuer Code für `x` wirkt erst, wenn die Bedingung wieder wahr ist.
- **B** (Empfehlung) Auch ein Eingang zählt, wie kern 7 Nr. 19 es für jeden Ausdruck sagt. Wer den Code eines Eingangs ändert, sieht die Folge im ersten Tick nach dem Swap, wie bei einer Änderung im Körper.

**Beispiel.** Fassung A bis Tick 2, dann Fassung B, in der nur `x` anders rechnet. Der Körper `x` läuft im ersten Tick und wenn `t` 5 ist (Werte unter B mit `spec.py run` nachgerechnet, Abschnitt „Belege“):

```fuga
(let [t (+ (prev t 0) 1)
      x (* 10 t)
      h (every-when (= t 5) x)]
  h)
```

```fuga
(let [t (+ (prev t 0) 1)
      x (* 100 t)
      h (every-when (= t 5) x)]
  h)
```

| Antwort | Tick 1, 2 | Tick 3 | Tick 4 | Tick 5 | Tick 6 |
| --- | --- | --- | --- | --- | --- |
| A | 10, 10 | 10 | 10 | 500 | 500 |
| B | 10, 10 | 300 | 300 | 500 | 500 |

Ändert der Swap den Körper selbst, etwa zu `(* 2 x)`, läuft er unter beiden Antworten in Tick 3 einmal (N6): 10, 10, 60, 60, 100, 100. Ein Körper mit Zustand oder `send` wartet unter beiden Antworten auf seine Bedingung (N6).

## Kleine Fragen

Die Empfehlungen hier ändern keinen entschiedenen Text; sie sagen, was kein Text sagt, und folgen dabei einem Vorbild, das bei jeder steht.

**P1 Was an `Stored` stehen muss.** Empfehlung: `:type` und `:else` müssen stehen; fehlt eines, meldet der Prüfer `E-SPEICHER-02`. Grund: Jede Stelle, die `Stored` beschreibt, schreibt beide (kern 4.2 Nr. 3, E6, E17 Regel 11), und N11 gibt `:else` die Aufgabe „`Stored` ohne Datei“; ohne `:else` gäbe es beim ersten Start keinen Wert. Anders als [[PORT-30]] (ein Control ohne `:default`) gibt es hier keinen Port, an dem ein `:init` stehen könnte. `E-SPEICHER-02` in Zeile 1:

```fuga
(Stored n :type Int)
```

**P2 `:file`.** Empfehlung: `:file` darf stehen, mit einem String-Literal, und nennt die Datei im Datenordner; ohne `:file` wählt der Host sie. Was dort steht, ändert keinen Wert des Programms, und das Modell kennt keine Dateien. Grund: `35-speichern` schreibt `(Stored letztes-bild :file "data/letztes-bild.strokes" :type (List Stroke) :else (list Stroke))`, E6 nennt nur den Datenordner, und W8 Regel 4 zählt „Namen und Pfade von Host-Zustand (`Stored`, Geräte)“ zur Struktur. Ein anderer Wert als ein String-Literal hinter `:file` ist `E-FORM-03`.

**P3 `:was` an `Stored`.** Empfehlung: `:was` nennt in einem Vektor frühere Namen, `(Stored besuche :type Int :else 0 :was [besucher])`, wie am Feld (kern 2 Nr. 3: „Angaben am Feld: `:else wert`, `:was [alt …]`“). Ist unter dem Namen nichts vorhanden, gilt der Inhalt unter dem ersten früheren Namen in der Folge des Vektors, unter dem etwas vorhanden ist. Grund: E17 Regel 11 („Umbenannter `Stored`-Name braucht `:was`“) sagt nicht, wie es geschrieben wird. Anders als ein `:was` an einer Zelle wirkt es nicht nur in dem Swap, der es einführt (B2 Regel 6), sondern bei jedem Start, solange es steht: Gespeichertes hat kein Journal, das sich an den Swap erinnert (N12 Punkt 2). Von Hand nach der Empfehlung: Ist vor dem Start nur `besucher` mit 7 gespeichert, gibt `(stored besuche)` im ersten Tick 7.

**P4 Ein Name verschwindet, einer kommt dazu.** Empfehlung: Verschwindet zwischen zwei Fassungen ein `Stored`, und kommt eines mit anderem Namen und gleichem Typ ohne `:was` dazu, meldet der Prüfer `W-SPEICHER-01` (eine Warnung) am neuen. Grund: E17 Regel 11: „der Compiler meldet, wenn ein `Stored`-Name verschwindet und ein neuer mit gleichem Typ auftaucht“. Das Modell sieht zwei Fassungen nur bei einem Swap oder einem Start mit geändertem Programm (Z4).

**P5 Andere Angaben.** Empfehlung: Eine Angabe außer `:type`, `:else`, `:file` und `:was`, und eine Angabe zum zweiten Mal, meldet der Prüfer mit `E-FORM-03`, wie am Kopf einer Island ([[ISLAND-14]]) und an einem `defop` ([[DEFOP-21]]).

**P6 Zwei `Stored` mit demselben Namen.** Empfehlung: `E-NAME-02` am zweiten, wie zwei Islands ([[ISLAND-16]]) und zwei `defop` desselben Namens.

**P7 Wen `stored` und `Save` nennen.** Empfehlung: Hinter `stored` und als erstes Argument von `Save` steht der Name eines `Stored`; steht dort etwas anderes, meldet der Prüfer `E-SPEICHER-03`. Ein `(stored x)` ohne `Stored` namens `x` ist also kein unbekannter Name aus der Bibliothek, sondern ein Fehler des Programms, wie ein Port, den es nicht gibt ([[PORT-18]]).

**P8 Mehrere `Save` in einem Tick.** Empfehlung (unter F1 A): Speichert ein Tick mehrmals in dasselbe `Stored`, gilt das letzte `Save` in der Folge seiner Wirkungen ([[EFFECT-14]]). Vorbild: [[PORT-12]], „Sendet ein Tick mehrmals an denselben Wert-Port, liest `:latest` den letzten Wert in der Folge des Sendens.“ Von Hand: `(let [_ (Save n 1)] (Save n 2))` hinterlässt 2.

**P9 Mehrere Islands speichern in dasselbe `Stored`.** Empfehlung: In ein `Stored` speichert höchstens eine Island; speichern zwei, meldet der Prüfer `E-SPEICHER-04`. Lesen darf jede. Vorbild: [[PORT-10]] („Mehrere Schreiber: Wert-Port Fehler, Event-Port erlaubt.“) und [[PORT-11]]. Ohne die Regel hinge der Inhalt an der Folge zweier Islands im selben Augenblick ([[ISLAND-08]]) und an F1; mit ihr liest eine zweite Island ein `Stored` wie den Wert-Port der speichernden.

**P10 Bitgleich zurück.** Empfehlung: Was ein `Save` schreibt, liest `(stored x)` nach einem Neustart bitgleich. Grund: E6 schreibt Fuga-Text; ein `Float` in binary32 (ADR-0017) muss so geschrieben werden, dass er beim Lesen dieselben Bits ergibt, sonst hielte ZS-10 über einen Neustart nicht.

**P11 `tick-dt` nach einer Wiederaufnahme.** Empfehlung: Im ersten Tick nach einer Wiederaufnahme ist `tick-dt` ein Schritt des Takts der Island; die Zeit, in der der Host stand, zählt nicht. Grund: E6: „Die Show-Zeit läuft weiter, wo sie stand.“ Eine Pause nach E14 (`tick-dt` bis `:max-dt`) nennt E16 Regel 5 nur für die Rückkehr aus der Ablage.

**P12 Was hinter `:resume` steht.** Empfehlung: `true` oder `false`; `:resume false` gilt wie keine Angabe, jeder andere Wert ist `E-FORM-03`. Grund: kern 4.2 Nr. 4 schreibt „`:resume true`“.

**P13 Wie Beispiele einen Neustart und einen Swap zeigen.** Empfehlung: in `pycon`-Blöcken, mit zwei Funktionen, die das Kapitel als Gerüst bringt, etwa `laeufe(programm, [3, 3], gespeichert={…})` für Läufe mit Neustart und `swap(alt, neu, nach=3, ticks=6)` für einen Swap; beide geben die Werte je Tick, den Inhalt der `Stored` und den Bericht des Swaps (P15). Ein Lauf eines `fuga`-Blocks bleibt ein Lauf einer Fassung. So braucht es kein neues Attribut an `fuga`-Blöcken und keine Entscheidung über das Werkzeug, wie [[ISLAND-03]] mit `deliver(f, s, c)` zeigt. Der Preis: `risk` vergleicht nur, was ein `fuga`-Block urteilt; ein `pycon`-Block zählt für die Klasse nur, wo er an einer offenen Frage hielt (ADR-0033). Die Alternative wären Attribute wie `restart=3` und `swap=` an `fuga`-Blöcken; sie bräuchten eine Entscheidung im Bereich `tooling` (wie ADR-0062) und Defekte in `model/selftest.py`.

**P14 Ein Verlust ohne Bestätigung.** Empfehlung: Ein Swap, der nicht flüchtigen Zustand verliert, ohne dass der Verlust bestätigt ist, wird abgelehnt; das alte Programm läuft weiter. Im Modell gibt `swap` die Bestätigung als Argument mit. Grund: B1 Regel 2 („Jeder Verlust von nicht flüchtigem Zustand braucht eine Bestätigung am Swap“), N1 Invariante 5 („eine Ablehnung ändert nichts“) und B1 Regel 3 für den Start („fehlt eine beim Start, läuft die letzte bewährte Fassung“). Wer bestätigen darf, gehört nicht hierher (N20). Ein Verlust ist nach B1 Regel 2 auch eine gelöschte Zelle; im Modell ist jede Zelle auf der CPU fest (B1 Regel 1), also nicht flüchtig.

**P15 Was der Swap im Modell berichtet.** Empfehlung: `swap` gibt neben den Werten den Bericht als Liste: je Zelle der alten und der neuen Fassung, ob sie zugeordnet ist (mit dem Schritt aus N2 bis N5), neu beginnt oder verloren ist, und je `(entered?)`, ob es eintritt. Grund: E19 Regel 2 („Der Plan ist ein Wert: Zuordnungen, Neubeginne, Eintritte, Verluste, …“), N23 („Bericht“). Mehr vom Plan (Speicher, Dauer, Neuöffnungen) gehört zum Ablauf des Swaps.

**P16 `:else` liest nichts.** Folgt aus [[PURE-21]] (`proposed`), das der Bau für `Stored` baut: Was hinter `:else` liest, Zustand hat oder wirkt, meldet der Prüfer mit `E-FREI-01`, auch ein `(stored y)` hinter `:else` eines anderen `Stored`. `E-FREI-01` in Zeile 2:

```fuga
(Stored a :type Int :else 0)
(Stored b :type Int :else (stored a))
```

## Folgerungen zum Bestätigen

**Z1 Lesen im Tick.** `(stored x)` hat den Typ T und ist im Tick fest (kern 1.3, Nachtrag); `wert` in `(Save x wert)` und hinter `:else` hat den Typ T, sonst `E-TYP-09` (Pull Request 191). `Save` hat den Typ `Unit`, wie [[EFFECT-19]] es für `send`, `output` und `emit` sagt, und steht, wo Wirkungen stehen dürfen ([[EFFECT-01]], [[EFFECT-18]]). `E-TYP-09` in Zeile 2:

```fuga
(Stored n :type Int :else 0)
(Save n 1.5)
```

**Z2 Ein Startwert darf `Stored` lesen.** Der Startwert eines `prev` darf lesen ([[PREV-06]], kern 4.2 Nr. 1: „Quellen sind erlaubt“; das Paket Islands sagt es für `:init` am Leser: „rein, Lesen erlaubt“, [[PORT-31]]). So zählt SZ-05 seine Besucher über Neustarts: `heute (+ (prev heute (stored besucher)) (if neu 1 0))`. Weil der Startwert faul ist, liest er `(stored besucher)` nur im ersten Tick und nach einem Reset.

**Z3 Neustart ohne `:resume`.** Ohne `:resume` beginnt eine Island nach einem Neustart wie beim ersten Start: jede Zelle mit ihrem Startwert, `(entered?)` auf oberster Ebene wahr; `Stored` behält seinen Inhalt. Quelle: NE 6.2, Fall 10, „Stromausfall: Start wie immer; `Stored` und `:resume` sind da.“ `main` hat keinen Kopf ([[ISLAND-15]]: „Eine Island heißt nicht `main` oder `system`“) und damit kein `:resume`: Sie beginnt nach jedem Neustart wie beim ersten Start.

**Z4 Wiederaufnahme.** Mit `:resume true` rechnet eine Island nach einem Neustart weiter, als hätte sie nach ihrem letzten gerechneten Tick nicht angehalten: Jede Zelle hat ihren Wert, jeder Kontext sein Bit, ein Startwert wird nicht noch einmal gelesen („ein Snapshot schlägt `Stored`“, kern 4.2 Nr. 4; E6: „folgt aus der Faulheit“), und `(entered?)` auf oberster Ebene ist falsch ([[ENTER-03]]). Ticks, die dabei nachgespielt werden, führen keine Wirkung aus (N19 Punkt 3). Ein Start mit geändertem Programm ist „erst Nachspielen und dann ein Swap beim Start“ (N12 Punkt 3); ohne `:resume` gibt es nichts nachzuspielen, und die neue Fassung beginnt wie beim ersten Start. GPU-Zustand nimmt das Modell nicht wieder auf („GPU-Zustand auf Wunsch“; Kasten, siehe „Was der Bau rechnet“).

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
```

| | Lauf 1, Tick 1 bis 3 | `besucher` danach | Lauf 2, Tick 1 und 2 | `besucher` danach |
| --- | --- | --- | --- | --- |
| mit `:resume true` | `zahl` 1, 2, 3; `frisch` wahr, falsch, falsch | 2 | `zahl` 4, 5; `frisch` falsch, falsch | 2 |
| ohne `:resume` | dasselbe | 2 | `zahl` 3, 4; `frisch` wahr, falsch | 4 |

Mit `:resume` zählt `t` in Lauf 2 weiter (4, 5), also speichert die Island dort nicht; ohne `:resume` beginnt `t` bei 1, `heute` beim gespeicherten Wert 2, und die ersten beiden Ticks speichern 3 und 4.

**Z5 Ein geänderter Startwert.** kern 4.2 Nr. 5: „Ein geänderter Startwert wirkt im Betrieb nicht von selbst; der Plan nennt ihn, und es gibt die Aktion "Zustand neu starten" (E6).“ Im Modell: Der Swap ordnet die Zelle zu, und sie behält ihren Wert; ein Start ohne `:resume` nimmt den neuen Startwert, ein Start mit `:resume` nicht (Z4). Den Plan und die Aktion (heute „Zustand zurücksetzen“, N23) kennt das Modell nicht. Beispiel, `(prev n 0)` wird nach Tick 3 zu `(prev n 100)` (nachgerechnet):

```fuga
(let [n (+ (prev n 0) 1)]
  n)
```

| | Tick 1 bis 3 | danach |
| --- | --- | --- |
| Swap nach Tick 3 | 1, 2, 3 | 4, 5, 6 |
| Neustart ohne `:resume`, neue Fassung | 1, 2, 3 | Lauf 2: 101, 102, 103 |

**Z6 Vier Zusagen aus N1.** Aus den Invarianten in N1, die das Modell zeigen kann, werden Zusagen (`docs/spec/80-guarantees/`):

- ZS-26 Null-Swap (Invariante 1): „Ein Swap auf dieselbe oder eine gleichbedeutende Fassung (anders formatiert, `|>` statt verschachtelt, andere Kommentare) ändert weder Zustand noch Ausgabe.“ Prüfbar an jedem kleinen Programm: `swap(p, p, nach=k)` gibt dieselben Werte wie `p`.
- ZS-27 Frisch gleich (Invariante 2): „Was ein Swap nicht zuordnet, beginnt wie bei einem frischen Start (Startwert, Eintritt). Ein Swap, der nichts zuordnet, liefert dasselbe wie ein Start der neuen Fassung.“
- ZS-28 Hin und zurück (Invariante 7): „Von A nach B und zurück nach A ist jede Zelle wieder dieselbe, die es auf beiden Seiten gab.“
- ZS-29 Wiederaufnahme gleich: Ein Lauf mit Neustart nach k Ticks gibt in einer Island mit `:resume true`, die nichts von außerhalb liest, dieselben Werte und Wirkungen wie ein Lauf ohne Neustart, außer den Wirkungen nachgespielter Ticks. Das ist Invariante 3 („Wiedergabe gleich“) für eine Island, die ihr Journal selbst führt, zusammen mit kern 4.2 Nr. 4.

ZS-26 und ZS-29 brauchen ein Programm und lassen sich an den kleinen Programmen prüfen (ADR-0048); ZS-27 und ZS-28 brauchen zwei Fassungen und bleiben bei Beispielen, bis ein Treiber Paare von Fassungen baut (Folgearbeit). Invariante 4 (Abzweigung) und 6 (Kein stiller Verlust, mit dem Plan) gehören zum Ablauf des Swaps, Invariante 8 zu den Ressourcen; Invariante 5 wird Regel N30.

**Z7 Zuordnung.** N2 bis N5 werden Regeln in einem neuen Kapitel `69-swap`, Schritt für Schritt, im Wortlaut (N31 bis N37). Das Modell baut die Schritte 2, 3, 4 und 6. Schritt 1 (Hinweise) hält am Kasten `hints`, Schritt 5 betrifft nur flüchtige Zellen, also GPU-Werte (B1 Regel 1), und hält am Kasten `gpu-swap`; eine Zelle, deren Typ sich ändert, hält am Kasten `shapes` (E17). Beispiele, alle nachgerechnet (Abschnitt „Belege“):

- *Wert geändert, Zelle bleibt* (Schritt 4a). `(+ (prev n 0) 1)` wird nach Tick 3 zu `(+ (prev n 0) 2)`: 1, 2, 3, 5, 7, 9. Ein Start der neuen Fassung gäbe 2, 4, 6.
- *Neue Zelle beginnt frisch* (Schritt 6, ZS-27). Fassung B bindet dazu `m (+ (prev m 0) 10)` und gibt `(+ n m)`: 1, 2, 3, 14, 25, 36.
- *Ein `if` um die Stelle* (Schritt 4b). `a (+ (prev a 0) 1)` steht in Fassung B in einem Zweig, `(if (< t 100) (let [a (+ (prev a 0) 1)] a) 0)`: Der Name ist auf beiden Seiten eindeutig, die Zelle bleibt: 1, 2, 3, 4, 5, 6.
- *Umbenannte Bindung* (Schritt 6). `n` heißt in Fassung B `zahl`: Das ordnet niemand von selbst zu („Bewusst nicht von selbst zugeordnet: … eine umbenannte Bindung“). Ohne Bestätigung wird der Swap abgelehnt, und Fassung A läuft weiter: 1, 2, 3, 4, 5, 6 (P14). Mit Bestätigung beginnt `zahl` neu: 1, 2, 3, 1, 2, 3.
- *Operator mit Zustand an seiner Bindung* (Schritt 3a). `(defop schritte [(d Int)] -> Int (let [n (+ (prev n 0) d)] n))`, gebunden als `s (schritte 1)`; Fassung B ändert den Körper zu `(+ (prev n 0) (* 2 d))`: Die Instanz an `s` bleibt, ihre Zelle `n` auch: 1, 2, 3, 5, 7, 9. Heißt der Operator in Fassung B `zaehle` und steht an `s` auf beiden Seiten nur eine Instanz, ist es dieselbe (Schritt 3c).
- *Zwei Aufrufe ohne Bindung* (Schritt 3b). Fassung A: `(+ (schritte 1) (schritte 10))`, Fassung B: `(+ (schritte 10) (schritte 1))`. Literale zählen nicht, also unterscheidet der Aufruf die beiden nicht, und es zählt die Reihenfolge: Der erste Aufruf in B bekommt die Zelle des ersten in A. Nach Tick 3 hält der erste 3, der zweite 30; danach 13 + 31 = 44, dann 55, 66. Werte: 11, 22, 33, 44, 55, 66. Das ist der Satz aus B4, so wie er entschieden ist; wer die Zellen mit den Aufrufen tauschen will, bindet sie an Namen.
- *Elemente über ihren Schlüssel* (Schritt 3). `(for-each [x [1 2 3] :key x] (let [c (+ (prev c 0) x)] c))`, Fassung B rechnet `(* 2 x)` statt `x`, Swap nach Tick 2: [1|2|3], [2|4|6], [4|8|12], [6|12|18]. Bei gleichen Schlüsseln zählt der Rang ([[EACH-29]]).
- *Island über ihren Namen* (Schritt 2). Heißt die Island `zaehler` in Fassung B `zaehlwerk`, ist es eine neue Island; ihre Zellen beginnen neu, und die von `zaehler` sind ein Verlust (P14).
- *Zweig eines `match`* (Schritt 4a): Die Stelle enthält den Fall, nicht seine Position. Vertauscht Fassung B die Zweige `((Hell) …)` und `((Dunkel) …)`, behält jeder Fall seine Zellen.

**Z8 Eintritt beim Swap.** E16 Regel 6 („Zugeordneter Kontext: kein Eintritt. Neuer Kontext: Eintritt.“) wird Regel in 46-entered, der Kasten `swap-entry` geht. Was neu geschriebenes `(entered?)` tut, sagt F4. Beispiel (nachgerechnet): Fassung A `(let [t (+ (prev t 0) 1)] (if (< 2 t) (if (entered?) 100 t) 0))` gibt 0, 0, 100, 4, 5, 6. Ändert Fassung B nach Tick 4 nur `100` zu `200`, bleibt der Zweig zugeordnet und tritt nicht ein: 0, 0, 100, 4, 5, 6. „Aus der Ablage zurück“ gehört mit den Ständen zum Ablauf des Swaps.

**Z9 `every-when` und kern 7 Nr. 19.** N6 wird Regel in 44-every-when, im Wortlaut; was „geändert“ heißt, sagt F5. Die drei Sätze von kern 7 Nr. 19 werden Regeln in `69-swap`: Satz 1 (wann ein Swap als Änderung zählt) zeigt sich im Modell an `every-when`; Satz 2 („Was der Swap nicht berührt und was die Zuordnung wiederfindet, bleibt stehen; was die alte Fassung hielt, bleibt bis zum Ende der Bewährungszeit.“) zeigt sich nur in Werten, die gleich bleiben, weil das Modell immer neu rechnet („Gehalten gleich“, NF Schritt 3 Punkt 1); die Bewährungszeit hält am Kasten `probation`; Satz 3 („`:const` gibt es nicht“) heißt, dass `:const` nirgends eine Angabe ist und, wo Angaben geprüft werden, `E-FORM-03` bekommt.

## Wortlaut der neuen Sätze

Kapitel `65-stored` (Speichern und Neustart, Präfix `STORE`), Kapitel `69-swap` (Swap, Präfix `SWAP`) und die übrigen Kapitel mit der nächsten freien Nummer beim Bau. Wo ein Satz entschiedenen Text zitiert, steht er im Wortlaut der Quelle, ohne die Klammer mit ihren Kennungen.

`Stored` (65-stored):

- N1 (kern 4.2 Nr. 3, Satz 1) `(Stored x :type T :else wert)` ist ein getypter Speicherplatz des Hosts; gelesen wird mit `(stored x)`, geschrieben mit der Wirkung `(Save x wert)`.
- N2 (kern 4.2 Nr. 3, Satz 2; Kasten `journal`) In `:exact`-Islands steht jede Änderung im Journal.
- N3 (F1 A) `(stored x)` gibt den Inhalt, den das letzte `Save` vor diesem Tick hinterlassen hat, und vor dem ersten `Save` den Inhalt beim Start.
- N4 (F1 A) Ein `Save` gilt für eine andere Island ab ihrem ersten Tick, dem eine Nachricht aus dem speichernden Tick zugestellt wäre.
- N5 (P8) Speichert ein Tick mehrmals in dasselbe `Stored`, gilt das letzte `Save` in der Folge seiner Wirkungen.
- N6 (P9) In ein `Stored` speichert höchstens eine Island; speichern zwei, meldet der Prüfer `E-SPEICHER-04`.
- N7 (F2 A) Ein `Stored` hält nur Werte aus Zahlen, `Bool`, `String`, `Keyword` und `Unit` und Records, Enums und Listen daraus; jeden anderen Typ hinter `:type` meldet der Prüfer mit `E-SPEICHER-01`.
- N8 (P1) An `Stored` stehen `:type` und `:else`; fehlt eines, meldet der Prüfer `E-SPEICHER-02`.
- N9 (P2) `:file` nennt mit einem String die Datei im Datenordner des Projekts; ohne `:file` wählt der Host sie.
- N10 (P5) Eine andere Angabe als `:type`, `:else`, `:file` und `:was` und eine Angabe zum zweiten Mal meldet der Prüfer mit `E-FORM-03`.
- N11 (P6) Zwei `Stored` mit demselben Namen meldet der Prüfer mit `E-NAME-02` am zweiten.
- N12 (P7) Hinter `stored` und als erstes Argument von `Save` steht der Name eines `Stored`; sonst meldet der Prüfer `E-SPEICHER-03`.
- N13 (Z1) `(stored x)` hat den Typ T, und `wert` hat in `(Save x wert)` und hinter `:else` den Typ T.
- N14 (Z1, Auslegung wie [[EFFECT-19]]) `Save` hat den Typ `Unit`.
- N15 (E17 Regel 11, Satz 1) `:else` gilt nur bei "nicht vorhanden".
- N16 (E17 Regel 11, Satz 2; Kasten `host-files`) Vorhanden, aber nicht lesbar ist ein Fehler beim Start und wird nie überschrieben.
- N17 (E17 Regel 11, Satz 3) Umbenannter `Stored`-Name braucht `:was`; der Compiler meldet, wenn ein `Stored`-Name verschwindet und ein neuer mit gleichem Typ auftaucht.
- N18 (P3) `:was` nennt in einem Vektor frühere Namen; ist unter dem Namen nichts vorhanden, gilt der Inhalt unter dem ersten früheren Namen, unter dem etwas vorhanden ist.
- N19 (P4) Verschwindet zwischen zwei Fassungen ein `Stored` und kommt eines mit anderem Namen und gleichem Typ ohne `:was` dazu, meldet der Prüfer am neuen `W-SPEICHER-01`.
- N20 (P10) Was ein `Save` schreibt, liest `(stored x)` nach einem Neustart bitgleich.

Neustart (65-stored):

- N21 (Z3) Ohne `:resume` beginnt eine Island nach einem Neustart wie beim ersten Start; `Stored` behält seinen Inhalt.
- N22 (kern 4.2 Nr. 4; GPU am Kasten `gpu-resume`) `:resume true` an der Island: Start aus Snapshot und Journal; CPU-Zustand zugesichert, GPU-Zustand auf Wunsch; ein Snapshot schlägt `Stored`.
- N23 (Z4, Auslegung von N22 für das Modell) Mit `:resume true` rechnet eine Island nach einem Neustart weiter, als hätte sie nach ihrem letzten gerechneten Tick nicht angehalten.
- N24 (F3 A) Eine exakte Island nimmt nach einem Neustart auch ohne `:resume` aus Snapshot und Journal wieder auf.
- N25 (P12) Hinter `:resume` steht `true` oder `false`; `:resume false` gilt wie keine Angabe.
- N26 (P11) Im ersten Tick nach einer Wiederaufnahme ist `tick-dt` ein Schritt des Takts der Island.
- N27 (N19 Punkt 3, Satz 1; das Modell kennt davon nur `:resume`, die übrigen Fälle gehören zum Ablauf des Swaps) Wird ein Tick wiedergegeben (Zurückspulen, Rückfall, Nachzügler, `:resume`), wird nichts ausgeführt, auch nicht, was die Wiedergabe anders rechnet als das Original.
- N28 (N12 Punkt 3, Satz 1) Ein Start mit geändertem Programm ist erst Nachspielen und dann ein Swap beim Start.
- N29 (kern 4.2 Nr. 5; Plan und Aktion am Kasten `plan`) Ein geänderter Startwert wirkt im Betrieb nicht von selbst; der Plan nennt ihn, und es gibt die Aktion "Zustand neu starten".

Swap (69-swap):

- N30 (N1 Invariante 5, ohne den Satz zur Außenwelt) Für Programm und Zustand gilt ein Swap ganz oder gar nicht; eine Ablehnung ändert nichts.
- N31 (N2 bis N5, Schritt 2) Islands über ihren Namen.
- N32 (Schritt 3a) Instanzen von Operatoren mit Zustand, von außen nach innen: (a) gleiche Bindung und gleicher Operator.
- N33 (Schritt 3b) (b) Unterscheidet sie nur eine Nummer (mehrere gleiche an einer Bindung, oder Aufrufe ohne Bindung): erst über den unveränderten Aufruf, Wert-Literale nicht mitgezählt, dann über die Reihenfolge der übrigen.
- N34 (Schritt 3c) (c) Bleibt an einer Bindung auf beiden Seiten genau eine Instanz übrig, ist es dieselbe, auch wenn der Operator anders heißt.
- N35 (Schritt 3, letzter Satz) Elemente eines `for-each` über ihren Schlüssel.
- N36 (Schritt 4, vier Sätze, je eine Regel; der letzte hält am Kasten `shapes`) Zellen innerhalb eines zugeordneten Körpers: (a) gleiche Stelle. Die Stelle enthält den Zweig immer; der Zweig eines `match` ist sein Fall, nicht seine Position. (b) Gleicher Name bei anderem Zweig, wenn der Name im Körper auf beiden Seiten eindeutig ist. In beiden Fällen nur bei verträglichem Typ, sonst entscheidet E17.
- N37 (Schritt 6, drei Sätze, je eine Regel; was der Plan tut, hält am Kasten `plan`, Flüchtiges am Kasten `gpu-swap`) Der Rest: Nicht Flüchtiges ist ein Verlust und braucht eine Bestätigung; der Plan nennt Kandidaten und schlägt den Hinweis vor. Flüchtiges beginnt neu. Neue Zellen beginnen mit ihrem Startwert.
- N38 (P14) Ein Swap mit einem Verlust, der nicht bestätigt ist, wird abgelehnt.
- N39 (kern 7 Nr. 19, Satz 1) Ein Swap zählt für einen Ausdruck nur dann als Änderung, wenn er dessen Code ändert (den Ausdruck oder etwas, das er aufruft) oder einen seiner Eingänge.
- N40 (kern 7 Nr. 19, Satz 2; Bewährungszeit am Kasten `probation`) Was der Swap nicht berührt und was die Zuordnung wiederfindet, bleibt stehen; was die alte Fassung hielt, bleibt bis zum Ende der Bewährungszeit.
- N41 (kern 7 Nr. 19, Satz 3) `:const` gibt es nicht; gebacken wird beim Export.

In 46-entered und 44-every-when:

- N42 (E16 Regel 6) Zugeordneter Kontext: kein Eintritt. Neuer Kontext: Eintritt.
- N43 (F4 A) Ein `(entered?)`, das der Swap nicht zuordnet, ist wahr im ersten Tick nach dem Swap, in dem es rechnet.
- N44 (N6, vier Sätze, je eine Regel; was „geändert“ heißt, sagt F5) Nach einem Swap läuft ein geänderter `every-when`-Körper einmal, wenn er rein ist. Er sieht das aufgelaufene `tick-dt`; die Summe läuft weiter. Ein Körper mit Zustand oder `send` wartet auf seine Bedingung. Dasselbe gilt für eine Wertänderung im Körper.

Dazu die Zusagen ZS-26 bis ZS-29 (Z6), im Wortlaut von N1 (ZS-29 in eigenen Worten, siehe dort).

Neue Codes: `E-SPEICHER-01` (Typ, den ein `Stored` nicht halten kann), `E-SPEICHER-02` (`:type` oder `:else` fehlt), `E-SPEICHER-03` (`stored` oder `Save` nennt kein `Stored`), `E-SPEICHER-04` (zwei Islands speichern in dasselbe `Stored`), `W-SPEICHER-01` (ein `Stored`-Name verschwindet, einer mit gleichem Typ kommt dazu). Neue Kästen: `hints` (Zuordnungshinweise), `gpu-swap`, `gpu-resume`, `shapes` (Gestalt, E17), `host-files` (nicht lesbare Dateien), `plan` (Plan und Aktionen am Zustand), `probation` (Bewährungszeit).

## Was der Bau rechnet

Nach dem Bau rechnet das Modell jedes Beispiel oben selbst, außer:

- Zuordnungshinweise: `:was` an einer Bindung oder einem `defop`, `:keep`, `Moved`, `Keep` halten am Kasten `hints`. Wo `:was` und `:keep` an einer Bindung eines `let` stehen, sagt kein Text; N8 sagt nur „an einer Definition“, und die Stelle in `Moved` und `Keep` hat eine „Vorläufige Schreibweise“: „Die endgültige Zeichenfolge legt Stufe 0 am Testkorpus aus Fassungspaaren fest.“ `:was` an `Stored` baut das Paket (P3).
- Eine Zelle, deren Typ sich beim Swap ändert, und ein `Stored`, dessen Typ sich zwischen zwei Läufen ändert: Kasten `shapes` (E17).
- GPU-Zellen beim Swap und bei der Wiederaufnahme: Kästen `gpu-swap` und `gpu-resume`.
- Ein `Stored`, das vorhanden, aber nicht lesbar ist: Kasten `host-files`.
- Der Plan, die Aktion „Zustand zurücksetzen“ und die Bewährungszeit: Kästen `plan` und `probation`.
- Das Journal einer exakten Island: weiter Kasten `journal` (Pull Request 165); unter F3 A rechnet das Modell die Wiederaufnahme einer exakten Island trotzdem, weil sie ohne Eingang von außen dasselbe ergibt wie ein Lauf ohne Neustart (ZS-29).
- Ein `Stored`, das nicht auf oberster Ebene steht: Kasten `library`, wie jede Deklaration dort (Pull Request 165, [[61-ports]]).

## Nicht in diesem Paket

| Punkt | Wohin | Grund |
| --- | --- | --- |
| Ablauf eines Swaps: Plan über das Modell hinaus, wer einen Verlust bestätigt (N20, B1 Regel 3), Klassen außer „fest“, Probelauf (B1 Regel 5), Bewährungszeit, Rückfall, zurücknehmen, Stände (N18), Angaben am Swap (N21c), Fassungen und git (N21b), Cluster (N21) | eigenes Paket „Ablauf eines Swaps“ (E19, Block 3) | Das Modell rechnet einen Swap als Schritt von einer Fassung zur nächsten; der Lebenslauf darum ist Runtime und Werkzeug |
| Gestalt alter Werte: Felder neu, entfernt, umbenannt, Typ geändert (E17 Regeln 1 bis 10 und 12), `:version`, `Migrate`, Enum-Fälle (N10), zwei Wege für alte Daten (N12 Punkt 1 und 2) | eigenes Paket „Gestalt“, mit dem, was Pull Request 191 für `:else`, `:was` und `:version` an Feldern offenlässt | Groß genug für sich. Beim Lesen fiel auf: E17 Regel 9 sagt „Beim Lesen von Platte braucht es keine“ (Bestätigung), N12 Punkt 2 sagt für gespeicherte Werte „was sich nicht zuordnen lässt, braucht eine Bestätigung“; das gehört dorthin |
| Zuordnungshinweise `:was` an Zellen und Operatoren, `:keep` (N7), `Moved`, `Keep` (N8), die Schreibweise einer Stelle | mit „Ablauf eines Swaps“ | Die Schreibweise legt N8 „Stufe 0 am Testkorpus“ zu; ohne sie ist der Rest nicht zu prüfen |
| Ressourcen beim Swap (E18), `:preload`, native Operatoren in der Abzweigung (N13), nativer Zustand (kern 4.1 Nr. 9) | NJ, Ressourcen | Das Modell kennt keine nativen Operatoren und keine Geräte |
| Zustand der Show-Engine (B2), Controls mit `:persist` (`35-speichern`, Befund N35.1), Show-Zeit | NK, NL | Die Show-Engine ist im Modell die Island `show` mit Controls ([[PORT-24]]); ihr Zustand gehört NK |
| Benannte Schritte eines Ablaufs (E16 Regel 8, N9) | NI | Die Form kommt aus NI |
| Die Leiter bei anhaltenden Fehlern, „Nie von selbst angefasst“ als Regel der Runtime, `--fresh`, Schutz vor Absturzschleifen, Trockenlauf mit eigener Kopie von `Stored` (V10), Stand eines überschriebenen `Stored` (G7 c) | NE, Werkzeuge | Runtime und Werkzeug; das Modell hat keinen Host |
| Ein `Stored` in einem Modul: hat sein Name den Namen des Moduls vor sich? Was zählt ein Swap als neuer Code, wenn sich eine Datei ändert, die `use` einbindet? | Paket „Module“ | Berührt beide Pakete; jedes nennt es, keines entscheidet es allein |
| kern 4.2 Nr. 2 (Startwert pro Platz einer Sammlung) | schon in [[COLL-14]] und [[PURE-12]] | Nur `sources` zählt den Satz nicht, weil keine Regel ihn als Quelle nennt; das ist ein kleiner Nachtrag zu diesen Regeln |
| Wer `:default` eines Controls auswertet; welcher Code, wo der Host eine Deklaration außerhalb eines Ticks auswertet | [[NR-73]] (Islands), [[NR-47]] (Restfragen) | `:else` an `Stored` ist davon berührt, sein Code steht aber schon in [[PURE-21]] |

## Belege

Nachgerechnet mit `python model/spec.py run --ticks n` auf `main` bei ec8a2da, an Programmen, die den Swap oder den Neustart ausschreiben:

| Beispiel | ausgeschriebenes Programm | Werte |
| --- | --- | --- |
| F5 B | `(let [t (+ (prev t 0) 1) x (if (< t 3) (* 10 t) (* 100 t)) h (every-when (if (= t 3) true (= t 5)) x)] h)` | 10, 10, 300, 300, 500, 500 |
| F5 A | `(let [t (+ (prev t 0) 1) x (if (< t 3) (* 10 t) (* 100 t)) h (every-when (= t 5) x)] h)` | 10, 10, 10, 10, 500, 500 |
| F5, Körper geändert | `(let [t (+ (prev t 0) 1) x (* 10 t) h (every-when (if (= t 3) true (= t 5)) (if (< t 3) x (* 2 x)))] h)` | 10, 10, 60, 60, 100, 100 |
| Z5 Swap | `(let [n (+ (prev n 0) 1)] n)`; der Startwert wird nach dem ersten Tick nicht mehr gelesen | 1, 2, 3, 4, 5, 6 |
| Z7 Wert geändert | `(let [t (+ (prev t 0) 1) n (+ (prev n 0) (if (< t 4) 1 2))] n)` | 1, 2, 3, 5, 7, 9 |
| Z7 neue Zelle | `(let [t (+ (prev t 0) 1) n (+ (prev n 0) 1) m (if (< t 4) 0 (+ (prev m 0) 10))] (if (< t 4) n (+ n m)))` | 1, 2, 3, 14, 25, 36 |
| Z7 zwei Aufrufe | `(defop schritte [(d Int)] -> Int (let [n (+ (prev n 0) d)] n))` und `(let [t (+ (prev t 0) 1) a (schritte (if (< t 4) 1 10)) b (schritte (if (< t 4) 10 1))] (+ a b))` | 11, 22, 33, 44, 55, 66 |
| Z7 Elemente | `(let [t (+ (prev t 0) 1)] (for-each [x [1 2 3] :key x] (let [c (+ (prev c 0) (if (< t 3) x (* 2 x)))] c)))` | [1\|2\|3], [2\|4\|6], [4\|8\|12], [6\|12\|18] |
| Z8 | `(let [t (+ (prev t 0) 1)] (if (< 2 t) (if (entered?) 100 t) 0))` | 0, 0, 100, 4, 5, 6 |

Die übrigen Werte (F1, F3, F4, P3, P8, Z4, Z5 Neustart, Z7 umbenannte Bindung, Operator umbenannt) sind von Hand nach den Sätzen der Empfehlungen gerechnet; der Bau rechnet sie mit `laeufe` und `swap` nach.

Gelesen: `kern.md` 1.3, 1.4, 2, 4.1, 4.2, 4.4, 7; `korpus/befunde.md` E6, E8, E16 bis E19, B1, B2, W1, W8; `nd-abschluss.md` Blöcke 1 bis 4 und die Nachträge; `ne-abschluss.md` 6.2, 6.4, 8.2; `nf-abschluss.md` Schritte 1 bis 3; `korpus/35-speichern.fuga`, `20a-hotswap-vorher.fuga`, `20b-hotswap-nachher.fuga`, `swap-durchspiel.md`, `aenderungen/aufgaben.md`; SZ-05, SZ-06, SZ-07; die Branches der Pakete Islands (165), Typen (191), Übergänge (199) und Restfragen (206).

## Was danach passiert

1. Eine Durchsicht mit frischem Kontext hält jeden Punkt gegen den entschiedenen Text; ihre Einwände kommen in dieses Dokument, bevor die erste Karte geht.
2. Die Karten kommen, wenn du sagst, dass du bereit bist, nach denen der Pakete Übergänge und Restfragen: fünf, eine nach der anderen.
3. Danach, wenn Pull Request 165 und 191 auf `main` sind, baut der Pull Request dieses Pakets die Entscheidung ADR-0074, die Regeln mit ihren Beispielen, die Zusagen ZS-26 bis ZS-29 und den Code: die Deklaration `Stored`, Läufe mit Neustart und den Swap im Modell. Der Pull Request ist dann Klasse C und gemergt wird nur auf dein „merge PR n“.
