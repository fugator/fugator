# Lichtpult-Konzepte für unsere Sprache

Recherche vom 23.11.2026. Untersucht wurden grandMA3 (MA Lighting), ETC Eos, High End/ETC Hog 4, ChamSys MagicQ, Avolites Titan und Obsidian Onyx. Gesucht waren **Konzepte**, nicht Bedienknöpfe.

**Quellenlage.** Grundlage sind vor allem die Online-Manuals der Hersteller: das grandMA3 User Manual 2.x auf help.malighting.com, die Eos Family Online Help und die Hog-4-Dokumentation auf etcconnect.com, manual.avolites.com, support.obsidiancontrol.com sowie die GDTF-Spezifikation auf gdtf-share.com. Die alten ChamSys-Handbuch-URLs (secure.chamsys.co.uk) leiten inzwischen auf die Startseite um. Für MagicQ habe ich deshalb Knowledge-Base-Artikel und eine Manual-Kopie auf manualslib verwendet. Alle Quellen stehen am Ende in einer Liste. Wo eine Quelle eine Aussage nicht trägt und es meine eigene Ableitung ist, steht „(Ableitung)“ dabei.

**Legende**
- Abbildung: **(a)** durch ein bestehendes Konzept schon abgedeckt, **(b)** braucht eine Erweiterung eines bestehenden Konzepts, **(c)** wäre ein neues Sprachkonzept.
- Priorität: **U** = unverzichtbar, **W** = wertvoll, **N** = nett, **–** = nicht relevant für uns.
- Spalte „Über Licht hinaus“: ++ = gilt direkt auch für Projektion, Partikel, Video und Audio; + = teilweise; 0 = nur Licht.

---

## 1. Übersichtstabelle

| # | Konzept | Pulte | Problem im Showbetrieb | Abbildung | Prio | Über Licht hinaus |
|---|---|---|---|---|---|---|
| 1 | Tracking vs. Cue-Only (inkl. Trace) | MA3, Eos, MagicQ, Hog | Eine Änderung soll gezielt nach vorn wirken oder auf einen Cue begrenzt bleiben | (b) `cues` um Delta-Semantik erweitern | U | ++ |
| 2 | Block/Unblock, Assert/X-Assert, Release, Break, Allfade | MA3, Eos, Hog | Kontrollierte Ausnahmen vom Tracking, robuste Blackouts, Neustart-Punkte | (b) `cues` | U | ++ |
| 3 | Move in Black / Mark / AutoMark / Move When Dark / Preheat | MA3, Eos, MagicQ | Umstellungen unsichtbar vorbereiten | (c) „Prepare-when-hidden“ | U | ++ (Video-Preroll, Shader-Warmup, Partikel-Warmlauf) |
| 4 | Programmer (aktive/inaktive Werte, Freeze, Clear-Stufen) | alle | Live-Eingriff als temporäre Ebene, die man dann speichert oder verwirft | (b) Werte-Ebene + `presets` („Live-Eingriff hat Vorrang“) | U | ++ |
| 5 | Selektion, Gruppen, Selektionsreihenfolge, Grid (MAtricks) | MA3, Hog, Avolites | Viele gleichartige Instanzen strukturiert ansprechen | (c) Selektion als Wert | U | ++ (Partikel-Emitter, LED-Kacheln, Layer, Avatare) |
| 6 | Fan/Spread über die Selektion (Werte, Zeiten, Phase) | Hog, MA3 (MAtricks-Layer), Avolites | Verläufe und Staffelungen ohne Einzelprogrammierung | (c) `spread` als Teil der Selektion | U | ++ |
| 7 | Fixture-Profile / GDTF, physikalische Einheiten, Abstraktion | GDTF, Hog, MA3 | Hersteller-DMX verbergen, Geräte austauschbar machen | (b) Typen/`defsignal`-Einheiten auf Ausgaben übertragen | W | + |
| 8 | Attribut-Familien (Feature Groups, Kinds, Activation Groups) | MA3, Hog, GDTF | Filter, Timing und Paletten nach Familie | (b) Tags an Parametern | W | ++ |
| 9 | HTP/LTP-Merge | alle | Mehrere Quellen steuern denselben Parameter | (c) Merge-Policy pro Parametertyp | U | ++ |
| 10 | Priority-Levels (Super…Lowest, numerisch, Override-Listen) | MA3, Hog, Eos, Onyx, Avolites | Schutz wichtiger Zustände vor späteren Quellen | (c) Arbitration-Stack (zusammen mit #9 und #12) | U | ++ |
| 11 | Persist on Override / Off when Overridden / Stomp | Hog, MA3, Eos | Was passiert mit einer überdeckten Playback-Quelle? | (b) `cues`/`presets` | W | ++ |
| 12 | Release-Policy (Release Mask, Release to Home, Release-Zeit) | Avolites, Hog, MA3 | Wohin fällt ein Wert zurück, wenn seine Quelle endet? | (c) Teil des Arbitration-Stacks | U | ++ |
| 13 | Park | MA3, Eos | Einen Ausgang hart festhalten, z. B. wegen eines Defekts oder aus Sicherheitsgründen | (b) Output-Stufe + `:fallback` | W | ++ (Projektor-Shutter, Audio-Mute) |
| 14 | Grand Master / Blackout / Inhibitive Submaster (Limit) | alle, Eos (inhibitive) | Globale Begrenzung, Not-Aus | (b) Output-Master, Merge-Modus `:limit` | U | ++ |
| 15 | Highlight / Lowlight / Solo | MA3, Hog | Geräte im Rig identifizieren, ohne Daten zu verändern | (b) Editor-Overlay (Rolle editor) | W | ++ (Projektor, Kachel, Emitter finden) |
| 16 | Executors/Playbacks, Fader-Modi (proportional, I-Master, Split/AB, Q-Blender) | MA3, Eos, Onyx | Ein physischer Regler mit klarer Bedeutung | (a)/(b) `bindings` + `defcontrol` | W | ++ |
| 17 | Mehrere Cue-Stacks parallel, Background-Liste | Eos, MA3, Hog | Unabhängige Bühnen- und Show-Ebenen gleichzeitig | (b) `cues` + Arbitration | U | ++ |
| 18 | Chaser | alle | Schleifen und Lauflichter | (a) `cues` mit Follow + Wrap bzw. `timeline` :loop | N | + |
| 19 | Cue Parts / Multipart Cues | MA3, Eos | Ein GO, mehrere Teilbewegungen mit eigenem Timing | (b) `cues` | W | ++ |
| 20 | Trigger-Typen (Go, Follow, Hang, Time, Sound, BPM, Timecode), Wrap/Restart | MA3, Eos, Onyx | Automatische Abläufe, musikgebunden | (a)/(b) `cues` + `defsignal` | W | ++ |
| 21 | Paletten/Presets referenziert vs. direkt, Scope Selective/Global/Universal, Embedded | MA3, Hog, Eos | Eine Änderung soll alle Cues aktualisieren, auch beim Tausch von Geräten (Touring) | (b) `presets` + Defaults-Kaskade | U | ++ |
| 22 | Recipes (MA3) | MA3 | Looks als Rezept statt als fester Wert; „Cooking“ | (a) die Sprache selbst + (b) „cook“ als Snapshot | W | ++ |
| 23 | Store/Update-Modi (Cue Only, Original Content Only, Add New, Merge/Overwrite) | MA3, Eos, MagicQ | Wohin wird ein Live-Eingriff zurückgeschrieben? | (c) Provenance + Write-back | U | ++ |
| 24 | Timing-Schichten (Cue → Feature Group → individuell → Executor Time → Rate) | MA3, Eos (Discrete Timing) | Feines Timing ohne viele Cues | (b) `presets` Attribut-Timing + Timing-Kaskade | W | ++ |
| 25 | Speed Master / Rate Master / Timing Master / Tap/Learn | MA3, MagicQ, Avolites | Effekte und Fades live an die Musik binden | (b) benannte Tempo-Clocks in Islands | U | ++ |
| 26 | Cue-Transition-Kurven, Accel/Decel | MA3 | Bewegungsqualität | (a) Lerp + Easing pro Typ | N | ++ |
| 27 | Phaser (MA3): Steps, abs/rel, Width, Transition, Phase, Measure | MA3 | Periodische Bewegung als Daten, über die Selektion phasenverschoben | (b) `timeline` :loop + `spread :phase` + relative Merge | U | ++ |
| 28 | Effects (Eos): Step/Absolute/Relative, Entry/Exit, Duration, Grouping, Scale | Eos | Effekte relativ zum Grundwert, sauberer Ein- und Ausstieg | (b) wie #27 + Crossfade-Region | U | ++ |
| 29 | Shapes/Key Frame Shapes (Avolites), Pixel Mapper | Avolites, MagicQ, Hog | Formen, Spread und Offset; Frames als Paletten-Referenzen | (b) wie #27 | W | ++ |
| 30 | Worlds / Filters / Partitions / Playback-Filter | MA3, Eos | Mehrere Programmierer und Rollen ohne Kollision | (b) Rollen um Scopes und Masken erweitern | U | ++ |
| 31 | Blind / Preview (eigener Datenpool) | MA3, Eos, Hog | Vorbereiten, ohne dass das Publikum es sieht | (b) Shadow-Island (Fork des Tick-Logs) | U | ++ |
| 32 | Visualizer/Previz (3D-Viewer, Augment3d, MVR) | MA3, Eos | Programmieren ohne Bühne | (b) Rolle viewer + Raummodell | W | ++ |
| 33 | Session, Master-Wahl, Backup, Clients | MA3, Eos, MagicQ | Ausfallsicherheit, mehrere Pulte | (a) Tick-Log-Replikation + (b) Master-Wahl/Failover | U | ++ |
| 34 | Multi-User mit Rechtestufen und User-Profilen | MA3, Eos, Hog | Wer darf was, und wessen Einstellungen gelten? | (a) Rollen/Rechte, (b) feinere Stufen | W | ++ |
| 35 | Makros, Cue-Commands, Plugins (Lua) | MA3, Onyx, Hog | Automatisierung, Erweiterbarkeit | (a) die Sprache selbst | N | ++ |
| 36 | Timecode-Shows, Live-Record mit Auto Simplify | MA3, Avolites | Synchronisation mit Musik/Video, Programmieren durch Einspielen | (a) `timeline` + `defcontrol :write` + `fit-curve` | W | ++ |
| 37 | Agenda (kalendarische Ausführung) | MA3 | Installationen im Dauerbetrieb | (a) `schedule` | W | ++ |
| 38 | Snapshots / Magic Sheets (UI-Zustände, eigene Oberflächen) | Eos | Persönliche Bedienoberflächen | (a) UI-as-patch | N | ++ |
| 39 | Show-Datei-Verwaltung (Backups, Templates, Import) | MA3 | Versionierung, Vorlagen | (a) git + Content-Store | N | ++ |

---

## 2. Details pro Konzept

### 1. Tracking vs. Cue-Only (inkl. Trace)

**Was es ist.** Bei Tracking speichert ein Cue nur die *Änderungen* (Move Instructions). Nicht geänderte Werte laufen aus früheren Cues weiter („tracken“), bis eine neue Move Instruction kommt. Cue-Only begrenzt eine Änderung auf einen einzelnen Cue.

**Umsetzung.**
- **grandMA3:** Werte tracken in die folgenden Cues. Eine nachträgliche Änderung ändert deshalb auch die späteren Looks. Speichern mit `/CueOnly` sorgt dafür, dass die getrackten Werte im nächsten Cue oder Cue Part geblockt werden. MA3 legt nach festen Regeln fest, in welchem Cue Part geblockt wird (Default Part 0, gleichnamiger Part, gleiche Feature Group). [MA3 Tracking/Cue Only]
- **Eos:** Arbeitet standardmäßig im Tracking. Die Taste [Q Only/Track] kehrt den Default für eine Aufnahme um. Zusätzlich gibt es **Trace**: „works just like Tracking mode, except it allows changes to be tracked backwards“, also rückwärts bis zur Quelle der Move Instruction. [Eos Important Concepts]
- **MagicQ:** Ist standardmäßig *non-tracking*, nimmt also den kompletten Programmer-Inhalt auf. Tracking wird per „Programming Mode“ gewählt. Wichtig ist die Trennung: Programmer Tracking beeinflusst „only how Cues are recorded“, nicht die Wiedergabe. Die Wiedergabe regeln pro Cue die Schalter Track HTP / Track LTP / Track FX. Das Handbuch empfiehlt den Non-Tracking-Modus, weil Tracking Sprünge in der Cue-Liste unvorhersehbarer macht. [MagicQ Tracking]

**Problem, das es löst.** Im Theater fährt man lange Cue-Listen mit vielen kleinen Änderungen. Mit Tracking ist „das Licht auf der Bühne links etwas heller ab Cue 12“ eine einzige Änderung statt 40. Cue-Only erlaubt die einmalige Ausnahme.

**Abbildung auf unsere Sprache: (b), Erweiterung von `cues`.** Unser `cues` braucht eine explizite Entscheidung, ob ein Cue ein *Delta* oder einen *Vollzustand* speichert. Mein Vorschlag (Ableitung):
- Cues sind intern immer Deltas.
- `:tracking true/false` legt fest, ob der Zustand beim Sprung (`Jump`) als Faltung aller Deltas ab dem letzten Block-Punkt berechnet wird.
- Weil Islands deterministisch sind und ein Tick-Log führen, ist der Zustand an jedem Cue berechenbar. Den MagicQ-Einwand gegen Tracking („Sprünge unvorhersehbar“) können wir damit entschärfen: Der Editor zeigt für jeden Cue den resultierenden Zustand und die Herkunft jedes Werts (Tracking Sheet).
- Trace ist für uns schlicht „Write-back an die Quelle des Werts“, siehe #23.

**Priorität: U. Über Licht hinaus: ++.** Ein Partikel-Parameter, die Opacity eines Video-Layers oder ein Audio-Send verhalten sich hier genauso.

### 2. Block/Unblock, Assert/X-Assert, Release, Break, Allfade

**Was es ist.** Werkzeuge, um Tracking an definierten Stellen zu durchbrechen oder zu erzwingen.

**Umsetzung.**
- **MA3 Block:** „add data and prevent them from tracking. Tracked values are converted to stored values.“ Unblock macht das rückgängig. [MA3 Block]
- **MA3 Cue-Spalten** [MA3 Sequence Sheet]:
  - **Release:** Der Cue gibt getrackte Werte frei.
  - **Break:** Blockt neue Werte für getrackte Attribute.
  - **Assert:** „make tracked values take precedence as if they are stored values“.
  - **X-Assert:** wie Assert, aber mit dem Timing des Cues, in dem X-Assert gesetzt ist.
- **Eos Assert:** Lässt einen getrackten oder geblockten Wert bei der Wiedergabe wie eine Move Instruction wirken. Das Paradebeispiel ist ein Blackout-Cue mit Zeit 0: Läuft der Vorgänger-Cue noch aus, behalten die Lampen ohne Assert dessen Downfade. Mit Assert „the lights will bump to black as expected“. Blackout-Cues zu blocken ist gängige Praxis. [Eos Assert]
- **Hog Assert:** Assert erzwingt alle Parameter einer Cueliste auf ihre programmierten Werte, ohne dass ein Cue gefahren wird (Default-Assert-Zeit 2 s). [Hog LTP]

**Problem.** Robustheit. Ein „Reset-Cue“ soll immer denselben Zustand herstellen, egal was vorher lief, ob jemand live eingegriffen hat oder ob eine andere Liste dieselben Parameter übernommen hat.

**Abbildung: (b) `cues`.** Benötigt werden Cue-Flags `:block`, `:assert` (mit `:timing :own|:source`) und `:release`. In unserer Sprache entspricht „Block“ einem *Checkpoint* in der Delta-Kette (Ableitung). Das passt gut zum Tick-Log: Ein Block-Cue ist ein Snapshot-Punkt, ab dem Replay und Jump nicht weiter zurückschauen müssen.

**Priorität: U. Über Licht hinaus: ++.**

### 3. Move in Black / Mark / AutoMark / Move When Dark / Preheat

**Was es ist.** Umstellungen, die das Publikum nicht sehen soll (Position, Farbe, Gobo), werden vorgezogen, solange das Gerät dunkel ist.

**Umsetzung.**
- **MA3 MIB** wird pro Cue Part eingestellt [MA3 MIB]:
  - Modi: Default, None, **Defined** (mit MIB Target), **Early** („as soon as the dimmer is closed“), **UponGo** (in der nächsten Cue-Transition) und **Late** („latest in the cue before the dimmer opens again“).
  - Eigene **MIB Fade/Delay**-Zeiten mit Kaskade Cue Part → Fixture Type → Showfile-Default.
  - **MIB Preference** (0 = Never bis 100 = Best): Unter mehreren möglichen dunklen Cues wird der am höchsten bewertete gewählt.
  - **Hold** schließt einzelne Geräte vom MIB aus.
  - **MIB MultiStep** legt fest, ob Phaser im Dunkeln weiterlaufen oder pausieren. Pausieren reduziert Geräusche der Schrittmotoren.
  - Der Modus der Sequenz kann die Cue-Einstellung übersteuern.
- **Eos AutoMark:** Nicht-Intensitäts-Übergänge laufen im Cue vor dem Cue, in dem sie gespeichert sind, wenn die Intensität dort von 0 hochgeht. AutoMarks benutzen die Zeit ihres Cues, außer es ist Discrete Timing gespeichert. [Eos AutoMark] Eos kennt außerdem **Preheat** als Cue-Attribut. [Eos Important Concepts]
- **MagicQ:** **Mark Cues** werden manuell gesetzt. **Move When Dark** ist eine Cue-Stack-Option: Der Stack verhält sich dann, als läge zwischen allen Cues ein Mark Cue. [ChamSys MWD]

**Problem.** Sichtbare Umstellungen zerstören die Illusion. Außerdem ist das ein Lastverteilungsproblem: Die Vorbereitung soll dann passieren, wenn es nichts kostet.

**Abbildung: (c), neues Konzept „Prepare-when-hidden“.** Das ist für uns eines der wichtigsten Konzepte, weil es sich stark verallgemeinern lässt (Ableitung):
- **Video:** Nächsten Clip dekodieren und vorpuffern (Preroll), seek auf den In-Punkt, sobald der Layer Opacity 0 hat. Unsere Pipelines mit Back-Pressure brauchen genau diesen Warmlauf.
- **GPU:** Shader/PSO für die nächste Szene kompilieren, Texturen hochladen und Buffer allokieren, solange die Szene verdeckt ist. Das hängt mit dem Struktur-Hot-Swap zusammen.
- **Partikel:** Die Simulation der nächsten Szene N Ticks vorlaufen lassen, damit sie beim Einblenden nicht „leer“ startet (Warm-Start).
- **Audio:** Sampler vorladen, Reverb-Tails einschwingen lassen.
- **Projection Painting:** Die Canvas des nächsten Bilds vorbereiten, Brush-Presets laden.

„Dunkel“ ist dabei ein *Sichtbarkeitsprädikat* pro Ausgabe-Element (Intensity = 0, Opacity = 0, Mute, außerhalb der Crossfade-Region). Die MA3-Modi Early/UponGo/Late und die Preference-Skala übernehmen wir als Policy. „Hold“ wird zu `:no-prepare`.

**Priorität: U. Über Licht hinaus: ++.**

### 4. Programmer

**Was es ist.** Ein temporärer Arbeitsspeicher pro Benutzer. Er liegt über der Wiedergabe, enthält Selektion und Werte und wird in Ziele gespeichert (Store) oder verworfen.

**Umsetzung.**
- **MA3:** Ein Programmer pro User Profile mit drei Ebenen: selektierte Fixtures, aktive Werte und deaktivierte Werte. „Active and deactivated programmer values can affect the output, but only active values will be stored.“ Clear arbeitet dreistufig: deselektieren, dann deaktivieren, dann freigeben. **Freeze** schützt Programmer-Werte davor, von Executors überschrieben zu werden. [MA3 Programmer] Mit Freeze hat der Programmer Vorrang vor allen Playbacks außer Super. Ohne Freeze liegt er „roughly the same priority level as normal playbacks“. [MA3 Priorities]
- **Hog:** Programmer und Editor (ohne Blind) haben Vorrang vor allen Masters. [Hog LTP]
- **Avolites:** „Anything in the programmer will override the playback“. [Avolites Cue Playback]

**Problem.** Man kann live probieren, ohne die Show zu verändern, und entscheidet danach bewusst, was gespeichert wird.

**Abbildung: (b), Erweiterung der Werte-Ebene und von `presets` („Live-Eingriff hat Vorrang“).** Der Programmer ist bei uns eine benannte **Overlay-Ebene pro Person bzw. Rolle** im Arbitration-Stack (#10). Er hat eine Freeze-Option und den Zustand aktiv/inaktiv pro Wert. Store wird zu einem Write-back (#23). Für die Malerin heißt das (Ableitung): Ihre Pinsel- und Farbwahl könnte als eigener Programmer laufen, der Teil-Zustände der Animation übersteuert, ohne die Cue-Liste des Animators zu verändern.

**Priorität: U. Über Licht hinaus: ++.**

### 5. Selektion, Gruppen, Selektionsreihenfolge, Grid (MAtricks)

**Was es ist.** Eine Selektion ist eine *geordnete* Menge von Geräten, bei MA3 zusätzlich in einem 3D-Grid angeordnet. Gruppen sind gespeicherte Selektionen.

**Umsetzung.**
- **MA3 MAtricks** teilt eine Selektion in Teilselektionen. Grid-Eigenschaften pro Achse X/Y/Z: Block, Group, Wings, Width. Dazu kommen **Shuffle** (reproduzierbar: gleicher Wert ergibt gleiche Reihenfolge), Shift, Invert und ein MAtricks-Pool zum Speichern. [MA3 MAtricks]
- **Hog:** **Buddying** (Gruppen, die denselben Wert teilen), **Segmenting** (Muster wiederholt sich pro Segment) und **Buddy Parts** für Zellen eines Multi-Cell-Geräts. Diese Einstellungen werden nicht gespeichert, nur das Ergebnis. [Hog Fanning]
- **Avolites:** Shapes nutzen ein 2D-Layout der Gruppe, um eine Richtung zu bestimmen. [Avolites Shape Generator]

**Problem.** Mit 200 LED-Bars oder 48 Moving Lights kann man nicht einzeln arbeiten. Die Reihenfolge bestimmt Effekte und Verläufe.

**Abbildung: (c), Selektion als Wert erster Klasse.** Eine Selektion ist ein geordneter, geometrisch angeordneter Ausdruck über beliebige adressierbare Instanzen: Fixtures, Partikel-Emitter, Projektor-Blend-Zonen, LED-Wand-Kacheln, Avatare im LED-Raum, Audio-Lautsprecher. Grid-Transformationen (block, group, wings, shuffle mit Seed, invert) sind reine Funktionen. Dass Hog diese Einstellungen *nicht* speichert, sondern nur das Ergebnis, ist bei uns gerade umgekehrt wertvoll: Wir speichern den Ausdruck, also den Recipe-Gedanken (#22).

**Priorität: U. Über Licht hinaus: ++.**

### 6. Fan/Spread über die Selektion

**Was es ist.** Ein Wert (oder eine Zeit oder eine Phase) wird über die Selektionsreihenfolge verteilt.

**Umsetzung.**
- **Hog Fan-Modi:** Normal (Mitte bleibt, Enden gegenläufig), From Start, From End und To Center. Dazu Multi-Part-Fanning (`1 Thru 9 @ 10 Thru 50 Thru 10`). Fanning geht ausdrücklich auch für Timings: „You can fan any values including parameters and timings.“ [Hog Fanning]
- **MA3 MAtricks-Layer:** Fade From/To, Delay From/To, Speed From/To und Phase From/To. [MA3 MAtricks]
- **Avolites:** Spread bzw. Phase in Grad (180° wiederholt sich alle 2 Fixtures) und Offset zwischen mehreren Shapes. [Avolites Shape Generator]

**Problem.** Wellen, Kaskaden und Verläufe ergeben sich mit einer einzigen Angabe.

**Abbildung: (c), `spread` als Funktion über Selektion × Wertebereich × Modus.** Weil bei uns „alles Getypte per Lerp interpolierbar“ ist, kann `spread` jeden Typ verteilen: Farben, Vektoren, Zeiten, Phasen, Clip-Startzeiten, Audio-Delays.

**Priorität: U. Über Licht hinaus: ++.**

### 7. Fixture-Profile / GDTF, physikalische Einheiten, Abstraktion

**Was es ist.** Eine maschinenlesbare Beschreibung eines Geräts: Attribute, Geometrie, DMX-Modi, Räder und physikalische Eigenschaften.

**Umsetzung.**
- **GDTF** (DIN SPEC 15800) ist ein ZIP mit `description.xml` und Ressourcen. Inhalt [GDTF]:
  - Pflichtteile: AttributeDefinitions (mit **ActivationGroups**, also Attributen, die gemeinsam gesteuert werden müssen, etwa Pan/Tilt, sowie **FeatureGroups** und Attributes mit `PhysicalUnit`), Geometries und DMXModes.
  - Optional: Wheels, PhysicalDescriptions (Emitter, Farbräume, DMX-Profile als stückweise kubische Kurven), Models, Revisions, FTPresets und Protocols (RDM, Art-Net, sACN, PSN, OSC, CITP).
- **Hog-Abstraktion:** Das Betriebssystem ist „a layer between you and the lighting hardware“. Werte stehen in realen Einheiten (Grad, BPM), sodass gemischte Geräte gemeinsam „10 Hz strobe“ bekommen. Programmierte Daten lassen sich auf andere Gerätetypen übertragen. [Hog Abstraction]

**Problem.** Geräte werden austauschbar (Touring, Ersatzgeräte), und man programmiert in Bedeutung statt in DMX-Werten.

**Abbildung: (b), Erweiterung der Typen und der `defsignal`-Einheiten auf die Ausgabeseite.** Was `defsignal` für Eingänge leistet (Einheit, Bereich, Normalisierung), leistet ein `deftype`/Profil für Ausgaben. Ein GDTF-Import ist für echte Lampen wertvoll. Für Projektoren, Media-Layer und Audio-Busse definieren wir eigene Profile im gleichen Schema (Ableitung). ActivationGroups entsprechen bei uns Verbundtypen (vec2/vec3/Farbe), sind also über das Typsystem abgedeckt.

**Priorität: W. Über Licht hinaus: +.**

### 8. Attribut-Familien (Feature Groups, Kinds)

**Was es ist.** Parameter werden in Familien gruppiert (Dimmer, Position, Gobo, Color, Beam …).

**Umsetzung.**
- **MA3:** Preset-Pools pro Feature Group mit Input-Filter. [MA3 Presets] Feature-Group-Timing. [MA3 Cue Timing]
- **Hog:** 7 Fixed Kinds (Intensity, Position, Colour, Beam, Effects, Time, Control) und benutzerdefinierte **User Kinds**. [Hog Kinds]
- **GDTF:** FeatureGroups als Teil des Profils. [GDTF]

**Problem.** Filtern, Timing, Paletten und Masken lassen sich nach Bedeutung statt nach Einzelparameter steuern.

**Abbildung: (b), Tags/Facetten an Parametern.** Daran hängen Filter (#30), Timing-Kaskade (#24) und Preset-Pools. Für uns typische Familien (Ableitung): `:intensity`, `:color`, `:transform`, `:motion`, `:media`, `:fx`, `:audio`.

**Priorität: W. Über Licht hinaus: ++.**

### 9. HTP/LTP-Merge

**Was es ist.** Die Regel, nach der mehrere gleichzeitige Quellen zu einem Ausgabewert zusammengeführt werden.

**Umsetzung.**
- **HTP** („Highest Takes Precedence“) gilt für Intensität, **LTP** („Latest Takes Precedence“) für alle übrigen Attribute. [MA3 Priorities], [Eos Important Concepts]
- Eos: Cue-Listen sind für Intensität standardmäßig LTP, Submaster HTP. [Eos Important Concepts] Die Einstellung ist pro Cue-Liste wählbar. [Eos Cue List Properties]
- Avolites: HTP-Kanäle faden mit ihrem Cue aus, LTP-Kanäle behalten ihren Wert. [Avolites Cue Playback]

**Problem.** Mehrere Playbacks laufen gleichzeitig. Ohne Regel ist nicht definiert, welcher Wert gewinnt.

**Abbildung: (c), Merge-Policy pro Parametertyp.** Wir brauchen mehr als HTP und LTP (Ableitung):
- `:htp` = max
- `:ltp` = zuletzt aktivierte Quelle
- `:add` = für relative Effekte (#28)
- `:mul` bzw. `:limit` = inhibitiv, siehe #14
- `:blend` = gewichtet, unser Preset-Blend

Die Policy hängt am Typ bzw. an der Familie und ist pro Quelle übersteuerbar.

**Priorität: U. Über Licht hinaus: ++.** Opacity mehrerer Layer verhält sich wie HTP oder Add, Audio-Gain multiplikativ.

### 10. Priority-Levels

**Was es ist.** Eine Rangordnung über HTP/LTP: Höhere Priorität gewinnt unabhängig vom Zeitpunkt.

**Umsetzung.**
- **MA3:** Super > Swap > Highest > HTP > High > LTP > Low > Lowest. Super ist „often used for strobes, bumps, or emergency looks“. [MA3 Priorities]
- **Hog:** numerische Priorität pro Cueliste (Default 0, Schritte von 10, negativ erlaubt). Bei Gleichstand gilt LTP. [Hog LTP]
- **Eos:** Priority 1–10 (früher „Independent“), Default 4. Dazu **Background** mit eigener Background Priority. [Eos Cue List Properties]
- **Onyx:** Eigener Listentyp **Override**: LTP, aber höher als andere LTP-Listen, unter Programmer und Grand Master. Beim Release kehren die Werte zurück. [Onyx Override]
- **Avolites:** Playback-Priorität, auch für Release All relevant. [Avolites Cue Playback]

**Problem.** Ein Not-Look, ein Strobe-Bump oder ein Solo-Spot darf nicht von einem später gestarteten Hintergrund-Chase überschrieben werden.

**Abbildung: (c), Arbitration-Stack (zusammen mit #9 und #12).** Jede Quelle (Cue-Stack, Timeline, Programmer, Binding, Schedule, Phaser) wird in eine benannte Ebene des Stacks eingehängt. Pro Ebene gelten Merge- und Release-Policy. Wichtig für uns (Ableitung): Der Stack ist selbst ein deterministischer Island-Zustand und damit replizier- und replaybar.

**Priorität: U. Über Licht hinaus: ++.**

### 11. Persist on Override / Off when Overridden / Stomp

**Was es ist.** Die Regel, was mit einer Quelle passiert, deren Parameter alle von anderen Quellen übernommen wurden.

**Umsetzung.**
- **Hog:** Standardmäßig wird eine Cueliste freigegeben, sobald alle ihre Parameter überschrieben sind. Mit **Persist on Override** bleibt sie aktiv, und der Look kehrt zurück, wenn die überschreibende Liste endet. [Hog LTP]
- **MA3:** **Off when Overridden** schaltet die Sequenz ab, wenn eine andere übernommen hat. [MA3 Sequence Settings]
- **Eos:** **Stomp Mode**, ein konfigurierbares Verhalten für den Fall, dass ein Cue „gestompt“ wird. [Eos Cue List Properties]

**Problem.** Ohne diese Regel weiß der Operator nicht, ob ein Look nach einem Bump zurückkommt.

**Abbildung: (b)** als Option an `cues`/`presets`/`timeline`: `:on-override :persist|:off`.

**Priorität: W. Über Licht hinaus: ++.**

### 12. Release-Policy

**Was es ist.** Die Regel, wohin ein Wert zurückfällt, wenn seine Quelle endet.

**Umsetzung.**
- **Avolites:** Ohne Release Mask bleiben LTP-Attribute im letzten Zustand. Die **Release Mask** kann global, pro Playback oder temporär gelten. **Release to Home** fällt auf den Power-on-Zustand zurück. Release läuft immer mit Fade (Default 2 s). Mit **Release Priority** lässt sich Release All auf bestimmte Prioritäten begrenzen. [Avolites Cue Playback]
- **Hog:** Beim Freigeben eines Masters geht die Kontrolle an den vorher aktivierten zurück. [Hog LTP]
- **MA3:** Restart Mode, Release First Cue. [MA3 Sequence Settings]

**Problem.** „Hängende“ Werte nach einem Wechsel gehören zu den häufigsten Fehlern im Showbetrieb.

**Abbildung: (c)**, als Teil des Arbitration-Stacks. Policies (Ableitung):
- `:previous`: Stack-Semantik, der vorherige Wert kommt zurück
- `:home`: unsere **Defaults-Kaskade**
- `:hold`: letzter Wert bleibt
- `:fallback`: die Ausgabe-Rückfallebene

Dazu kommt `:release-time`. Der Rückfall ist ein Morph, Diskretes springt nach Regel. Das passt direkt zu „Werte morphen, Struktur crossfadet“.

**Priorität: U. Über Licht hinaus: ++.**

### 13. Park

**Was es ist.** Hält einen Ausgang hart auf einem Wert fest, unabhängig von allem anderen.

**Umsetzung.**
- **MA3:** Park auf Fixture, Selektion, Universum oder einzelnen DMX-Kanal, optional mit Wert (`Park Fixture 1 At 50`). [MA3 Park] Geparkte Werte stehen über dem Programmer. [MA3 Priorities]
- **Eos:** Park ist ausdrücklich nicht durch Partitionen beschränkt. [Eos Partitions]

**Problem.** Ein defektes Gerät, ein Sicherheitslicht, ein Projektor, der wegen eines Bühnenumbaus schwarz bleiben muss.

**Abbildung: (b)**, eine Override-Stufe direkt vor der Ausgabe, kombinierbar mit `:fallback`. Sie wird als Bedien-Event im Tick-Log protokolliert.

**Priorität: W. Über Licht hinaus: ++.** Projektor-Shutter, Audio-Mute, LED-Kachel aus.

### 14. Grand Master / Blackout / Inhibitive Submaster

**Was es ist.** Globale oder gruppenweise *Begrenzung* der Ausgabe.

**Umsetzung.**
- **MA3:** Grand Masters, Highlight/Lowlight/Solo-Master, Speed-, Playback- und Timing-Master. [MA3 Masters]
- **Eos Inhibitive Submaster:** Liefert keine eigenen Werte, sondern begrenzt sie, „similar to a grandmaster“. [Eos Submasters]

**Problem.** Ein Not-Aus und ein globales Dimmen müssen immer funktionieren, unabhängig davon, was programmiert ist.

**Abbildung: (b)**, Output-Master pro Ausgabeklasse plus Merge-Modus `:limit`/`:mul`. Für Video und Audio entspricht das einem Master-Opacity bzw. Master-Gain. Der Blackout ist ein Bedien-Event mit höchster Priorität.

**Priorität: U** (Sicherheit). **Über Licht hinaus: ++.**

### 15. Highlight / Lowlight / Solo

**Was es ist.** Temporäre Diagnose-Overrides, die keine Daten verändern.

**Umsetzung.**
- **MA3:** Highlight bringt die Selektion in einen hellen, erkennbaren Zustand. Lowlight dimmt den Rest der Selektion, Solo setzt alle nicht selektierten Geräte auf 0. „These tools do not write values into the programmer, store values into cues, or change fixture data.“ [MA3 Highlight]
- **Hog:** Highlight- und Lowlight-Paletten. [Hog Palettes]

**Problem.** In einem großen Rig muss man ein bestimmtes Gerät finden.

**Abbildung: (b)**, ein Editor-Overlay für die Rolle editor. Highlight-Paletten sind pro Ausgabetyp definiert. Für Projektion: Testbild bzw. Kennnummer auf dem gewählten Projektor oder der Kachel. Für Partikel: Emitter einfärben (Ableitung).

**Priorität: W. Über Licht hinaus: ++.**

### 16. Executors/Playbacks und Fader-Modi

**Was es ist.** Eine physische oder virtuelle Bedienstelle, an die eine Wiedergabe-Quelle gebunden ist. Der Fader-Modus bestimmt, was der Regler bedeutet.

**Umsetzung.**
- **MA3 XFade Mode:** Split (Master für Current- und Next-Cue) oder AB. Auto Start/Auto Stop beim Verlassen bzw. Erreichen von 0. [MA3 Sequence Settings]
- **Eos:** Proportional Master, Manual Master oder Intensity Master. [Eos Cue List Properties] Submaster proportional. [Eos Submasters]
- **Onyx Q-Blender:** Mehrere Cues werden über den Fader-Weg verteilt (Cue 1 von 0–33 %, Cue 2 von 33–66 % …). [Onyx Q-Blender]
- **Avolites:** Key Frame Shapes, bei denen der Fader Size oder Speed steuert. [Avolites Key Frame Shapes]

**Problem.** Ein einzelner Regler muss eine eindeutige, schnell greifbare Bedeutung haben.

**Abbildung: (a)/(b).** `bindings` (mit Learn und Soft-Takeover) und `defcontrol` decken das ab. Q-Blender ist bei uns ein **Morph-Pfad durch Presets**, gesteuert von einem `defcontrol`. Das deckt `presets` mit Morph bereits ab, braucht aber `:path` (Ableitung).

**Priorität: W. Über Licht hinaus: ++.**

### 17. Mehrere Cue-Stacks parallel, Background-Liste

**Was es ist.** Mehrere unabhängige Sequenzen laufen gleichzeitig. Jede hat Priorität, HTP/LTP-Verhalten und Assert-Optionen.

**Umsetzung.**
- **Eos:** Multiple Cue Lists, Background-Liste mit eigener Priorität, Cue-Listen einer Partition zuordnen. [Eos Cue List Properties], [Eos Partitions]
- **MA3:** Beliebig viele Sequenzen, jede mit eigenen Sequenz-Einstellungen. [MA3 Sequence Settings]

**Problem.** Die Hauptshow läuft, daneben ein Atmo-Layer, eine Publikums-Lichtliste und eine Effektliste des zweiten Operators.

**Abbildung: (b) `cues` + Arbitration.** Bei Projection Painting (Ableitung) bekommt die Malerin einen eigenen Stack (Pinsel-Looks), der Animator einen (Szenen), und daneben läuft ein Background-Stack (Raumlicht). Die Background-Liste entspricht unserer Defaults-Kaskade bzw. `:fallback`.

**Priorität: U. Über Licht hinaus: ++.**

### 18. Chaser

**Was es ist.** Eine Cue-Liste, die in Schleife und meist im Tempo läuft. MA3 erreicht das mit Wrap Around + Follow/Time-Trigger, Onyx hat einen eigenen Listentyp Chase. [MA3 Sequence Settings], [Onyx Cuelist Types]

**Abbildung: (a)** `cues` mit `:follow` + `:wrap`, oder `timeline :loop`, gebunden an eine Tempo-Clock (#25). Avolites weist darauf hin, dass sich Key Frame Shapes im Gegensatz zu Chases gut in Cue-Listen speichern lassen. [Avolites Key Frame Shapes] Das spricht dafür, Chaser als Phaser bzw. Modulator (#27) statt als eigene Liste zu modellieren (Ableitung).

**Priorität: N. Über Licht hinaus: +.**

### 19. Cue Parts / Multipart Cues

**Was es ist.** Ein Cue besteht aus mehreren Teilen mit eigenem Timing und eigenem Inhalt.

**Umsetzung.**
- **MA3:** Preset-Pools können einem Cue Part zugeordnet werden (Dimmer → Part 1, Position → Part 2). MIB wird pro Part gesetzt. [MA3 Programmer Parts], [MA3 MIB]
- **Eos:** „having a single cue that does many things at the same time“ mit unterschiedlichen Zeiten, auch zur Organisation (z. B. Marks in Part 20). [ETC Community Multipart]

**Problem.** Ein GO soll mehrere unterschiedlich getimte Vorgänge auslösen.

**Abbildung: (b)** `cues` mit `(part …)`. Alternativ deckt Attribut-Timing in `presets` vieles ab.

**Priorität: W. Über Licht hinaus: ++.**

### 20. Trigger-Typen, Wrap/Restart

**Umsetzung.**
- **MA3:** Go, Time, Follow, **Sound** (22 Frequenzbänder) und **BPM**, dazu Cue-Commands. [MA3 Sequence Sheet] Wrap Around, Restart Mode (First/Current/Next Cue). [MA3 Sequence Settings]
- **Eos:** **Follow** (Countdown ab Start des Cues) vs. **Hang** (Countdown ab Ende des Cues). [ETC Follow/Hang] Back From First, Go From Last. [Eos Cue List Properties]
- **Onyx:** Listentyp Timecode. [Onyx Cuelist Types]

**Abbildung: (a)/(b).** `cues` hat Follow schon. Zu ergänzen sind `:hang` und `:on (signal …)`, also Trigger auf einen `defsignal`-Schwellwert oder -Beat. Sound/BPM-Trigger sind bei uns einfach reduzierte Eingangsgrößen. `:restart` und `:wrap` als Stack-Optionen.

**Priorität: W. Über Licht hinaus: ++.**

### 21. Paletten/Presets: referenziert vs. direkt, Scopes, Embedded

**Was es ist.** Benannte Wertesätze, die Cues *per Referenz* verwenden.

**Umsetzung.**
- **MA3:** „Updating the preset means the cues or recipes do not need to be updated, since they reference the preset“ [MA3 Presets]. Weitere Punkte:
  - **Scopes:** Selective (pro Fixture), Global (pro Fixture-Typ) und Universal (für alle Fixtures mit dem Attribut).
  - **Embedded Presets:** Ein Preset verweist auf ein anderes, mit Warnung bei zu tiefer Verkettung.
  - Pools pro Feature Group.
- **Hog:** Standardmäßig referenziert. **Direct Palettes** schreiben harte Werte in den Cue. [Hog Palettes]
- **Avolites:** Key Frames aus Paletten bleiben verlinkt. [Avolites Key Frame Shapes]

**Problem.** Touring: In jeder Halle werden die Positionen neu fokussiert, die Cues bleiben aber gleich. Auch Ersatzgeräte und Kundenwünsche („Farbe etwas wärmer“) betreffen nur die Palette.

**Abbildung: (b), `presets` + Defaults-Kaskade.** Unsere Presets brauchen ausdrücklich Referenz-Semantik (`(ref :pos/easel)` vs. `(hard …)`) und eine Scope-Auflösung Instanz → Typ → universell. Das entspricht genau einer Defaults-Kaskade (Ableitung). Für Projektion heißt das: Eine „Position“-Palette ist ein Mapping bzw. Warp pro Projektor, das pro Venue neu eingemessen wird, während die Cues gleich bleiben.

**Priorität: U. Über Licht hinaus: ++.**

### 22. Recipes (MA3)

**Was es ist.** Ein Recipe ist eine Anweisung, keine gespeicherte Ausgabe: „A recipe contains one or multiple recipe lines describing what should happen“. Recipe-Zeilen referenzieren Selektion/Gruppe, Presets und MAtricks sowie Fade, Delay, Speed und Phase. Beim **Cooking** wird das Recipe in Werte des Cue Parts, Presets oder Programmers aufgelöst (Merge oder Overwrite). Dabei gilt eine Rangfolge: gespeicherte Werte vor Recipe-Werten. [MA3 Recipes]

**Problem.** Ein Look wird beschrieben („Gruppe A, Palette warm, Welle von links“) und passt sich an, wenn sich Gruppen oder Rig ändern. MA3 nennt ausdrücklich Touring und erwartete Änderungen.

**Abbildung: (a) + (b).** In einer Lisp-Sprache *ist* jeder Cue-Inhalt ein Ausdruck, das Recipe-Konzept ist also nativ. Was wir übernehmen sollten (Ableitung):
- Ein explizites **`cook`**, also partielle Auswertung bzw. ein Snapshot eines Ausdrucks in harte Werte, sichtbar markiert (MA3 zeigt ein Topf-Symbol).
- Die Regel „explizit gespeicherter Wert schlägt Recipe“.

Für die Zusammenarbeit mit dem LLM ist das ideal: Ein LLM schreibt Recipes, also Absicht, und der Mensch cookt bei Bedarf.

**Priorität: W. Über Licht hinaus: ++.**

### 23. Store/Update-Modi und Write-back

**Was es ist.** Die Regel, *wohin* ein Live-Eingriff gespeichert wird.

**Umsetzung.**
- **MA3:** Update auf Cue Part oder ganzen Cue. **Original Content Only** aktualisiert Werte dort, wo sie ursprünglich gespeichert wurden, eventuell also in einem früheren Cue. **Add New Content** nimmt neue Werte in den aktiven Cue auf. Filter und Worlds gelten dabei. [MA3 Update] Recipes cooken mit Merge oder Overwrite. [MA3 Recipes] Store mit Cue Only. [MA3 Tracking/Cue Only]
- **Eos:** Trace verfolgt Änderungen rückwärts bis zur Quelle. [Eos Important Concepts]
- **MagicQ:** „Entire State“ als Record-Option. [MagicQ Tracking]

**Problem.** Mitten in der Probe dreht man an einem Wert. Ob der in Cue 12, in die Palette oder in die Quelle in Cue 7 gehört, entscheidet darüber, ob die Show danach konsistent bleibt.

**Abbildung: (c), Provenance + Write-back.** Jeder Ausgabewert trägt seine Herkunft: welche Quelle, welcher Cue, welches Preset, welche Defaults-Stufe. Ein `update` schreibt nach einer Policy zurück: `:origin` (MA3 Original Content Only bzw. Eos Trace), `:here` (Add New), `:cue-only`, `:preset`. Das verbindet unsere vier Änderungsebenen (Ableitung): Werte-Änderungen landen per Write-back im richtigen Struktur- oder Preset-Objekt und werden dann git-versioniert. Für das LLM ist Provenance die Grundlage, um zu erklären, *warum* etwas so aussieht.

**Priorität: U. Über Licht hinaus: ++.**

### 24. Timing-Schichten

**Umsetzung.**
- **MA3:** Rangfolge von niedrig nach hoch: allgemeine Cue-Zeiten → Feature-Group-Timing → individuelle Attribut-Zeiten → Executor Time → Rate. Cue In/Out Fade getrennt (`CueFade 5/8`). 50 Timing Masters (0–10 s), deren Position beim Auslösen gelesen wird. [MA3 Cue Timing]
- **Eos:** Discrete Timing pro Kanal bzw. Parameter, das auch für AutoMarks gilt. [Eos AutoMark]
- **Hog:** Fanning von Zeiten. [Hog Fanning]

**Problem.** Feines Timing ohne Dutzende Cues, und globale Zeitskalierung, etwa „alles langsamer heute Abend“.

**Abbildung: (b)**, eine Timing-Kaskade analog zur Defaults-Kaskade, `presets` mit Attribut-Timing und ein globaler `:rate`-Master. Out-Fade getrennt vom In-Fade ist bei uns eine Regel pro Merge-Richtung (aufwärts vs. abwärts bei HTP).

**Priorität: W. Über Licht hinaus: ++.**

### 25. Speed / Rate / Timing Master, Tap/Learn

**Umsetzung.**
- **MA3:** Sequenzen und Phaser lassen sich an einen globalen oder individuellen Speed Master bzw. Rate Master binden. Speed Masters haben SpeedScale und LearnMode (Tap). [MA3 Sequence Settings], [MA3 Masters], [MA3 Phaser]
- **Avolites:** „Beats per Cycle“ bei Key Frame Shapes. [Avolites Key Frame Shapes]

**Problem.** Live-Shows mit Band oder DJ: Alle Effekte müssen im Tempo laufen, und das Tempo ändert sich.

**Abbildung: (b)**, benannte **Tempo-Clocks** als Island-Zustand (BPM, Phase, Taktart). Gesetzt werden sie über `bindings` (Tap), `defsignal` (Beat-Tracking aus Audio) oder Timecode. Weil Islands mit festem Tick laufen, ist die Beat-Phase deterministisch replizierbar.

**Priorität: U. Über Licht hinaus: ++.**

### 26. Cue-Transition-Kurven, Accel/Decel

MA3 bietet neun Transition-Formen (Default linear) für den Weg von Cue zu Cue. [MA3 Cue Timing] Phaser-Steps haben Accel/Decel und Spline-Modi. [MA3 Phaser] **Abbildung: (a)**, Lerp mit Easing pro Typ. **Priorität: N. Über Licht hinaus: ++.**

### 27. Phaser (grandMA3)

**Was es ist.** Phaser „change the output for attributes using a set of information in two or more steps“. Aufbau [MA3 Phaser]:
- Pro Step **absolute** und/oder **relative** Werte, die getrennt gespeichert und wiedergegeben werden.
- Step-Layer: **Width** (Anteil eines Beats), **Transition** (Anteil der Width für den Übergang), **Accel/Decel**.
- Phaser-weite Layer: **Speed** (BPM/Hz/s), **SpeedMaster**, **Phase** (Offset in Grad pro Fixture) und **Measure** (Beats pro Loop).
- Die Verteilung über Fixtures läuft über die Phase, bearbeitet im 1D/2D-Editor. Phaser sind Presets bzw. Cue-Inhalte und damit referenzierbar.

**Problem.** Effekte sind bei MA3 keine Black Box, sondern normale Daten. Sie tracken, lassen sich in Paletten ablegen und werden per MIB vorbereitet.

**Abbildung: (b)**, Erweiterung von `timeline` um `:loop` mit Beat-Maß, zusammen mit `spread :phase` (#6) und der Merge-Policy `:add` für relative Layer (#9). Ein Phaser ist bei uns ein *periodischer Keyframe-Track* pro Selektionselement mit Phasenversatz (Ableitung). Für Partikel heißt das zum Beispiel, dass die Emissionsrate pro Emitter mit 30° Versatz pulsiert. Für Video: Clip-Opacity im Lauflicht über 12 Layer.

**Priorität: U. Über Licht hinaus: ++.**

### 28. Effects (ETC Eos)

**Was es ist.** Eos kennt drei Effektarten: Step-based, Absolute und **Relative**. Ein Relative Effect ist „an offset from the current state of a channel parameter“, in den Varianten Focus (Pan/Tilt), Color (Hue/Sat) und Linear (beliebiger Parameter). [Eos Relative Effects] Attribute [Eos Effects Editor]:
- **Cycle Time** und **Duration** (unendlich, Zeit oder Anzahl Zyklen)
- **Entry/Exit**, also wie Kanäle in den Effekt eintreten und ihn verlassen (Cascade, Immediate, Fade by Size, Stop and Hold …), mit eigenen Zeiten
- **Grouping** und **Scale**

Daneben gibt es Effect-Submaster. [Eos Submasters]

**Problem.** Ein Effekt soll sich auf einen Grundzustand legen, der weiter über Cues wechseln kann, und weich ein- und ausblenden.

**Abbildung: (b).** Relativer Effekt = Quelle mit Merge `:add` über einem Basiswert. Entry/Exit entsprechen unserer Crossfade-Region bzw. dem Morph der Größe („size“) von 0 auf 1. Das passt zum Prinzip „Werte morphen“: Ein Effekt wird über seine Amplitude eingeblendet, nicht über einen Sprung.

**Priorität: U. Über Licht hinaus: ++.**

### 29. Shapes, Key Frame Shapes (Avolites), Pixel Mapper

**Umsetzung.**
- **Avolites Shape Generator** [Avolites Shape Generator]:
  - Size, Speed, Spread/Phase und Offset zwischen mehreren Shapes (z. B. Magenta 180° gegen Cyan).
  - **Direction** auf einem 2D-Layout.
  - Size 0 versteckt die Shape, ohne sie zu stoppen.
- **Key Frame Shapes:** Gespeicherte Zustände (auch Paletten bzw. Cues) werden zu Frames, zwischen denen gefadet wird. Paletten-Frames bleiben verlinkt. [Avolites Key Frame Shapes]
- **Pixel Mapper** bei Avolites, MagicQ und Hog (Bild/Video wird auf Fixtures gemappt). Nicht im Detail geprüft.

**Abbildung: (b)**, wie #27. „Size 0 = unsichtbar, läuft aber weiter“ ist wichtig für MIB bzw. Prepare (#3). Pixel Mapping ist bei uns trivial, weil wir ohnehin GPU-Bilder rendern: Fixtures sind dann nur Sample-Punkte einer Textur. Das ist eher eine Pipeline als ein Sprachkonzept.

**Priorität: W. Über Licht hinaus: ++.**

### 30. Worlds / Filters / Partitions / Playback-Filter

**Umsetzung.**
- **MA3 Worlds** beschränken, *welche Fixtures und Attribute* zugänglich sind. Was nicht in der aktiven World ist, kann im Programmer nicht verwendet werden.
- **MA3 Filters** blockieren *Werte* beim Speichern und Abrufen. Sie wirken nur für die nächste Aktion, können dynamisch zur Sheet-Maskierung dienen und lassen sich als **Playback-Filter** einer Sequenz zuweisen.
- Anwendungsfall bei MA3: Multi-User-Sessions mit einer World pro Benutzer. [MA3 Worlds/Filters] Sequenz-Input-Filter. [MA3 Sequence Settings]
- **Eos Partitions:** Beschränken Kontrolle und Speichern pro Benutzer (Speichern ignoriert fremde Kanäle). Kanäle können in mehreren Partitionen sein. Cue-Listen lassen sich einer Partition zuordnen. Park und Playback sind ausgenommen. [Eos Partitions]
- **Eos Channel/Parameter-Filter** wirken als reine Playback-Filter. [Eos Cue List Properties]

**Problem.** Zwei Programmierer (Movers vs. Conventionals, Licht vs. Video) arbeiten gleichzeitig, ohne sich gegenseitig zu überschreiben.

**Abbildung: (b)**, Rollen um **Scopes** (World = Selektion + Familien) und **Masken** (Filter auf Store/Recall/Playback) erweitern. Bei Projection Painting (Ableitung) darf die Malerin nur `:canvas`- und `:brush`-Familien bearbeiten, der Animator alles außer `:canvas`.

**Priorität: U. Über Licht hinaus: ++.**

### 31. Blind / Preview

**Umsetzung.**
- **MA3:** **Blind** schaltet Programmer-Werte von der Ausgabe weg. [MA3 Programmer] **Preview** ist mehr: „Preview mode uses its own data pool“ (Data Pool Object 128). Sequenzen laufen dort in einer eigenen Umgebung, der 3D-Viewer kann der Preview folgen, die Master-Sektion bleibt live. Speichern im Preview schreibt direkt in die Live-Daten. [MA3 Preview]
- **Eos:** Blind zeigt gespeicherte Ziele, Änderungen erscheinen nicht auf der Bühne. [Eos Important Concepts]
- **Hog:** Editor mit Blind. [Hog LTP]

**Problem.** Den nächsten Akt vorbereiten, während der aktuelle läuft.

**Abbildung: (b), Shadow-Island.** Weil unsere Islands deterministisch sind und über ein Tick-Log laufen, ist Preview bei uns ein **Fork** des Island-Zustands mit eigenem Tick-Log-Zweig. Er rendert auf eine Preview-Ausgabe (Monitor, Viewer-Rolle) und lässt sich auf Wunsch per Merge zurückführen (Ableitung). Das ist eleganter als bei MA3, wo Preview eine Sonderumgebung ist. Wichtig: Es braucht ein Speicherbudget für die GPU, weil die Shadow-Island eigene Ressourcen rendert.

**Priorität: U. Über Licht hinaus: ++.**

### 32. Visualizer / Previz

**Umsetzung.**
- **MA3:** 3D-Viewer, der live oder Preview zeigt. [MA3 Preview]
- **Eos Augment3d** (ab v3.0): 3D-Programmierumgebung im Pult, Import von über 50 3D-Formaten, AR-Fokus per Smartphone und **Fixture Position Estimation** aus wenigen Fokus-Paletten. [LSi Augment3d]
- **GDTF** liefert Geometrie und Modelle. [GDTF]

**Abbildung: (b).** Wir rendern ohnehin selbst. Was fehlt, ist ein **Raummodell** (Venue, Projektor-Frustums, LED-Wände, Lampen) als Teil des Patches. Daran hängen die Rolle viewer und Previz. MVR-Import ist wertvoll für gemischte Lichtproduktionen.

**Priorität: W. Über Licht hinaus: ++.**

### 33. Session, Master-Wahl, Backup, Clients

**Umsetzung.**
- **MA3-Session** [MA3 Session]:
  - Es gibt immer einen **Master**, und nur er gibt DMX aus.
  - Die Master-Wahl läuft über eine Priorität (Never … High), bei Gleichstand gewinnt der niedrigste Slot.
  - Session-Timeout 5 s, Rückkehrer werden automatisch eingeladen.
  - Sync-Pakete brauchen weniger als 2 ms Latenz.
  - Geräte sind in Kategorien eingeteilt: A berechnet und gibt aus, B bearbeitet bestimmte Daten, C verwendet berechnete Parameter.
- **Eos:** Rollen Primary, Backup, Client und Offline. Das Backup synchronisiert Playback, Record-Operationen, manuelle Daten und Showdaten und kann bei Verbindungsverlust übernehmen (optional automatisch). [Eos Device Roles], [Eos Sync Backup] Speichern geschieht netzwerkweit. [Eos Multi-Console]
- **MagicQ:** Der erste Teilnehmer wird Master. Bei Ausfall übernimmt der am längsten laufende, automatisch oder manuell. [ChamSys Backup] Ob der Live-Playback-Zustand gespiegelt wird, sagt der Artikel nicht.

**Problem.** Ein Pult fällt aus, und die Show muss trotzdem weiterlaufen.

**Abbildung: (a) + (b).** Unser Tick-Log-repliziertes Island-Modell *ist* Tracking-Backup im eigentlichen Sinn: Jeder Replikant hat denselben Zustand. Zu ergänzen sind (Ableitung):
- eine Master-Wahl mit Priorität und Slot, von MA3 übernehmbar;
- ein Timeout;
- „nur der Master gibt aus“ als `:output-authority`;
- Gerätekategorien analog A/B/C, die gut zu den Rollen server/desktop/viewer passen.

Actors (OTP) liefern Supervision für Failover.

**Priorität: U. Über Licht hinaus: ++.**

### 34. Multi-User mit Rechtestufen und Profilen

**Umsetzung.**
- **MA3:** Sechs Rechtestufen Admin, Setup, Program, **Presets** (darf bestehende Presets updaten, aber keine neuen speichern und keine Cues bearbeiten), Playback und View. **User** (Login, Rechte) sind getrennt von **User Profiles** (Programmier- und UI-Einstellungen, Programmer, Views, Selektion). [MA3 Users]
- **Eos:** User ID bestimmt, ob ein Client die Kommandozeile mit dem Primary teilt. [Eos Device Roles]
- **Plugins mit eigenen Rechten:** [MA3 Plugins]

**Abbildung: (a)**, Rollen `:edit/:operate/:content/:view` decken das grob ab. **(b)**: Die MA3-Stufe „Presets“ zeigt eine nützliche Zwischenstufe: *bestehende Werte justieren, aber keine Struktur ändern*. Das entspricht bei uns „Werte-Ebene ja, Struktur-Ebene nein“. Außerdem sollten Identität (Person) und Profil (Arbeitsumgebung, UI-as-patch) getrennt bleiben.

**Priorität: W. Über Licht hinaus: ++.**

### 35. Makros, Cue-Commands, Plugins

**Umsetzung.**
- **MA3:** Befehle lassen sich direkt in Cues schreiben. [MA3 Sequence Sheet] Plugins in Lua 5.4 mit Object-API laufen aus Pool, Executor oder Button, haben Rechte pro Plugin und Komponente und können „go deeper into the system“ als Makros. [MA3 Plugins]
- **Onyx:** Cue Macros. [Onyx Cuelist Types]

**Abbildung: (a).** Die Sprache selbst übernimmt das. Cue-Actions sind S-Expressions. Bemerkenswert ist die MA3-Warnung, dass Plugins bei Versionswechseln neu geschrieben werden müssen. Bei uns ist das ein Argument für eine stabile, versionierte Objekt-API (Ableitung).

**Priorität: N. Über Licht hinaus: ++.**

### 36. Timecode-Shows, Live-Record

**Umsetzung.**
- **MA3:** Timecode-Shows mit Tracks in Track Groups und Events. Sie lösen Events aus und bewegen Fader. 16 Timecode-Slots für SMPTE/MTC/Art-Net oder interne Zeit. [MA3 Timecode]
- **Avolites:** Timelines mit Triggern auf Tracks. **Live Record** nimmt Bedienaktionen zur Musik auf, und **Auto Simplify** reduziert Fader-Bewegungen auf „a few trigger points with linear fades“. Marker lassen sich aus einem Audio-Editor importieren. [Avolites Timeline]

**Abbildung: (a).** `timeline` mit Timecode und Beats deckt das ab. `defcontrol :write` entspricht Live Record. **Auto Simplify bestätigt unseren `fit-curve`-Ansatz**: Live-Input wird an der Quelle zu Kurven reduziert.

**Priorität: W. Über Licht hinaus: ++.**

### 37. Agenda

MA3 plant Sequenzen, Makros, Plugins und Systembefehle kalendarisch, mit Wiederholung pro Minute, Tag, Woche, Monat oder Jahr. [MA3 Agenda] Sonnenauf- und -untergang ließen sich in der geprüften Seite nicht bestätigen. **Abbildung: (a)** `schedule`, das Sonnenuntergang schon vorsieht. **Priorität: W. Über Licht hinaus: ++.**

### 38. Snapshots / Magic Sheets

Eos-**Snapshots** speichern Bildschirm- und UI-Konfiguration und rufen sie wieder ab. [Eos Snapshots] **Magic Sheets** sind frei gestaltbare Bedienoberflächen. [Eos Magic Sheets] **Abbildung: (a)** UI-as-patch pro Person. **Priorität: N. Über Licht hinaus: ++.**

### 39. Show-Datei-Verwaltung

MA3 legt beim Speichern automatisch Backups an (bis zu 10 pro Show, mit UTC-Zeitstempel), dazu Template Shows und Demo Shows. [MA3 Backup] **Abbildung: (a)** git (Struktur) + Content-Store (Inhalte). Templates entsprechen bei uns Projekt-Vorlagen bzw. Showbook-Vorlagen. **Priorität: N. Über Licht hinaus: ++.**

---

## 3. Top 8 für unsere Sprache

Die folgenden Syntax-Skizzen sind Vorschläge (Ableitung) und an die bestehenden Konzepte angelehnt: `cues`, `presets`, `timeline`, `defcontrol`, `defsignal`, `bindings`, Rollen und `:fallback`. Namen sind Platzhalter.

### Top 1: Arbitration-Stack (Priority + Merge-Policy + Release-Policy + Park/Master)

**Begründung.** Das ist das Konzept, das alle Pulte gemeinsam haben und das uns noch fehlt. Sobald `cues`, `timeline`, `presets`, `bindings`, `schedule` und Live-Eingriffe *gleichzeitig* denselben Parameter treiben, brauchen wir eine definierte, deterministische Auflösung. Die Pulte zeigen, dass dafür drei Achsen nötig sind:
- **Priorität:** MA3-Levels, Hog/Eos numerisch
- **Merge:** HTP/LTP und mehr
- **Release:** Avolites Release Mask/Home, Hog Rückfall auf die vorherige Quelle

Dazu kommen zwei Stufen vor der Ausgabe, die immer gelten: Park und Grand Master. Der Stack ist Island-Zustand, also replizier- und replaybar.

```clojure
;; Merge- und Release-Policy hängen am Typ bzw. an der Familie, mit Defaults
(defmerge :intensity :htp  :release :fade-out)
(defmerge :opacity   :htp  :release :fade-out)
(defmerge :gain      :mul  :release :previous)
(defmerge :transform :ltp  :release :previous)
(defmerge :fx        :add)                       ; relative Modulation addiert

;; Ebenen von oben nach unten; jede Quelle hängt sich in eine Ebene ein
(defstack stage
  (layer :park        :kind :hard)               ; Park schlägt alles
  (layer :safety      :priority 100)             ; Notlicht, Blackout-Event
  (layer :super       :priority 90)              ; Strobe-Bumps
  (layer :programmer  :per-person true :freeze false)
  (layer :swap        :priority 70 :on-override :persist)
  (layer :show        :priority 50)              ; Haupt-cues
  (layer :fx          :priority 40 :merge :add)  ; Phaser relativ
  (layer :background  :priority 10)              ; Atmo-Liste
  (layer :defaults    :kind :cascade))           ; Release-to-home-Ziel

(defoutput beamer-1
  :master   (master :grand-video)                ; begrenzt (Merge :limit)
  :park     nil
  :fallback (solid :black))
```

### Top 2: Tracking-Cues mit Delta-Semantik und parallelen Stacks

**Begründung.** Tracking/Cue-Only/Block/Assert/Release ist das Herzstück der Theater-Pulte (MA3, Eos, Hog). MagicQ zeigt, dass Tracking ohne gute Sicht verwirrt. Mit Tick-Log und deterministischen Islands können wir an jedem Cue den resultierenden Zustand samt Herkunft zeigen und so den Nachteil beseitigen. Parallele Stacks mit `:on-override` (Hog Persist, MA3 Off when Overridden) und Background-Liste (Eos) kommen dazu.

```clojure
(cues akt-1
  :layer     :show
  :tracking  true
  :wrap      false
  :restart   :current
  :on-override :persist

  (cue 1 "Einlass" :fade 3
    (set (group :raum) :intensity 0.4 :color (ref :color/warm)))

  (cue 2 "Malerin tritt auf" :fade 5 :follow nil
    (part 1 :fade 5  (set (group :spots) :intensity 1.0))
    (part 2 :fade 12 (set (layer :canvas) :opacity 1.0)))

  (cue 3 "nur hier kälter" :cue-only true
    (set (group :raum) :color (ref :color/cold)))

  (cue 9 "Reset" :block true)                     ; Checkpoint: Tracking endet

  (cue 10 "Blackout" :fade 0 :assert :own         ; wie Eos Assert / MA3 X-Assert
    (set (all) :intensity 0)))

(cues atmo :layer :background :tracking false
  (cue 1 (set (group :raum) :intensity 0.15)))
```

### Top 3: Referenzierte Presets mit Scopes, Embedding und Recipes (`cook`)

**Begründung.** Referenzierte Paletten sind der Grund, warum Pult-Shows Venue-Wechsel überleben (MA3 Selective/Global/Universal, Hog Reference vs. Direct, Avolites verlinkte Key Frames). MA3-Recipes gehen weiter: Ein Look ist eine *Beschreibung*. Das ist für eine Lisp-Sprache mit LLM als Mitarbeiter ein natürlicher Fit. Scope-Auflösung = Defaults-Kaskade, `cook` = explizite partielle Auswertung.

```clojure
(presets :pos
  ;; universal → pro Typ → pro Instanz (Defaults-Kaskade)
  (preset :pos/easel
    :universal {:tilt 0.3}
    :type   {:beam-spot {:pan -12.0 :tilt 31.5}}
    :instance {spot-3 {:pan -9.5}})               ; im Venue nachfokussiert
  (preset :pos/easel-wide
    :embed :pos/easel :and {:zoom 0.8}))          ; Embedded Preset

;; Recipe: Absicht statt Werte; bleibt live, bis man es cookt
(defrecipe welle-warm
  (on (-> (group :spots) (grid :wings 2) (order :left->right))
      :color (ref :color/warm)
      :intensity 1.0
      :delay (spread 0 2.0)))

(cue 4 "Welle" (use welle-warm))                 ; referenziert
(cue 5 "Welle fix" (cook welle-warm :merge))      ; Snapshot in harte Werte, markiert
```

### Top 4: Selektion als Wert + Grid + Spread (verallgemeinerte MAtricks/Fanning)

**Begründung.** MAtricks (Block/Group/Wings/Shuffle mit Seed, X/Y/Z) und Hog-Fanning (Modi, Buddying, Segmente, auch für Zeiten) sind die stärksten verallgemeinerbaren Werkzeuge. Bei uns gelten sie für alles, was in Mengen auftritt: LED-Kacheln, Avatare im LED-Raum, Partikel-Emitter, Video-Layer, Lautsprecher. `spread` arbeitet auf beliebigen interpolierbaren Typen, für Werte, Zeiten und Phasen.

```clojure
(defgroup :kacheln (tiles led-wall-links led-wall-mitte led-wall-rechts)
  :layout (grid 3 [16 9]))                        ; X/Y-Anordnung

(def sel
  (-> (group :kacheln)
      (grid :axis :x :block 2 :wings 2)
      (shuffle :seed 7)))                         ; reproduzierbar

(set sel
  :tint   (spread (rgb 1 0.4 0) (rgb 0 0.3 1) :mode :center)
  :delay  (spread 0 1.5 :mode :from-start)
  :phase  (spread 0 360 :segments 4))

;; dieselbe Selektion auf Partikel-Emitter
(set (-> (emitters :funken) (order :by-distance-from [0 0 0]))
  :rate (spread 10 200 :buddy 3))
```

### Top 5: Phaser/Modulatoren mit Tempo-Clocks (relativ, phasenverschoben, mit Entry/Exit)

**Begründung.** Der MA3-Phaser zeigt, dass Effekte *Daten* sein sollten: Steps, abs/rel, Width/Transition, Phase, Measure, Speed Master. Eos ergänzt relative Effekte über dem Grundwert und Entry/Exit. Avolites liefert Size 0 = unsichtbar, aber laufend. In unserer Sprache ist das eine Kombination aus `timeline :loop` + `spread :phase` + Merge `:add` + Tempo-Clock. Neu ist eigentlich nur die Tempo-Clock als Island-Zustand. Sie ist für Live-Performance mit Musik unverzichtbar.

```clojure
(defclock :band :bpm 122 :meter 4
  :tap   (bindings (midi :note 36))               ; Learn/Tap
  :track (signal :beat-from-audio))               ; optional per defsignal

(defphaser kreis
  :clock :band :measure 4                         ; 4 Beats pro Zyklus
  :mode :relative                                 ; addiert sich zum Grundwert
  (step :pan  10 :tilt   0 :width 0.25 :transition 1.0)
  (step :pan   0 :tilt  10)
  (step :pan -10 :tilt   0)
  (step :pan   0 :tilt -10)
  :phase (spread 0 360)                           ; über die Selektion
  :entry {:mode :fade-size :time 2}               ; Eos Entry/Exit
  :exit  {:mode :fade-size :time 4})

(cue 6 "Kreis" (on (group :spots) (run kreis :size 0.6)))

(defcontrol fx-size :range [0 1] :mode :touch)   ; Fader steuert Size
(bind fx-size (phaser-size kreis))
```

### Top 6: Programmer + Provenance + Write-back (Update-Modi)

**Begründung.** Alle Pulte trennen „live probieren“ vom „speichern“. MA3 und Eos lösen zusätzlich das Problem, *wohin* gespeichert wird: Original Content Only und Trace (an die Quelle), Add New (hier), Cue Only. Unsere vier Änderungsebenen brauchen genau diese Brücke von „Werte live“ nach „Struktur in git“. Provenance pro Wert ist außerdem die Grundlage dafür, dass das LLM Zustände erklären und gezielt ändern kann.

```clojure
(programmer :animator
  :layer  :programmer
  :scope  (world :animator)                       ; siehe Rollen/Worlds
  :freeze false)

;; live: setzt aktive Werte im Programmer
(at (group :spots) :intensity 0.8)

;; woher kommt der aktuelle Wert?
(why (group :spots) :intensity)
;; => {:source (cue akt-1 2 part 1) :tracked-from 2 :via (ref :color/warm) ...}

;; zurückschreiben nach Policy
(update :to :origin)      ; MA3 Original Content Only / Eos Trace
(update :to :here)        ; Add New Content in aktiven Cue
(update :to :preset)      ; in die referenzierte Palette
(update :to :here :cue-only true)
(release :programmer)     ; verwerfen, Release-Policy greift
```

### Top 7: Preview als Shadow-Island + Highlight/Solo-Overlays

**Begründung.** MA3-Preview mit eigenem Datenpool und 3D-Viewer, der der Preview folgt, ist der richtige Gedanke. Unsere deterministischen Islands erlauben eine sauberere Umsetzung: einen Fork des Zustands, der parallel tickt und auf eine Preview-Ausgabe rendert. Highlight/Lowlight/Solo (ohne Datenänderung) gehört als Editor-Overlay dazu und hilft bei Installationen mit vielen Projektoren und Kacheln.

```clojure
(preview :naechster-akt
  :fork  :stage                                   ; Island-Zustand abzweigen
  :at    (cue akt-2 1)                            ; vorspulen per Replay
  :output (viewer :regie-monitor)
  :budget {:gpu-mem "2GiB"})

(in-preview :naechster-akt
  (go akt-2)
  (at (group :kacheln) :tint (rgb 0 0 1)))

(merge-preview :naechster-akt :into :show :what :stored-only)

;; Diagnose, ohne Daten zu ändern (nur Rolle editor)
(highlight (projector :beamer-3) :pattern :id-card)
(solo (group :kacheln) :keep (tiles 4 5))
```

### Top 8: Prepare-when-hidden (verallgemeinertes Move in Black / Preheat)

**Begründung.** MIB (MA3 mit Early/UponGo/Late, Preference, eigenen Zeiten, MultiStep), AutoMark (Eos) und Move When Dark (MagicQ) lösen dasselbe Problem: Teure oder sichtbare Umstellungen passieren, solange ein Element unsichtbar ist. Bei uns ist das der Haken für Video-Preroll, Shader/PSO-Kompilierung, Textur-Uploads, Partikel-Warmlauf und Sampler-Laden, also gerade die GPU- und Pipeline-Themen, die ein Lichtpult nicht hat. Der Auslöser ist ein Sichtbarkeitsprädikat.

```clojure
(defprepare :default
  :when   (hidden? :intensity 0 :opacity 0 :outside-crossfade true)
  :mode   :early                                  ; :early | :upon-go | :late | (:target cue)
  :fade   1.5 :delay 0.5
  :multistep :paused)                             ; laufende Phaser im Dunkeln anhalten

(cue 7 "Waldszene" :prepare {:mode :late :preference 80}
  (set (layer :hintergrund)
       :clip (media "wald.mov" :preroll 2.0)      ; dekodieren und puffern
       :shader (shader "wald.sdsl")               ; PSO vorab kompilieren
       :particles (sim :laub :warmup-ticks 600))) ; Simulation vorlaufen lassen

(set (group :spots-vorne) :prepare :hold)         ; MA3 Hold: hier kein MIB
```

---

## 4. Weitere Empfehlungen (knapp hinter den Top 8)

- **Worlds/Filters als Scopes der Rollen** (#30): Für die Zusammenarbeit von Malerin, Animator und Kunden-CMS sehr wichtig. Da Rollen schon existieren, ist es nur eine Erweiterung. Sobald mehr als eine Person editiert, ist es unverzichtbar.
- **Session/Master-Wahl/Failover** (#33): Das Tick-Log deckt den Zustand ab. Was fehlt, ist die MA3-artige Master-Wahl (Priorität, Slot, 5-s-Timeout, „nur Master gibt aus“).
- **Timing-Kaskade + Rate-Master** (#24): fügt sich in die Defaults-Kaskade ein.
- **GDTF/MVR-Import** (#7, #32): wertvoll, sobald echte Lampen und ein Lichtpult gemischt im Einsatz sind.

## 5. Was bereits gut abgedeckt ist

- `schedule` ↔ MA3 Agenda
- `timeline` + `defcontrol :write` + `fit-curve` ↔ MA3 Timecode und Avolites Live Record mit Auto Simplify; Avolites bestätigt den fit-curve-Ansatz direkt
- `bindings` ↔ Executors und Fader-Mapping
- `presets` mit Morph ↔ Onyx Q-Blender
- UI-as-patch ↔ Eos Snapshots und Magic Sheets
- git + Content-Store ↔ MA3-Show-Backups und Templates
- Die Sprache selbst ↔ Makros und Plugins

## 6. Offene Punkte und Grenzen der Recherche

- **ChamSys:** Die Handbuch-URLs auf secure.chamsys.co.uk leiten auf die Startseite um. Aussagen stammen aus der ChamSys Knowledge Base und einer Handbuchkopie auf manualslib. Ob MagicQ beim Failover den Live-Playback-Zustand mitführt, bleibt offen.
- **Eos-Backup:** Die Synchronisation von Playback, Record, manuellen Daten und Show ist belegt. Wie nahtlos die Übernahme abläuft, beschreiben die geprüften Seiten nicht.
- **MA3:** Ich habe das 2.x-Online-Manual (überwiegend 2.4/2.5) verwendet. Neuere Versionen könnten Details geändert haben. Sonnenauf- und -untergang in der MA3-Agenda ließen sich nicht bestätigen.
- **Pixel-Mapper** (Avolites, MagicQ, Hog) und **Onyx** außerhalb von Override/Q-Blender habe ich nur oberflächlich geprüft.

---

## Quellen

**grandMA3 (MA Lighting, User Manual 2.x)**
- [MA3 Tracking/Cue Only](https://help.malighting.com/grandMA3/2.5/HTML/cue_tracking_cue-only.html)
- [MA3 Block](https://help.malighting.com/grandMA3/2.5/HTML/keyword_block.html)
- [MA3 Sequence Sheet (Trigger, Assert, Release, Break)](https://help.malighting.com/grandMA3/2.4/HTML/cue_sequence_sheet.html)
- [MA3 Sequence Settings](https://help.malighting.com/grandMA3/2.5/HTML/cue_sequence_settings.html)
- [MA3 MIB](https://help.malighting.com/grandMA3/2.4/HTML/cue_mib.html)
- [MA3 Priorities](https://help.malighting.com/grandMA3/2.5/HTML/dmx_priorities.html)
- [MA3 Programmer](https://help.malighting.com/grandMA3/2.3/HTML/operate_programmer.html)
- [MA3 Programmer Parts](https://help.malighting.com/grandMA3/2.3/HTML/programmer-parts.html)
- [MA3 Presets](https://help.malighting.com/grandMA3/2.5/HTML/presets.html)
- [MA3 Recipes](https://help.malighting.com/grandMA3/2.5/HTML/recipes.html)
- [MA3 Update](https://help.malighting.com/grandMA3/2.2/HTML/cue_update.html)
- [MA3 MAtricks](https://help.malighting.com/grandMA3/2.3/HTML/matricks.html)
- [MA3 Phaser](https://help.malighting.com/grandMA3/2.5/HTML/phaser.html)
- [MA3 Cue Timing](https://help.malighting.com/grandMA3/2.5/HTML/cue_timing.html)
- [MA3 Masters](https://help.malighting.com/grandMA3/2.5/HTML/masters.html)
- [MA3 Highlight/Lowlight/Solo](https://help.malighting.com/grandMA3/2.5/HTML/highlight_lowlight_solo.html)
- [MA3 Park](https://help.malighting.com/grandMA3/2.4/HTML/keyword_park.html)
- [MA3 Worlds/Filters](https://help.malighting.com/grandMA3/2.5/HTML/worldfilter.html)
- [MA3 Preview](https://help.malighting.com/grandMA3/2.5/HTML/preview.html)
- [MA3 Session](https://help.malighting.com/grandMA3/2.4/HTML/network_session.html)
- [MA3 Users and Profiles](https://help.malighting.com/grandMA3/2.5/HTML/users_and_profiles_configuration.html)
- [MA3 Plugins](https://help.malighting.com/grandMA3/2.5/HTML/plugins.html)
- [MA3 Timecode](https://help.malighting.com/grandMA3/2.5/HTML/timecode.html)
- [MA3 Agenda](https://help.malighting.com/grandMA3/2.4/HTML/agenda.html)
- [MA3 Backup](https://help.malighting.com/grandMA3/2.5/HTML/sfh_backup.html)

**ETC Eos (Eos Family Online Help, ETC Support/Community)**
- [Eos Important Concepts](https://www.etcconnect.com/WebDocs/Controls/EosFamilyOnlineHelp/en/Content/04_System_Basics/Important_Concepts.htm)
- [Eos Assert](https://etcconnect.com/webdocs/Controls/EosFamilyOnlineHelp/en-us/Content/13_Cues_and_the_Cue_List/04_Flags/Assert.htm)
- [Eos AutoMark](https://www.etcconnect.com/WebDocs/Controls/EosFamilyOnlineHelp/en/Content/12_Cues_and_Cue_Lists/06_Mark/01_AutoMark/About_AutoMark.htm)
- [Eos Cue List Properties](https://www.etcconnect.com/webdocs/Controls/EosFamilyOnlineHelp/en-us/Content/13_Cues_and_the_Cue_List/07_Using_the_Cue_List_Index/Cue_List_Properties.htm)
- [Eos Multiple Cue Lists](https://www.etcconnect.com/WebDocs/Controls/EosFamilyOnlineHelp/en/Content/12_Cues_and_Cue_Lists/11_Multiple_Cue_Lists/Multiple_Cue_Lists.htm)
- [Eos Effects Editor](https://www.etcconnect.com/WebDocs/Controls/EosFamilyOnlineHelp/en/Content/14_Effects/01_Effects_Editor/About_the_Effects_Editor.htm)
- [Eos Relative Effects](https://www.etcconnect.com/WebDocs/Controls/EosFamilyOnlineHelp/en/Content/14_Effects/Relative_Effects.htm)
- [Eos Submasters (Ion Manual, manualsdir)](https://www.manualsdir.com/manuals/559100/etc-ion.html?page=275)
- [Eos Partitions](https://www.etcconnect.com/WebDocs/Controls/EosFamilyOnlineHelp/en/Content/22_Multi-Console_Programming/Using_Partitions.htm)
- [Eos Device Roles](https://www.etcconnect.com/WebDocs/Controls/EosFamilyOnlineHelp/en/Content/03_Eos_System_Requirements_and_Setup/Eos_Device_Network_Configuration/Multi-Console_Configuration/Eos_Device_Roles.htm)
- [Eos Multi-Console](https://www.etcconnect.com/webdocs/Controls/EosFamilyOnlineHelp/en-us/Content/30_Multi-Console/About_Multi-Console.htm)
- [Eos Sync Backup (Eos v1.3 Manual, manualsdir)](https://www.manualsdir.com/manuals/559115/etc-eos-v13.html?page=315)
- [Eos Snapshots (Element Online Help)](https://www.etcconnect.com/webdocs/Controls/ElementOnlineHelp/en-us/Content/24_Snapshots/About_Snapshots.htm)
- [Eos Magic Sheets](https://www.etcconnect.com/WebDocs/Controls/EosFamilyOnlineHelp/en/Content/19_Magic_Sheets/Magic_Sheet_Editor/Magic_Sheet_Settings.htm)
- [ETC Follow/Hang](https://support.etcconnect.com/ETC/Consoles/Eos_Family/Software_and_Programming/Follow_and_Hang_on_Eos)
- [ETC Community Multipart](https://community.etcconnect.com/control_consoles/eos-family-consoles/f/eos-family/32734/multipart-cues/100842)
- [LSi Augment3d](https://lsionline.co.uk/news/etc-releases-augment3d-toolkit-for-eos)

**Hog 4 (ETC/High End Systems)**
- [Hog LTP / Priority / Persist on Override](https://www.etcconnect.com/WebDocs/Controls/Hog4/Content/17_Playback/LTP.htm)
- [Hog Abstraction](https://www.etcconnect.com/webdocs/Controls/HOG/HTML/en/sect-abstraction.htm)
- [Hog Fanning](https://www.etcconnect.com/WebDocs/Controls/Hog4/Content/06_FixtureParameters/Fanning.htm)
- [Hog Palettes](https://www.etcconnect.com/webdocs/Controls/HOG/HTML/en/sect-palettes.htm)
- [Hog Kinds](https://www.etcconnect.com/webdocs/Controls/HOG/HTML/en/sect_kinds_wheels.htm)

**ChamSys MagicQ**
- [MagicQ Tracking (manualslib)](https://www.manualslib.com/manual/855941/Chamsys-Magicq.html?page=111)
- [ChamSys MWD (Mark Cues, Move When Dark)](https://info.chamsyslighting.com/article/81-move-when-dark-mark-cues-insert-mark-and-auto-mark)
- [ChamSys Backup](https://info.chamsyslighting.com/article/209-backup-console-setup)

**Avolites Titan**
- [Avolites Cue Playback](https://manual.avolites.com/docs/cues/cue-playback)
- [Avolites Shape Generator](https://manual.avolites.com/docs/effects/shape-generator)
- [Avolites Key Frame Shapes](https://manual.avolites.com/docs/effects/key-frame-shapes)
- [Avolites Timeline](https://manual.avolites.com/docs/timelines/creating-a-timeline)

**Obsidian Onyx**
- [Onyx Cuelist Types](https://support.obsidiancontrol.com/Content/Onyx_Manual/Playback/Cues_and_Cuelists/Cuelist_Types/Cuelist_Types.htm)
- [Onyx Override](https://support.obsidiancontrol.com/Content/Onyx_Manual/Playback/Cues_and_Cuelists/Cuelist_Types/Override.htm)
- [Onyx Q-Blender](https://support.obsidiancontrol.com/Content/Onyx_Manual/Playback/Cues_and_Cuelists/Cuelist_Types/Override_with_Q-Blender.htm)

**GDTF**
- [GDTF File Format Definition (gdtf-share.com)](https://gdtf-share.com/help/developers/gdtf_1_2/file-format-definition/index.html)
- [GDTF/MVR Spec (GitHub)](https://github.com/mvrdevelopment/spec/blob/main/gdtf-spec.md)
