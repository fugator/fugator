---
status: draft
date: 2026-12-15
---
# Szenarien 8 bis 15: was sie finden, und drei Vorschläge

Arbeitsdatei, nichts hier ist entschieden. Johannes hat am 15.12.2026 die Szenarien noch einmal durchgesehen und fünf neue gewollt: Projection Mapping, eine generative GPU-Simulation und eine Bibliothek für mehrere Shows (11:34 UTC), dazu eine Timeline mit Spuren und einem Automaten (11:38 UTC) und ein Beispiel, das etwas Komplexes in reinen Funktionen rechnet (12:20 UTC), mit der Frage, wie weit reines FP auf der GPU klappt (12:21 UTC). Sie stehen als volle Seiten unter `product/`: [[SZ-08]], [[SZ-09]], [[SZ-10]], [[SZ-11]] und [[SZ-12]]. Zu einer Touch-App und einem Game wollte er ein Brainstorming (11:34 UTC), zu einem Editor für den User auch (11:52 UTC). Die drei stehen unten als Vorschläge SZ-13 bis SZ-15 mit Lage und grobem Ablauf; ob sie volle Seiten werden, entscheidet er.

Die Seiten selbst ziehen keine Schlüsse und nennen nur Fragen, die es schon gibt. Was die fünf beim Schreiben gefunden haben, steht hier, je Punkt mit dem Paket, zu dem es gehört. Geprüft an `main` bei 208e4a1, mit `python model/spec.py run`; die offenen Pakete aus ihren Zweigen: Module (Pull Request 212), Übergänge (199), Speichern und Laden (211), Restfragen (206).

## Was SZ-08 bis SZ-12 finden

### SZ-08 Projection Mapping

| Nr. | Befund | gehört zu |
| --- | --- | --- |
| 8.1 | Die ganze Wand ist 3552 × 1080, kein Vielfaches der Bezugsgröße 1920 × 1080; `(rel k)` nimmt nur einen Faktor (`(rel 1.0 2.0)` hält an `signatures`). Ein Bild in Wandgröße lässt sich deshalb nicht schreiben, solange [[NR-79]] offen ist. Das Programm umgeht es: Jeder Beamer liest den Film an seiner Stelle der Wand. Für Inhalt, der erst im Programm entsteht und dann über beide Beamer verteilt wird (eine Simulation über die ganze Wand), geht das nicht. | [[NR-79]], Raster |
| 8.2 | Drei Ausgänge verschiedener Größe in einer Island: Die Bezugsgröße ist der erste ([[RASTER-16]]), der Würfelbeamer mit 1280 × 800 rechnet in 1920 × 1080 und wird am Ausgang gestreckt. In seiner eigenen Größe zu rechnen, braucht eine eigene Island mit `:size` (Kasten `island-rasters`) oder eine Form für die Größe eines Ausgangs. Weil die Ecken im Raum von 0 bis 1 stehen ([[RASTER-12]]), stimmt das Bild mit `:fit :stretch` trotzdem. | Ausgänge (Kasten `outputs`), NK |
| 8.3 | Wer entzerrt und überblendet: das Programm, wie hier, oder der Host über das Venue? Der Korpus kennt beides: `(Output links :display 2 :warp "links.warp")` und `(Surface wand :outputs [links rechts] :blend (EdgeBlend :overlap 0.15 :gamma 2.2))` in `projekt/venue-tour.fuga`, `output` auf eine `Surface` (L4), `:raw` zum Einmessen (N39.6). Die Gruppe NH nannte das Venue „neu und wichtig“ (so zitiert im Paket Module, Abschnitt „Nicht in diesem Paket“); es braucht ein eigenes Paket. | Venue, NK |
| 8.4 | Der Raum für 2D ist entschieden: von 0 bis 1, erste Zeile oben, derselbe für `generate`, `sample` und `draw` ([[RASTER-12]], [[ADR-0058]] F5). Er gilt je Raster. Das Band läuft aber in Koordinaten der Wand, die Muster der Würfelseiten in Koordinaten der Seite, das Gitter in denen des Ausgangs; zwischen ihnen rechnet das Programm selbst um (`wand-u`, die Homographie). Einen Raum über mehrere Ausgänge kennt die Sprache nicht; im Korpus wäre es die `Surface` aus 8.3. | Venue, Zeichnen |
| 8.5 | `homographie`, `project` und `inside-unit` sind Bibliothek; Vektoren kennt das Modell nur als Lage von `texel` und `sample`. Die Ecken sind eine Liste; im GPU-Körper wäre sie nur über `bounded` lesbar ([[GPU-42]]). Das Programm rechnet die Homographie deshalb auf der CPU, und der GPU-Körper liest nur die fertige Matrix ([[GPU-11]]). Das ist der Weg, den W7 meint; ein Hinweis, wenn jemand die Liste im Delegate liest, wäre hilfreich. | GPU-Platzierung, NM |
| 8.6 | `Color` ist linear ([[RASTER-53]]), also addieren sich die Rampen der beiden Beamer im Licht richtig zu 1. Was die Beamer selbst nicht linear machen (Schwarzwert in der Naht doppelt), kommt in der Sprache nicht vor; das Gamma der Ausgabe ist Sache des Ausgangs. | Ausgänge |
| 8.7 | `select` im Delegate von `generate` hält an `signatures` („select ohne Raster“); im Delegate wählt `if` je Texel ([[RASTER-38]]). Das ist richtig, aber leicht falsch zu schreiben: Ein Hinweis „im Delegate `if` statt `select`“ wäre billig. | Raster, Werkzeuge |

### SZ-09 Generative GPU-Simulation

| Nr. | Befund | gehört zu |
| --- | --- | --- |
| 9.1 | Gray-Scott braucht zwei Stoffe je Texel: ein Raster von Records ([[RASTER-07]], [[RASTER-08]]). Das Modell hält an `defrecord`; die Kerne legen die Stoffe in zwei Schichten eines Volumens. Mit dem Paket Typen (191) rechnet das Modell Records. | Typen (191), Raster |
| 9.2 | Nachbarn in 2D brauchen eine Lage aus zwei `Int`. `ivec2` steht nicht im Korpus, und das Modell kennt es nicht ([[RASTER-12]]); `texel` liest in 2D nur an `p.px`. Ohne `ivec2` liest ein Programm seine Nachbarn mit `sample` und `:filter :nearest`, was umständlich ist. | Raster, NM |
| 9.3 | Teilschritte vom Pult gehen, wenn `:max` dasteht ([[GPU-46]]); ohne ist es `E-SCHLEIFE-02`. Ein Fluid, das seinen Druck rechnet, bis der Rest klein ist, schreibt man natürlich mit `iterate-until` nach einem Wert der GPU, und das ist `E-GPU-02` ([[GPU-47]]). Das Muster „Schrittzahl im `prev`, nachgeregelt über `readback`“ steht in der Regel; ein Beispiel dafür in der Meldung wäre hilfreich. | GPU-Platzierung |
| 9.4 | Wann ein Feld seine Größe ändert, wenn die LED-Wand umgestellt wird, und welche es dann hat, fragt [[NR-84]]. Unter Antwort 1 bliebe das Feld hier bei 1024 × 1024, weil `schritt` über `(size-of c)` erzeugt und jedes Raster, auf das es trifft, diese Größe hat; unter Antwort 2 und 3 wächst es mit der Wand auf 2048 × 2048. Für eine Installation, die tagelang läuft, ist das keine Randfrage. | [[NR-84]] |
| 9.5 | Ein bildgenauer Export geht nicht in `:exact`, weil Zustand auf der GPU dort ein Fehler ist ([[GPU-32]]); zwei GPUs dürfen so weit voneinander abweichen, wie WGSL es zulässt ([[AN-03]]), und weil das Muster kleine Unterschiede verstärkt, können zwei Rechner nach einer Weile verschiedene Muster zeigen. Ein eigenes Szenario „Offline rendern“ (auf der Liste vom 15.12.2026, nicht gewählt) würde zeigen, was ein Export dann zusagt. | NI, Szenario später |
| 9.6 | Acht Hände über `(bounded haende 8)`; was mit der neunten geschieht, sagt [[COLL-12]] (abgeschnitten, Warnung). Für ein Publikum ist das eine Entscheidung des Programms, die man sehen sollte. | Werkzeuge |
| 9.7 | 16 Teilschritte je Bild sind 16 Passes über ein Feld von 1024 × 1024 mit einem Raster, das zwischen ihnen wechselt; was das kostet und welcher Speicher steht, soll `explain` zeigen (kern 6.5). Eine Regel zum Budget gibt es nicht. | GPU-Platzierung |

### SZ-10 Bibliothek für mehrere Shows

| Nr. | Befund | gehört zu |
| --- | --- | --- |
| 10.1 | Welche Datei welches Modul enthält, sagt nach P9 des Pakets Module das Projekt, nicht die Sprache; daraus wird kein Satz. MOD-33 (Pull Request 212) zählt zum Programm jedes „Modul des Projekts“, das über `use` zu erreichen ist. Wie ein Modul, das zwei Projekte teilen, in beide kommt und welche Fassung jedes nimmt, sagt damit auch kein Text; der Korpus hat dafür `fugator.toml` mit `[dependencies]` und Versionen (P.1). Für eine Bibliothek, die zwei Shows teilen, ist das die erste Frage, und sie gehört an das Projekt. | Projekt (P9), Werkzeuge |
| 10.2 | Das Programm des Stands bekommt heute `E-NAME-02` (zwei `glow` in einem Block), nach dem Bau von 212 nicht mehr (MOD-03). Der Bau ändert also ein Urteil; das Dokument des Pakets erwartet das schon für den Korpus. | Bau von 212 |
| 10.3 | Ändert das Studio die Bibliothek, während eine Show läuft, ist das ein Swap über Module: Was zählt als neuer Code, wenn sich eine Datei ändert, die `use` einbindet? Das Paket Module gibt die Frage an Speichern und Laden. | Speichern und Laden (211) |
| 10.4 | Eine Deklaration in der Bibliothek, etwa `(Control fx-tempo …)`, gibt es im Programm einmal (MOD-15); jede Show, die die Bibliothek benutzt, hat dann ein Control `fx-tempo` im Pult. Ein Control, das nur die Bibliothek braucht, soll im Pult nicht erscheinen (P.6); `:private` (MOD-26) macht den Namen privat, sagt aber nichts über das Pult. Zwei Fassungen derselben Bibliothek mit verschiedenen Einstellungen in einer Show gehen nicht. | NK, Module |
| 10.5 | Ein privater Operator mit Zustand hinter einem öffentlichen behält seinen Zustand je Aufrufstelle ([[DEFOP-03]]); ruft eine Show den öffentlichen an einer Stelle in einem Zweig und an einer zweiten auf, hält das Modell am Kasten `instances`. In einer Bibliothek merkt das der Autor nicht, nur die Show. | [[52-defop]], Werkzeuge |

### SZ-11 Timeline mit Spuren

| Nr. | Befund | gehört zu |
| --- | --- | --- |
| 11.1 | Ein Timecode wie `00:04:30:00` ist ein Blatt, das mit einer Ziffer beginnt; was es ist, fragt [[NR-43]]. Das Programm hält an acht Stellen daran. | Restfragen (206) |
| 11.2 | Wem gehört die Position, die Stelle der Timeline, an der gespielt wird? Der Korpus gibt der Timeline eine Uhr (`(Timeline Stueck :clock tc …)` in Korpus 10 und 29, SZ-05); hier ist die Timeline Daten, die das Programm an einer Zeit liest (`(track Stueck wind :at k)`), und jede Island führt die Position selbst. kern 7 Nr. 4 sagt nur, dass `tick-dt` „nie an der Zeit einer Timeline“ hängt. Welche Form die Sprache meint, gehört zu den Deklarationen (`Timeline`, `Track`, `Clip`, `Key`, `Marker`). | NK, NI |
| 11.3 | Springt die Position, verlieren die Funken ihre Geschichte. Das Programm wählt: neu beginnen, wenn sie zurückgeht, weiterlaufen, wenn sie vorgeht. Korpus 29 nennt vier Antworten (N29.1: `:continue`, `:reset`, `:preroll`, `:replay`); entschieden ist keine. | NI |
| 11.4 | Sprünge müssen in allen Islands an derselben Stelle der Timeline geschehen. Der Ton springt auf das Sample genau nur, wenn er den Plan vor dem Ende des Durchgangs kennt; eine Nachricht kommt frühestens im nächsten Tick an ([[ISLAND-03]]). Das Szenario gibt Go deshalb eine Sekunde Vorlauf, sonst wirkt es einen Durchgang später; die Sekunde ist eine Wahl der Show. Nötig ist nur, dass der neue Plan beim Ton ankommt, bevor dessen Position die Grenze erreicht. Eine Form für „ab der nächsten Grenze“ (wie die Taste auf der nächsten Eins in [[SZ-01]]) gibt es nicht; jedes Programm baut sie selbst. | NI, Bibliothek |
| 11.5 | Überblenden an zwei Stellen: am Clip der Spur (`:fade-in 2.0`, Sache des Hosts) und im Programm (`xfade … :time 3.0`). `befunde.md` hält dasselbe für Cue und `xfade` fest („Zwei Uhren für einen Übergang“). Das `xfade` im Programm mischt zwei Bilder; nach den Sätzen von Pull Request 199 hat nur `Float` eine Instanz von `Lerp` (N5), sonst ist es `E-TYP-12` (N19), und `xfade` über Raster mit `Lerp` für `Color` gibt das Paket an „Raster und GPU mit NM“. Eine Show, die ein Bild nach Schwarz blendet, braucht diese Antwort. | NK, Raster und GPU mit NM |
| 11.6 | Marker mit Wirkung beim Sprung (N29.4) meidet das Programm: Das Saallicht ist eine Spur aus Keyframes, also eine Funktion der Zeit. Ein Cue, der einmal ausgelöst wird (Ton, Pyro), bräuchte die Art des Markers aus N29.4. | NK, NI |
| 11.7 | Nach einem Absturz läuft `ablauf` mit `:resume` weiter, aber die Positionen in `main` und `klang` beginnen bei 0:00: Sie sind Zustand dieser Islands. Eine Position, die einen Neustart übersteht, gehört in eine Island mit `:resume`, und die anderen müssten sie von dort lesen, ohne die Genauigkeit des Tons zu verlieren. | Speichern und Laden (211) |
| 11.8 | Scrubben im Ton fehlt: In der Probe schweigt der Ton. Wie ein Clip auf einer Tonspur klingt, wenn die Position von Hand bewegt wird, sagt kein Text. | NK |

### SZ-12 Garten aus reinen Funktionen

| Nr. | Befund | gehört zu |
| --- | --- | --- |
| 12.1 | `gestalt` rechnet in jedem Bild jedes Wort neu, bis zu 4096 Striche je Pflanze, obwohl sich das Ergebnis nur ändert, wenn eine Pflanze eine Generation weiter ist oder der Wuchs sich ändert. Eine reine Funktion könnte die Engine zwischenspeichern; ob sie es darf und ob `explain` es zeigt, sagt kein Satz. Eine Regel für Optimierungen steht nur für Raster und GPU ([[GPU-12]]: Uniform-Hoisting, Fusion, Verschmelzen von Passes), und Zwischenspeichern nennt sie nicht. Korpus 31 fragt dasselbe (N31.9). | Optimierung, kern 6.5 |
| 12.2 | Rekursion über Listen rechnet das Modell nicht: Ein `defop` nimmt dort nur `Int`, `Float` und `Bool` ([[DEFOP-02]]). Das Wort wächst im Kern deshalb mit `iterate`; rekursiv rechnet nur die Zahl der Striche. | Typen (191), Modell |
| 12.3 | Die Regeln sind der natürliche Kandidat für eine Funktion als Argument, `(wachse wort n regel)`: Dann tauscht ein Control die Regel. kern 3 Nr. 4 erlaubt es; das Modell hält über den Delegate hinaus am Kasten `function-values` an ([[FN-05]]). | [[50-fn]] |
| 12.4 | Listen aneinanderhängen geht nur mit `fold` und `append`; eine Form, die eine Liste von Listen zusammenfügt, fehlt (Korpus 31, N31.3). | NM |
| 12.5 | Auf die GPU kommen Zahlen, keine Struktur: Das Wort und die Striche entstehen auf der CPU und gehen als Liste unter `bounded` oder als Eingabe von `draw-lines` auf die GPU ([[GPU-11]]). Bei zwölf Pflanzen mit der zweiten Regel sind das 49 152 Striche in jedem Bild. Wie groß ein Wert werden darf, sagt kern 3 Nr. 6 nur so: „Über der Größengrenze entsteht er nicht.“ Dann hätte der ganze Garten keinen Wert. | NE, Grenzen |
| 12.6 | Die Zusage `:gpu` hält am Kasten `options` ([[GPU-21]]). Sie wäre die Probe, ob ein reiner Operator auf die GPU kann, bevor ihn jemand dort aufruft; heute zeigt es erst der Aufruf. | GPU, Modell |

## Vorschläge

### SZ-13 Touch-App

**Lage.** Ein Multitouch-Tisch im Museum, 4K, vier Besucher zugleich. Auf dem Tisch liegen Karten mit Bildern; man zieht sie mit einem Finger, dreht und zoomt sie mit zweien. Wo ein Finger aufliegt, ziehen Teilchen hinter ihm her und klingen nach dem Abheben in einer Sekunde aus. Am Rand liegen Knöpfe (Sprache, Zurücksetzen) und ein Regler für die Lautstärke. Nach 60 s ohne Berührung räumt der Tisch auf und zeigt eine Einladung.

**Grober Ablauf.** Finger 1 legt sich auf Karte A und zieht sie; Finger 2 kommt auf dieselbe Karte, und sie dreht und skaliert sich mit; ein Finger geht vom Tisch, die Karte bleibt beim anderen; ein zweiter Besucher tippt einen Knopf, während der erste zieht; ein Finger verschwindet für zwei Bilder (Rauschen des Sensors), und nichts springt; 60 s Ruhe, der Tisch räumt auf.

**Was zu Fuga passt.** Zustand je Finger ist Zustand je Element mit `:key` über die Id des Fingers (Sammlungen, [[ADR-0052]]); `(entered?)` je Element ist das Aufsetzen ([[46-entered]]). Das Ausklingen der Teilchen ist `retain` mit `weight` (Übergänge, 199, Karte 4 B). Die Logik läuft in einer Island auf dem Raster wie in Korpus 36; Leerlauf ist ein Zähler mit `reset-when`.

**Was fehlt.**
- Treffer: Welche Karte liegt unter dem Finger? Gegen Geometrie auf der CPU geht es; gegen etwas, das nur auf der GPU existiert, nur über `readback`, ein oder zwei Bilder zu spät (N36.2, [[GPU-55]]). Der Raum, in dem gezeichnet wird, ist entschieden ([[RASTER-12]]: 0 bis 1, erste Zeile oben); in welchem Raum eine Berührung ankommt, sagt kein Text, und sie gehört zu einem Ausgang (N36.1).
- Gesten über zwei Finger: Drehen und Zoomen ist ein Automat je Paar aus Karte und Fingern (N36.7); zwei Sammlungen über eine Id zu verbinden ist ein Join (N36.3), für den es keine Form gibt.
- Elemente der Bedienung: Knopf, Regler, Fokus, Texteingabe. W6 nennt eine Deklaration `Ui`; was sie ist, gehört zu NK. Textsatz und Grapheme stehen in N36.4 und N36.5.
- Wie schnell: Ein Finger soll im selben Bild wirken. Über eine Island kommt er frühestens im nächsten Tick an ([[ISLAND-03]]); direkt in `main` gelesen, im selben.

**Wo das Modell anhält.** `Touch` als Quelle (`sources`), `retain` und `xfade` bis zum Bau von 199, `draw` (nicht im Modell), Records bis 191, Text.

**Berührt.** Sammlungen, Eintritt, Übergänge, Zeichnen, NK (Geräte, `Ui`), eine mögliche Gruppe „Eingabe und Gesten“.

### SZ-14 Game

**Lage.** Ein Arcade-Spiel auf der LED-Wand im Foyer für zwei Spieler mit Gamepads. Jeder steuert ein Schiff und schießt; Gegner kommen in Wellen, Treffer geben Punkte, nach zehn Wellen kommt das nächste Level, drei Leben, dann Game Over. Die Taste Start beginnt neu; der Highscore übersteht jeden Neustart des Rechners. Ohne Spieler läuft ein Vorführmodus, der ein aufgezeichnetes Spiel wiedergibt.

**Grober Ablauf.** Vorführmodus, Start, Welle 1, ein Schuss trifft zwei Gegner im selben Bild, Spieler 2 verliert ein Leben, Pause durch beide Spieler (die Zeit steht), Level 2, Game Over, neuer Highscore, Neustart des Rechners, Highscore steht noch, Vorführmodus spielt dasselbe Spiel Bild für Bild wieder.

**Was zu Fuga passt.** Der Spielzustand ist ein Enum mit `fold` über Events wie der Automat in [[SZ-07]]. Ein neues Spiel ist `reset-when` auf Start; ein Level ebenso. Pause ist `if`: Die Zeit steht (kern 7 Nr. 10). Die Spiellogik läuft in einer Island mit festem Takt; mit `:exact` und einem festen Zufall (kern 4.6) wird das Spiel wiederholbar, und der Vorführmodus spielt ein Journal ab. Der Highscore ist ein `Stored` (Speichern und Laden, 211).

**Was fehlt oder klemmt.**
- Kollision zweier Mengen: Schüsse gegen Gegner. `for-each` über zwei Pools ist auf der GPU ein Fehler ([[GPU-38]]), `fold` über einen GPU-Pool auch ([[GPU-34]]). Auf der CPU ist es n mal m; schneller ginge es mit einem Gitter, das `draw` mit `:into` füllt und `generate` liest. Punkte müssen auf der CPU genau sein, also über `readback` ein Bild später oder ganz auf der CPU (`:domain :cpu`).
- Wirkungen aus einem Treffer: ein Ton, eine Explosion. `send` je Element im GPU-Körper ist `E-GPU-12` ([[GPU-36]]); Treffer müssen als Daten zurück und auf der CPU zu Events werden.
- Neue Gegner mit Identität: `new-id` (kern 4.6) hält im Modell an `library`.
- Eingabe: Gamepads als Geräte (NK); Flanken wie `rising` feuern bei der Geburt nie (kern 4.4 Nr. 6), was beim Neustart eines Levels überrascht.
- Zeitlupe nach dem letzten Treffer: Die Zeit einer Island langsamer laufen zu lassen, kennt die Sprache nicht; `tick-dt` ist Show-Zeit (kern 7 Nr. 4).
- Level aus Dateien: Kacheln als Raster von `Int` aus einer Datei; Lesen von Dateien gehört zu Speichern und Laden oder NK.

**Wo das Modell anhält.** Records und `match` bis 191, `new-id`, Geräte, `Stored` bis 211, `draw`.

**Berührt.** Sammlungen, GPU (Pools), Islands und `:exact`, Speichern und Laden, Zufall und Identität (kern 4.6), Eingabe.

### SZ-15 Editor für den User

**Lage.** Eine Künstlerin baut ihre Show in der Probe, im Editor von Fugator: Text, daneben dieselbe Show als Patch aus Knoten, ein Pult aus ihren Controls und eine Timeline. Die Show läuft dabei weiter, ein Techniker schaut zu. Geprüft wird hier nicht die Show, sondern ob sich Fuga gut bearbeiten lässt.

**Grober Ablauf.**

| Schritt | Was sie tut | Was es prüft | berührt |
| --- | --- | --- | --- |
| 1 | zieht im Patch eine Verbindung | der Text ändert sich an genau einer Stelle; was sie selbst geschrieben hat, bleibt, wie es ist | kern 2 Nr. 10: „Die Datei ist die Wahrheit … Werkzeuge ändern gezielt; die kanonische Form gilt für neu Geschriebenes und als Formatierer“ (W2) |
| 2 | zeigt auf `(prev x 0)` | sie sieht den Verlauf der letzten Ticks, ohne dass sich die Show ändert; auch je Element eines `for-each` und in einem `fn` | `explain` (kern 6.5); ein Blick darf nichts ändern, auf der GPU kann er aber die Rundung ändern (`ne-abschluss.md`, P14); ein `fn` hat keinen Zustand ([[FN-02]]), gezeigt wird je Kontext |
| 3 | tippt halb fertigen Text | die Show läuft unverändert weiter, bis sie einreicht | `befunde.md`: getippter Text gilt erst mit dem Einreichen (W2) |
| 4 | speichert eine Änderung | vorher zeigt der Editor, welcher Zustand verloren geht und welche Stelle neu eintritt, und fragt nur dort | kern 7 Nr. 19 (Swap), Speichern und Laden (211), Kasten `hints` |
| 5 | öffnet das Pult | aus `Control` mit `:default` und `:range` und aus Enums wird ein Pult; private Controls fehlen darin | [[NR-73]], P.6, MOD-26 (212), `Ui` (NK) |
| 6 | sieht einen Fehler in einem anderen Modul | der Befund steht an der Zeile, an der sie etwas ändern muss, und dort, wo sie sie erreicht hat | ADR-0075 (212, T1): der Treiber zählt Befunde am `use` |
| 7 | benennt `glow` um | alle Module ändern sich, `fx/glow` unter `:as` auch, private Namen anderer Module nicht | MOD-19, MOD-21, MOD-26 (212), A3.3 |
| 8 | verschiebt einen Clip auf der Timeline | die Zeiten der Keyframes im Text ändern sich mit | [[SZ-11]], [[NR-43]], `Timeline` (NK) |
| 9 | macht drei Schritte rückgängig | der Text ist wieder, wie er war; ob der Zustand der Show mit zurückgeht, ist eine Frage des Swaps | Speichern und Laden (211) |

**Was fehlt.** Fast alles hier ist ein Werkzeug, nicht die Sprache. Die Sprache muss es aber möglich machen: eine Stelle, die über Änderungen hinweg dieselbe bleibt (die Zuordnung eines Swaps, N8 in `nd-abschluss.md`), eine kanonische Form, die ein Werkzeug schreiben kann, ohne fremden Text umzustellen, und Befunde mit Ort. Ein Formatierer steht nirgends im Modell. Wie die Darstellung als Patch aussieht, ist offen.

**Wo das Modell anhält.** Das Modell prüft Programme, keinen Editor. Prüfen ließe sich: dass der Formatierer die Bedeutung nicht ändert (ein Gesetz wie [[ZS-20]] bis [[ZS-24]]), und dass ein Blick keinen Wert ändert (wie [[ZS-10]]).

**Berührt.** W2, kern 2 Nr. 10, kern 6.5, kern 7 Nr. 19, Module (212), Speichern und Laden (211), NK.
