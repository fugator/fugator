# Recherche: Konzepte aus Videomischern, Live-Regie, Medienservern und VJ-Software

Stand: 23.11.2026. Grundlage sind Hersteller-Handbücher und Online-Hilfen, die Quellen stehen am Ende ([S1] … [S44]).
Ziel: Konzepte (keine Bedienknöpfe) finden und auf unsere Lisp-artige Show-/GPU-Sprache abbilden.

**Legende Abbildung:** (a) schon abgedeckt durch ein bestehendes Konzept · (b) Erweiterung eines bestehenden Konzepts · (c) neues Sprachkonzept
**Legende Priorität:** unverzichtbar · wertvoll · nett · nicht relevant

**Vorbemerkungen zur Quellenlage**
- Die disguise-Hilfe liegt in zwei Generationen vor (help.disguise.one und legacy-help.disguise.one). Ich zitiere die Fassung, deren Text abrufbar war.
- TriCaster-Belege stammen aus dem TriCaster-8000-Handbuch, also einer älteren Generation (NewTek, heute Vizrt). Die Konzepte (Macros, Hotspots, Buffers) gibt es weiterhin, Details können sich unterscheiden.
- Notch: Die Seite zu „Exposed Parameters“ war nur als Navigation abrufbar. Das Konzept steht deshalb ohne Detailbeleg in der Tabelle.
- Wo ich über die Quellen hinaus argumentiere (Abbildung auf unsere Sprache, Determinismus, Tick-Log), ist das eigene Analyse und kein Herstellerbefund.

---

## 1. Übersichtstabelle

| # | Konzept | Vorbild(er) | Problem im Showbetrieb | Abbildung | Priorität |
|---|---|---|---|---|---|
| 1 | Program/Preview (PGM/PVW, Preset-Bus), `take`/`cut` | ATEM, OBS Studio Mode, Ross, vMix | Nächstes Bild prüfen, bevor es live geht | (b) `xfade` → `defbus` mit PGM/PVW | **unverzichtbar** |
| 2 | Preview Transition (Übergang auf PVW proben) | ATEM PREV TRANS | Übergänge risikofrei proben | (b) `defbus` | wertvoll |
| 3 | Pre-roll / Warmhalten / „In Frame“-Preload | Hippotizer, disguise TC-Pre-roll, ATEM Stinger-Pre-roll | Kein Ruckeln beim Take (Decoder, Shader, Sim-Zustand) | (b) `defbus :warm`, Tally | **unverzichtbar** |
| 4 | Blind Edit (Kopie bearbeiten, Follow, Apply/Discard) | WATCHOUT 7, OBS Studio Mode | Showdatei während der Show ändern, ohne den Live-Ausgang anzufassen | (c) `blind` (Island-Fork) | **unverzichtbar** |
| 5 | M/E-Bus und Re-entry (Verschachtelung, Zyklusverbot) | Ross, ATEM (2 M/E), TriCaster | Komplexe Komposite aus Teilmischungen | (b) `compose`/`defbus` als Quellen | wertvoll |
| 6 | Transition-Typen Mix/Dip/Wipe/DVE/Stinger (Trigger-Punkt) | ATEM, vMix, OBS | Szenenwechsel gestalten; Stinger verdeckt harten Schnitt | (b) `xfade :kind` | **unverzichtbar** (Stinger) |
| 7 | Next-Transition-Auswahl (BKGD/KEY n), DSK-Tie | ATEM | Festlegen, welche Elemente gemeinsam wechseln | (b) `take :elements` | wertvoll |
| 8 | Upstream- vs. Downstream-Keyer, Clean Feed | ATEM, Ross | Logos/Hinweise über allem, auch über dem Übergang; Feed ohne Logos aufzeichnen | (b) Layer-Stack mit `downstream` und `tap` | **unverzichtbar** |
| 9 | Key-Typen (Luma, Linear/Fill+Key, Chroma, Pattern, DVE) | ATEM, Ross | Freistellen, Alpha von externen Quellen | (a) Shader-Nodes; Fill+Key als Typ | nett |
| 10 | SuperSource / Multi-Box-PiP | ATEM | Viele Quellen in einem Bild | (a) normales Patch-Layout | nett |
| 11 | Aux-Ausgänge (beliebige Quelle → beliebiger Ausgang, unabhängig von PGM) | ATEM, Ross | Monitore, Rückspiel, Aufzeichnung, NDI-Abgänge | (b) Output-Routing im Stage-Modell | **unverzichtbar** |
| 12 | Multiviewer mit Tally-Rahmen | ATEM, vMix Replay, TriCaster Buffers | Überblick für Regie/Operator | (b) Viewer-Rolle `:multiview` | wertvoll |
| 13 | Tally (on-air/preview-Status) | ATEM, vMix-Trigger, TriCaster Autoplay | Performer und System wissen, was live ist | (c) `tally` als abfragbarer Status | **unverzichtbar** |
| 14 | Macros (Aufzeichnung von Bedienaktionen mit Pausen) | ATEM, Ross CustomControls, TriCaster | Komplexe Sequenzen mit einem Tastendruck | (b) `cues` aus dem Tick-Log aufnehmen | wertvoll |
| 15 | Memories mit Attribut-Masken | Ross | Snapshots, die nur Teilbereiche zurückrufen | (b) `presets :scope` | wertvoll |
| 16 | Effects Dissolve (Slew zwischen Memories, diskrete Werte zuerst) | Ross | Interpolation zwischen Zuständen mit klarer Regel für Nicht-Interpolierbares | (b) Präzisierung von „Werte morphen“ | **unverzichtbar** |
| 17 | Merge-Transition (gleiche Elemente morphen, Rest blendet) | vMix | „Magic Move“ zwischen Szenen | (b) `xfade :merge` | **unverzichtbar** |
| 18 | Overlay-Kanäle mit In/Out-Transition, previewbar | vMix | Unabhängige Einblendungen | (b) `downstream`-Layer | wertvoll |
| 19 | Lifecycle-Trigger (OnTransitionIn/Out, OnCompletion, OnPlaybackTime) | vMix | Automatik beim Szenenwechsel | (b) `states`/Szene `:on-enter` usw. | wertvoll |
| 20 | Instant Replay (Dauermitschnitt, Mark In/Out, Events, Zeitlupe) | vMix Replay | Momente wiederholen | (b) Tick-Log-Replay + Pipeline-Ringpuffer | wertvoll |
| 21 | Hotspots (Bildregion löst Macro bei Eintritt/Austritt aus) | TriCaster | Bühnengeschehen steuert die Regie | (a) `defsignal` + `states` | nett |
| 22 | Buffers/Autoplay (Medien starten/stoppen mit Mischeraktivität) | TriCaster | Clips laufen nur, wenn sie zu sehen sind | (b) über Tally | wertvoll |
| 23 | Stage-Modell: Bühne → Screens → Feeds → Outputs | disguise | Content, Geometrie und Hardware sauber trennen | (c) `defstage` | **unverzichtbar** |
| 24 | Mapping-Typen (Direct, Feed, Perspective …) | disguise | Content auf Flächen bringen | (b) `defmapping` im Stage-Modell | **unverzichtbar** |
| 25 | Visualiser / Previz in 3D | disguise | Show vor dem Aufbau sehen und programmieren | (b) Viewer im Modus `:previz` | **unverzichtbar** |
| 26 | Projector Study (photometrische Heatmaps, PDF/CSV) | disguise | Planung, Abnahme, Projektorwahl | (c) `study` auf dem Stage-Modell | wertvoll |
| 27 | Slices / Input Selection / Slice Routing | Resolume Advanced Output | Teilbereiche auf Bildschirme; Layer an der Komposition vorbei routen | (b) Stage-Modell, `route` | wertvoll |
| 28 | Understudy / Failover (Rollen- und Feed-Übernahme, Matrix-Routing) | disguise, RenderStream | Ausfall eines Render-Servers | (b) Rollen + `:understudy` | **unverzichtbar** |
| 29 | Hot-Standby-Backup, Usage-Presets, Auto nur für Festinstallationen | Pixera | Nahtlose Übernahme; Gefahr von Fehl-Auto-Failover | (b) `failover :policy` | **unverzichtbar** |
| 30 | Verteilte Dienste, Show läuft ohne Editor, Runner läuft ohne Director weiter | WATCHOUT 7 | Kein Single Point of Failure | (a)/(b) Rollen + Viewer-Autonomie | **unverzichtbar** |
| 31 | Alternate Feed Scenes (Ausgabebelegung je Rolle) | disguise | Backup-Hardware hat andere Ausgänge | (b) Feed-Belegung je Rolle | wertvoll |
| 32 | Sockpuppet (Layer als Fixture-Personality für Lichtpulte) | disguise | Show vom Lichtpult aus fahren | (b) `bindings` exportiert Personality | wertvoll |
| 33 | Track/Sections mit Play-Modi (Play, Play-to-end-of-section, Loop-section, Next = GO) | disguise | Theater-Timing: halten, ohne einzufrieren | (b) `timeline` + `cues` | **unverzichtbar** |
| 34 | Timecode-Chase, TC-Tags, TC-Adjust-Offset, Set-List | disguise, Hippotizer, Smode | Sync zu Ton und Licht | (b) `timeline :clock` | wertvoll |
| 35 | Indirections (Keyframe zeigt auf Controller; Manual/List/OSC/DMX/UDP) | disguise | Content tauschen ohne Timeline-Edit (Logo, Zweitbesetzung) | (a)/(b) Content-Store + `slot` | wertvoll |
| 36 | Variablen mit Key-Mapping, Glättung, Clamp, Konfliktregeln; Conditional Cues | WATCHOUT 7 | Externe Eingänge in die Show | (a) `defsignal`/`defcontrol`; Konfliktregel übernehmen | wertvoll |
| 37 | Control Cues zwischen Timelines (Run/Pause/Stop/Jump, Priorität Stop > Pause > Run) | WATCHOUT 7 | Parallele Timelines koordinieren | (b) `timeline`/`cues` | wertvoll |
| 38 | Perform Mode / Engine COMP (separater Prozess, Reload on Crash) | TouchDesigner | Show-Stabilität, Isolation | (a) Viewer-Rolle; (b) Actor-Supervisor | nett |
| 39 | Exposed Parameters (Generativ-Block exportiert Parameter an Host) | Notch (nicht im Detail belegt) | Generativen Content im Medienserver bedienen | (a) `defcontrol` | nett |
| 40 | Layer-Stack mit Blend-Modes, Opacity, Master | Resolume, OBS | Komposition | (b) `compose` | **unverzichtbar** |
| 41 | Groups (Sub-Kompositionen) und Crossfader A/B-Busse | Resolume | Zwei Mischungen gegeneinander blenden | (b) `compose :bus` | wertvoll |
| 42 | Columns/Scenes und „Ignore Column Trigger“ | Resolume, Ableton | Ganze Zustände auf einmal auslösen; Hintergrund schützen | (b) `cues`/`presets` + `:sticky` | wertvoll |
| 43 | Decks (Clip-Sätze, Wechsel ohne Unterbrechung) vs. Composition (Wechsel dauert) | Resolume | Viel Material ohne Reload | (a) UI-Paging vs. Struktur-Ebene | nett |
| 44 | Trigger-/Launch-Modi (Normal/Toggle/Piano; Trigger/Gate/Toggle/Repeat) | Resolume, Ableton | Spielbarkeit | (b) `bindings`/`launch :mode` | wertvoll |
| 45 | Beat Snap / Launch-Quantisierung | Resolume, Ableton | Wechsel auf Takt | (c) quantisierte Events im Tick-Log | **unverzichtbar** |
| 46 | Legato (Abspielposition übernehmen) | Ableton | Clips tauschen, ohne aus dem Takt zu fallen | (b) `launch :legato` | wertvoll |
| 47 | Autopilot / Follow Actions (Next/Random/Jump, Chance, Linked/Unlinked) | Resolume, Ableton | Unbeaufsichtigter Betrieb, generative Abfolge | (b) `states`/`cues :follow` | wertvoll |
| 48 | Clip Target (eigener/aktiver/freier Layer) | Resolume | Polyphones Auslösen | (b) `launch :target` | nett |
| 49 | Dashboard (ein Regler → viele Parameter mit Range/Invert) | Resolume | Makro-Bedienung | (a) `defcontrol` | (abgedeckt) |
| 50 | Tempo-Quellen (Ableton Link, Denon StageLinQ, SMPTE, Tap) | Resolume | Sync mit DJ/Band | (b) `defclock` | wertvoll |
| 51 | Layer Transition (Übergang beim Clipwechsel im Layer) | Resolume | Weiche Wechsel pro Ebene | (a) `xfade` pro Layer | (abgedeckt) |
| 52 | Szenen-Tempo und -Taktart | Ableton | Song-Wechsel | (b) Szene setzt `defclock`-Werte | nett |
| 53 | Dashboard-Columns als „Momente der Show“ | Millumin | Theaterbetrieb als Folge von Momenten | (a) `cues` | (abgedeckt) |
| 54 | Cue Lists neben Timelines, Marker pausieren/triggern | Smode | Lichtpult-Denke und Timeline kombinieren | (a) `cues` + `timeline` | (abgedeckt) |

---

## 2. Details pro Konzept

### A. Bildmischer und Live-Regie

#### 1. Program/Preview (PGM/PVW) mit Take/Cut
- **Was:** Zwei Busse. Program ist das, was live gesendet wird, Preview (bei Ross „Preset“, PST) das, was als Nächstes kommt. Im ATEM-Handbuch heißt es: „The program bus source select buttons are used to hot switch sources to the program output“ und „The bottom row of buttons is the preview bus source selection“, und als Merksatz „the program row always shows what's on air“ [S1]. Ross-Memories speichern PGM- und PST-Bus getrennt [S37]. OBS hat dafür den Studio Mode: „Activating Studio Mode allows you to change your Scenes in the background“, und Zuschauer merken nicht, ob er aktiv ist [S36].
- **Problem:** Fehler vermeiden. Laut ATEM-Handbuch wurde das M/E-Bedienkonzept „über Jahrzehnte entwickelt, um Fehler beim Live-Schnitt zu vermeiden“ [S1].
- **Abbildung (b):** Das ist eine Erweiterung unserer `xfade`-Region: Ein **Bus** hat zwei Slots (`:program`, `:preview`), und `take` führt den xfade von PVW nach PGM aus. Bei generativen Inhalten heißt Preview nicht „ein Standbild ansehen“. Die PVW-Szene läuft als eigenes Island und hat beim Take schon den Zustand, mit dem sie live weiterläuft. Daraus folgt eine Designfrage: Läuft die PVW-Szene beim Take weiter (`:on-take :continue`) oder startet sie neu (`:restart`)? Im verteilten Betrieb müssen die Program-Viewer den Island-Zustand der PVW-Szene vor dem Take kennen. Weil Islands deterministisch sind, können sie die Szene ab dem „Arm“-Zeitpunkt aus dem Tick-Log mitsimulieren (siehe Nr. 3).
- **Priorität:** unverzichtbar.

#### 2. Preview Transition
- **Was:** ATEM: „The PREV TRANS button enables the preview transition mode … you can preview your transition as many times as you like“ [S1].
- **Problem:** Übergänge (besonders Stinger und DVE) vorab prüfen, ohne dass es auf Sendung geht.
- **Abbildung (b):** `(preview-transition bus true)` spielt den xfade auf dem PVW-Ausgang ab. Für generative Übergänge reicht das. Ein Proben „mit echtem Program-Bild“ braucht eine Kopie des PGM-Zustands auf dem Preview-Viewer, was über Island-Fork (Nr. 4) geht.
- **Priorität:** wertvoll.

#### 3. Pre-roll / Warmhalten / Preload
- **Was:** Hippotizer hat einen Play-Modus „In Frame“, der nur den ersten Frame zeigt und sich zum Vorladen eines Clips eignet [S19]. disguise empfiehlt bei Timecode-Tags „always leave a few bars for pre-roll“ [S10]. Der ATEM-Stinger hat „Pre roll“ als Trim am Clipanfang [S1].
- **Problem:** Beim Take darf nichts nachladen: kein Decoder-Seek, keine Shader-Kompilierung, keine leere Simulation.
- **Abbildung (b):** Zustand `:warm` zwischen `:idle` und `:preview`: Ressourcen laden, Pipelines vorpuffern, Shader kompilieren, Island-Simulation ab Tick N mitrechnen. Das ist eine Erweiterung von Bus und Tally (Nr. 13): Die Engine weiß, was als Nächstes kommen kann (PVW-Slot, nächster Cue der Cue-Liste), und wärmt es vor.
- **Priorität:** unverzichtbar. Bei GPU-Live-Coding ist es sogar wichtiger als bei Videomischern, weil Shader-Compile und Sim-Startzustand typische Ruckel-Ursachen sind.

#### 4. Blind Edit (Struktur ändern, ohne den Live-Ausgang anzufassen)
- **Was:** WATCHOUT 7: „Blind edit lets you change a timeline or composition without affecting live playback.“ Die Änderungen gehen in eine Kopie („Edits go into a copy“). „Follow“ synchronisiert die Kopie mit dem Playhead des Originals. „Apply“ schreibt die Kopie zurück, „Discard“ verwirft sie. Wer auf eine laufende Timeline anwendet, bekommt eine Warnung mit Bestätigungspflicht [S18]. Control Cues in blind bearbeiteten Kompositionen sind isoliert, damit Offline-Edits keine Live-Timelines starten oder stoppen [S17]. OBS Studio Mode ist die einfache Variante: Szenen im Hintergrund ändern [S36].
- **Problem:** Live-Coding oder Showänderung während der Vorstellung, ohne Risiko für den Ausgang.
- **Abbildung (c):** Das ist der fehlende Baustein für **Preview-vor-Program bei Code und Struktur**. Unsere Struktur-Ebene kennt bisher Recompile und Hot-Swap. Neu wäre ein **Blind-Fork**: Das Island wird per Snapshot geforkt, die Kopie bekommt den neuen Code und dieselben Eingangs-Events aus dem Tick-Log (Tablet-Strokes, Signale). So zeigt sie, wie die Änderung *jetzt* aussehen würde, nicht wie sie in einer leeren Szene aussähe. Apply heißt dann Hot-Swap mit State-Transfer oder ein `xfade` alt → neu („Struktur crossfadet“). Wichtig ist eine Isolationsregel nach WATCHOUT-Vorbild: Der Fork darf keine Seiteneffekte nach außen haben (keine Actor-Messages an echte Geräte, kein DMX, keine Control Cues).
- **Priorität:** unverzichtbar.

#### 5. M/E-Busse und Re-entry
- **Was:** Ross: „Re-entry takes the output of an ME and uses it as the background or key on the other ME.“ Ein ME darf nicht in sich selbst re-entered werden, Schleifen sind ohne Option verboten, und Ketten mit mehr als 4 MEs können Line-Drops verursachen [S40]. Ross kennt außerdem die „MiniME“, ein abgespecktes ME nur für Cuts und Dissolves [S39].
- **Problem:** Komplexe Bilder aus Teilmischungen, die jeweils eigene Übergänge haben.
- **Abbildung (b):** Bei uns ist jeder `compose`/`defbus` ein Wert vom Typ Bild und damit auch als Quelle verwendbar. Aus dem Ross-Modell übernehmen wir die **statische Zyklusprüfung** (kein Re-entry-Loop ohne explizites Feedback-Konstrukt mit Frame-Delay) und eine **Latenz- und Tiefenanalyse** für Ketten.
- **Priorität:** wertvoll.

#### 6. Transition-Typen: Mix, Dip, Wipe, DVE, Stinger
- **Was:** ATEM bietet „mix, wipe, stinger and DVE transitions“ und mit Shift auch Dip [S1]. Der Stinger nutzt „a special keyer that is built into the transition block“, mit den Parametern Pre-roll, Clip Duration, **Trigger Point** („the time at which the switcher will start the background mix transition“) und Mix Rate („the duration of the mix that will occur between preview and program under the animation“) [S1]. vMix führt Stinger und eine Merge-Transition [S32], OBS bringt Fade und Cut mit [S36].
- **Problem:** Gestaltete Wechsel. Der Stinger verdeckt außerdem einen harten Wechsel unter einer Animation.
- **Abbildung (b):** `xfade` bekommt `:kind`. Der **Stinger ist für uns besonders wertvoll**: Bei Strukturwechseln, bei denen beide Szenen nicht gleichzeitig laufen können (GPU-Budget, exklusive Geräte wie eine Kamera), verdeckt eine Animation den harten Swap. Der Trigger-Punkt ist dann der Moment, in dem das Hot-Swap passiert. Das ist eine Alternative zur `xfade`-Region, die immer beide Szenen parallel braucht.
- **Priorität:** unverzichtbar (Stinger), wertvoll (Rest).

#### 7. Next-Transition-Auswahl und DSK-Tie
- **Was:** ATEM: „The BKGD, KEY 1, KEY 2, KEY 3, KEY 4 buttons are used to select the elements which will transition“. Mit DSK TIE wird der Downstream-Keyer an die nächste Transition gebunden, „so that the DSK can be taken to air with the next transition“ [S1].
- **Problem:** Mehrere Elemente sollen atomar zusammen wechseln, andere stehen bleiben.
- **Abbildung (b):** `(take bus :elements [:bg :key1 :logo])`. Das ist eine Teilmengen-Transition und passt zu Ross-Memory-Attributen (Nr. 15).
- **Priorität:** wertvoll.

#### 8. Upstream- vs. Downstream-Keyer, Clean Feed
- **Was:** ATEM: „Downstream keyers are always layered over the top of everything including the transition“. Upstream-Keyer gehören zum M/E (bis zu vier pro M/E) [S1]. „Clean Feed 1 … is identical to the program output, however does not include any of the downstream keyer contents“, nützlich, um einen Master „without logos or bugs“ aufzuzeichnen [S1].
- **Problem:** Persistente Einblendungen (Logo, Untertitel, Sicherheitshinweis, Notbild) sollen nicht mit der Szene wechseln. Außerdem braucht man saubere Abgriffe für Aufzeichnung und Weiterleitung.
- **Abbildung (b):** Im Layer-Stack gibt es eine **Grenze**: Was unter ihr liegt, ist Inhalt der `xfade`-Region (upstream), was darüber liegt, ist `downstream` und vom Szenenwechsel unberührt. Benannte **Taps** (`(tap :clean)`) machen Zwischenstände als Ausgänge verfügbar, etwa für Aufzeichnung, NDI oder Aux. Unser `:fallback` (Notbild) sitzt logisch ganz oben als letzter Downstream-Layer.
- **Priorität:** unverzichtbar.

#### 9. Key-Typen
- **Was:** ATEM unterscheidet Luma-, Linear- (Fill und Key als zwei Signale), Chroma-, Pattern- und DVE-Keys [S1]. Ross UltraChrome kann Video und Alpha getrennt an externe Geräte ausgeben [S39].
- **Abbildung (a):** Das sind normale Shader-Nodes. Relevant ist nur der **Typ „Fill + Key“** bzw. premultiplied vs. straight alpha für externe Quellen (NDI mit Alpha, SDI-Fill/Key-Paare).
- **Priorität:** nett.

#### 10. SuperSource
- **Was:** ATEM: „SuperSource (Picture in Picture or PIP) that will allow you to arrange multiple sources on the monitor at one time“, mit Boxen sowie Art-Fill/Key als Vorder- oder Hintergrund [S1].
- **Abbildung (a):** Normales Layout im Patch. Als Konzept nichts Neues.
- **Priorität:** nett.

#### 11. Aux-Ausgänge
- **Was:** ATEM: „Auxiliary outputs can use any internal and external video sources … switch cleanly and can be used as cut only switchers independent of the main program outputs.“ Clean Feeds sind als geschützte Quellen auf Aux routbar [S1]. Ross-Memories rufen Aux-Belegungen optional mit ab [S37].
- **Problem:** Bühnenmonitore, Rückspiel für Performer, Aufzeichnung, Streams.
- **Abbildung (b):** Teil des Stage- und Output-Modells (Nr. 23): Ein `aux` ist ein Ausgang mit eigener, schaltbarer Quelle. Für uns ist besonders der **Rückspiel-Monitor für die Malerin** interessant (sie sieht PGM, PVW oder ihren eigenen Layer).
- **Priorität:** unverzichtbar.

#### 12. Multiviewer
- **Was:** ATEM: „Each multi view includes 8 video input views, with preview and program views“ [S1]. Bei vMix Replay zeigt die MultiView-Ausgabe zwei Playback-Kanäle neben acht Kameras [S35]. TriCaster beschreibt sein Buffers-Modul als „a combined multiview, player and asset management tool“ [S41].
- **Abbildung (b):** Eine Viewer-Rolle mit Layout `:multiview`, die Taps, Busse und Quellen in Kacheln zeigt, mit Tally-Rahmen (Nr. 13). Sie passt zu „UI-as-patch pro Person“.
- **Priorität:** wertvoll.

#### 13. Tally
- **Was:** ATEM: „Tally is included with red for sources on air, and green for preview“ [S1]. vMix-Trigger feuern auf OnTransitionIn/Out und OnOverlayIn/Out [S34]. TriCaster startet und stoppt Buffer per Autoplay „based on Switcher activity“ [S41].
- **Problem:** Kameraleute und Performer müssen wissen, ob sie live sind. Das System muss wissen, was gerendert werden muss.
- **Abbildung (c):** **Tally als Sprachkonzept**: Jede Quelle, Szene und jeder Layer hat einen abgeleiteten Status `:program | :preview | :warm | :idle` (plus `:aux` und `:recording`), der als Signal abfragbar ist. Drei Nutzungen:
  1. **Render-Budget:** Szenen im Status `:idle` schlafen, `:warm` simuliert ohne Rendern oder mit niedriger Auflösung, `:program` bekommt volle Qualität.
  2. **Performer-Feedback:** Auf Julias Tablet kann eine rote LED oder ein Rahmen zeigen, ob ihr Layer live ist.
  3. **Autoplay:** Clips oder Pipelines starten bei `:program` (TriCaster-Prinzip).
- **Priorität:** unverzichtbar.

#### 14. Macros
- **Was:** ATEM: „A macro is an easy way to automate a sequence of switcher actions“. Ein Macro zeichnet „every setting, press of a button, and switcher action“ auf, aber „only … the settings you change“. Pausen fügt man manuell ein und muss dabei die Transition-Dauer mit einrechnen [S1]. Ross CustomControls „brings the power of macros to the switcher operator“ [S39]. TriCaster löst Macros durch viele Ereignisse aus [S41][S42].
- **Abbildung (b):** Unsere Bedien-Events landen ohnehin im Tick-Log. Ein Macro ist deshalb ein **aus dem Tick-Log ausgeschnittener Event-Abschnitt**, der als `cue` gespeichert wird (relative Zeiten statt fester Pausen). Ein Fallstrick aus dem ATEM-Handbuch: Pausen müssen die Transition-Dauer einschließen. Bei uns wäre „warte auf Ende des xfade“ ein eigenes Event (`:await :transition-done`) statt einer festen Zeit.
- **Priorität:** wertvoll.

#### 15. Memories mit Attribut-Masken
- **Was:** Ross: „A memory register is a snapshot of the current state of the switcher“. Die Attribute legen fest, welche Teile beim Recall angewendet werden, pro ME, MiniME, Aux, Key und Bus, und können beim Speichern oder beim Abrufen gesetzt werden. „Run Auto“ legt fest, ob nach dem Recall automatisch eine Transition läuft [S37].
- **Abbildung (b):** `presets` bekommt einen `:scope`: Pfadmasken, welche Teilbäume ein Recall betrifft. Die Maske kann beim Speichern gesetzt und beim Abrufen überschrieben werden.
- **Priorität:** wertvoll.

#### 16. Effects Dissolve: Interpolation zwischen Zuständen
- **Was:** Ross: Ein Effects Dissolve „allows you to have the switcher slew from one memory to another using a memory recall“. Interpoliert werden nur „elements such as clip level, pattern position, and DVE settings“. Nicht interpolierbare Dinge (Key-Priorität, Crosspoints, Pattern, Next-Transition) werden **zuerst** angewendet, danach slewt der Mischer. Die Dauer ist die Rate der **Zielmemory** [S38].
- **Problem:** Sauber definieren, was beim Morph mit diskreten Werten passiert.
- **Abbildung (b):** Das ist genau unser Prinzip „Werte morphen, Struktur crossfadet“, und Ross liefert eine konkrete, bewährte Regel für den Grenzfall. Vorschlag: Jeder Typ ist entweder `Lerp` oder `Discrete`. Für `Discrete` gibt es eine Policy `:snap :at-start | :at-end | :at-mid | :crossfade`. `:crossfade` heißt, dass das betroffene Teilbild doppelt gerendert und geblendet wird, also eine lokale `xfade`-Region. Default wie bei Ross ist `:at-start`. Die Dauer kommt vom Ziel-Preset, wenn der Aufruf keine eigene angibt.
- **Priorität:** unverzichtbar.

#### 17. vMix Merge: identitätsbasiertes Morphing
- **Was:** vMix: Merge „seamlessly animates matching Inputs between Preview and Output“. „Any other layers or inputs that do not appear in both Preview and Output will transition using the Fade transition effect“ [S32].
- **Problem:** Szenenwechsel, bei denen gemeinsame Elemente (Logo, Bild-im-Bild, Malerei-Layer) ihre Position, Größe oder Farbe kontinuierlich verändern, statt durchgeblendet zu werden.
- **Abbildung (b):** Damit lassen sich unsere beiden Hälften „Werte morphen“ und „Struktur crossfadet“ **in einer Transition vereinen**: `xfade :merge` matcht Knoten der alten und neuen Szene über eine stabile Identität (Node-ID, Name, `:key`). Gematchte Knoten werden gemorpht, also nur ihre Parameter interpoliert, ohne doppeltes Rendern. Ungematchte Knoten laufen über die normale xfade-Region. Das ist auch eine GPU-Ersparnis: Nur die Differenz muss doppelt laufen. Voraussetzung sind stabile IDs im Graph und Text, die das LLM-Tooling erhalten muss.
- **Priorität:** unverzichtbar.

#### 18. Overlay-Kanäle
- **Was:** vMix: Overlay-Buttons legen einen Input über das Bild, ein zweiter Klick nimmt ihn „with the transition running in reverse“ wieder weg. Ein Rechtsklick zeigt das Overlay im Preview, und „An Overlay that is being previewed will be sent to the Output automatically when the next transition or cut occurs“ [S33].
- **Abbildung (b):** `downstream`-Layer mit eigener In/Out-Transition und PVW-Fähigkeit. Das deckt sich mit DSK-Tie (Nr. 7).
- **Priorität:** wertvoll.

#### 19. Lifecycle-Trigger
- **Was:** vMix-Trigger mit OnTransitionIn/Out, OnOverlayIn/Out, OnCompletion, OnPlaybackTime/Remaining und OnCountdownCompleted. Die Tasks laufen in Listenreihenfolge, „Delay“ ist auf 30 s begrenzt, „Triggers should not be used for long running operations“, und Transition-Effekte wirken in OnTransitionIn/Out nicht, damit keine Schleifen entstehen [S34].
- **Abbildung (b):** Szenen und `states` bekommen Hooks `:on-enter`, `:on-exit`, `:on-complete`, `:at (time …)`. Aus vMix übernehmen wir die **Schleifenvermeidung**: Ein Hook darf keinen Take auf denselben Bus auslösen, ohne dass das explizit erlaubt ist. Lange Abläufe gehören in Actors, nicht in Hooks.
- **Priorität:** wertvoll.

#### 20. Instant Replay
- **Was:** vMix Replay zeichnet bis zu acht Kameras kontinuierlich auf, mit Mark In/Out „on the fly“, 20 Event-Listen, einem Default-Kamerawinkel pro Event und Zeitlupe von 0 bis 100 % [S35]. vMix-Trigger kennen OnReplayEventsCompleted [S34].
- **Abbildung (b):** Zwei Wege. Für Pipelines (Kameras, NDI) braucht es einen **Ringpuffer** als Pipeline-Knoten mit Mark In/Out. Für Islands haben wir Replay schon über das Tick-Log, und hier liegt ein Alleinstellungsmerkmal: Ein Replay der *Entstehung einer Zeichnung* ist eine Re-Simulation aus Strokes und kostet keine Videoaufzeichnung. Auf Wunsch geht das mit anderer Kamera, anderem Look oder in Zeitlupe, also ein „Instant Replay mit anderem Kamerawinkel“ für generative Inhalte.
- **Priorität:** wertvoll (für Projection Painting fast unverzichtbar als Show-Moment).

#### 21. Hotspots
- **Was:** TriCaster: Bildregionen auf einer Videoquelle lösen beim Eintritt („On Screen“) und Austritt („Off Screen“) Macros aus, mit 8 Hotspots pro Quelle [S42].
- **Abbildung (a):** `defsignal` (Region in einem Kamerabild → bool) plus `states`-Übergänge. Für Touchtables und Installationen ist das genau das Muster „reduzierte Eingangsgröße → Ereignis“.
- **Priorität:** nett (als Konzept abgedeckt, sinnvoll als Beispiel in der Standardbibliothek).

#### 22. Buffers / Autoplay
- **Was:** siehe [S41]. Animierte Buffer laufen entweder in Schleife oder „auto-run once when displayed“, und Autoplay startet und stoppt mit der Mischeraktivität.
- **Abbildung (b):** Läuft über Tally (Nr. 13): `(clip … :autoplay :on-program)`.
- **Priorität:** wertvoll.

### B. Medienserver

#### 23. Stage-Modell (disguise: Stage-, Feed- und Output-Ebene)
- **Was:** disguise trennt drei Ebenen. Die Stage-Ebene zeigt im Stage Visualiser „a 3D visualisation of the stage and screens“, Timeline-Video läuft dort in Echtzeit auf der Bühne. Die Feed-Ebene zeigt, „how content is mapped from your virtual screens in the Stage level“ auf die Output-Heads. Die Outputs sind die physischen Ausgänge, „The Feed editor controls how the screen content is configured on the output heads“. Helligkeit und Fades auf Output-Ebene ändern die Visualiser-Ansicht nicht [S5].
- **Problem:** Content-Erstellung, Bühnengeometrie und Hardware-Verkabelung entkoppeln. Eine Show soll ohne Content-Änderung auf andere Hardware umziehen können.
- **Abbildung (c):** Neues Konzept `defstage`: Flächen (Mesh, Rechteck, LED-Wand mit Pixelraster und Pitch), Projektoren (Pose, Linse, Lumen, Auflösung), Kameras. Content wird auf Flächen gemappt (`defmapping`), Flächen auf Feeds (`defoutputs`), Feeds auf Viewer und Ausgänge. Damit wird auch die „viewer pro Projektor/LED-Wand“-Rolle sauber: Ein Viewer rendert die Feeds seiner Ausgänge.
- **Priorität:** unverzichtbar.

#### 24. Mapping-Typen
- **Was:** disguise Feed Mapping: „sub-sample rectangular areas in a content area“ und auf Screens kopieren, sodass „all your screens can easily be turned into one overall raster“. Direct Mapping ist der Default für neue Screens, Perspective der Default für Kameras. Insgesamt gibt es sechs Mapping-Typen [S6].
- **Abbildung (b):** `defmapping :type :direct | :feed | :perspective | :uv | :spherical …` als Teil von `defstage`. Feed-Mappings sind exportier- und importierbar [S6]. Bei uns sind sie einfach Text im Patch.
- **Priorität:** unverzichtbar.

#### 25. Visualiser / Previz
- **Was:** siehe [S5]. Die Bühne ist in Echtzeit aus jedem Winkel zu sehen, Content läuft „without slow re-renders“.
- **Problem:** Shows vor dem Aufbau programmieren, Kunden zeigen, Kirchenraum oder LED-Raum simulieren.
- **Abbildung (b):** Ein Viewer im Modus `:previz` rendert nicht die Feeds, sondern die 3D-Bühne mit simulierter Projektion. Mit dem Editor (WASM) kann das sogar im Browser beim Kunden laufen. Previz plus Blind-Fork (Nr. 4) ergibt „Änderung im 3D-Raum zeigen, bevor sie auf die Projektoren geht“.
- **Priorität:** unverzichtbar.

#### 26. Projector Study
- **Was:** disguise exportiert ein PDF mit „photometric heatmaps of the scene and projector properties“, wahlweise in Luminanz (nits) oder Beleuchtungsstärke (lux), mit einem Zielwert, einer Projektortabelle (auch als CSV) und dokumentierten Grenzen: ideal diffuse (Lambert-)Flächen, keine Lampenalterung, keine Fokus- oder Uniformitätsfehler [S7].
- **Abbildung (c):** `(study stage :metric :lux :target 300 :export …)`. Mit Stage-Modell und GPU ist das eine Compute-Pass-Analyse (Pixeldichte, Überlappung und Leuchtdichte als Heatmap-Shader). Für Angebote (Kirchenräume, Festivals) ist das ein Verkaufsargument.
- **Priorität:** wertvoll.

#### 27. Slices, Input Selection, Slice Routing
- **Was:** Resolume Advanced Output: „The Input Selection stage shows a preview of your composition output“. Screens bestehen aus Slices, und „a screen should always contain at least one slice“ [S27]. Slice Routing setzt einen Layer, eine Gruppe, den Preview oder einen anderen Screen als Input eines Slices. Dabei gilt „by routing a layer to a slice, you actively decide to bypass the composition completely“: Blend-Modes und Kompositionseffekte entfallen [S28].
- **Abbildung (b):** Im Stage- und Output-Modell kann ein Feed entweder eine Region der Gesamtkomposition oder direkt einen Tap bzw. Layer abgreifen. Die Resolume-Warnung zeigt, dass beides sichtbar unterschiedlich ist. Wir sollten das im Typ ausdrücken (`:source (region …)` vs. `:source (tap …)`).
- **Priorität:** wertvoll.

#### 28. Understudy / Failover (disguise)
- **Was:** Ein Understudy ist eine Backup-Maschine. Failover kann automatisch nach Timeout, per Transport-Befehl, per Button oder per API ausgelöst werden. Beim „replace“ übernimmt der Understudy „the characteristics of the failed machine, including role and feeds“. Die ausgefallene Maschine wird ignoriert, Designer kann aber nicht garantieren, dass sie wirklich schweigt. Matrix-Routing schaltet die Ausgänge um, „as soon as the Understudy has been configured for its new role“. Live-Update läuft beim Ausfall eines Actors weiter, beim Ausfall des Directors stoppt es für die ganze Session. „Restore“ mitten in der Show soll man vermeiden, im Zweifel die ausgefallene Maschine vorher neu starten [S2]. Bei RenderStream wird ein Stream per „Mark as Failed“ markiert, danach schaltet disguise automatisch auf den Understudy [S4].
- **Abbildung (b):** Wir haben Standby und Failover bisher nur für den Server. Neu wären:
  - `:understudy-of` für Viewer-Gruppen.
  - **Rollen statt Maschinen**: Feeds und Ausgänge sind an Rollen gebunden, nicht an Hosts.
  - **Fencing**: Die ausgefallene Maschine wird logisch ausgeschlossen, ihre Events werden ignoriert.
  - **Hook für Hardware-Matrix** (`:on-takeover`).
  - **Restore nur manuell.**
  
  Unser Vorteil sind die deterministischen Islands. Ein Hot-Standby-Viewer kann denselben Frame aus dem Tick-Log rechnen und ist damit frame-genau statt nur „warm“.
- **Priorität:** unverzichtbar.

#### 29. Pixera Backup (Hot Standby, Usage Presets, Policy)
- **Was:** Pixera überträgt Ausgänge nur auf den Backup, wenn „the outputs do have the same naming scheme“. **Usage Presets** sind Snapshots der Live-System-Einstellungen (Ausgangsbelegung, Mappings, Warps) und werden beim Backup übertragen. Im Full-Backup-Szenario „the backup system basically runs simultaneously to the live system“. Auto-Switch wird empfohlen „only for fixed installation projects“. Control Actions („System Lost“) können eine Videomatrix umschalten. Audio-Einstellungen werden nicht verteilt [S13]. Beim Manager-Backup übernimmt der Backup-Manager die Outputs und Clients verlorener Mitglieder. Automatik wird auch hier nur für Installationen ohne Techniker vor Ort empfohlen [S14].
- **Abbildung (b):** Drei Lehren:
  1. **Logische Ausgangsnamen** sind die Identität, nicht GPU-Port-Nummern.
  2. **Failover-Policy pro Venue-Typ**: `:manual` für Live-Shows, `:auto` für Installationen, weil ein Fehl-Failover in einer Show schlimmer sein kann als ein manueller Eingriff.
  3. **Was nicht repliziert wird, muss explizit sein** (Audio-Treiber bei Pixera). Bei uns gehören Geräte-Settings deshalb in ein deklaratives Venue-Profil, das alle Rollen kennen.
- **Priorität:** unverzichtbar.

#### 30. WATCHOUT 7: verteilte Dienste und Graceful Degradation
- **Was:** Producer (UI) wird nach dem Setup nicht mehr gebraucht („Shows can run without Producer after setup“). Der Director koordiniert und ist NTP-Zeitserver. Runner spielen ab, der Asset Manager optimiert und verteilt Medien, Operative übersetzt OSC, Art-Net und HTTP. Runner laufen weiter, wenn der Director wegfällt, und Renderer halten ihre Ausgabe, wenn ihr Runner die Verbindung verliert. „Distributed processing eliminates single points of failure“ [S15].
- **Abbildung (a)/(b):** Unsere Rollen bilden das schon ab: Editor = Producer, Server = Director, Viewer = Runner, Content-Store = Asset Manager, Input = Operative. Neu wäre die **Viewer-Autonomie**: Fällt der Server weg, rechnet ein Viewer seine Islands lokal weiter (sie sind deterministisch und brauchen nur noch keine neuen Bedien-Events), bis Server oder Standby zurück sind oder ein Timeout auf `:fallback` geht. Die Zeitbasis kommt vom Server, ein NTP- bzw. PTP-artiger Dienst gehört zur Server-Rolle.
- **Priorität:** unverzichtbar.

#### 31. Alternate Feed Scenes
- **Was:** disguise: Director und Actor haben je eine eigene Feed Scene, und der Understudy lädt die Szene der Rolle, die er übernimmt. Bei unterschiedlicher Hardware (VX 2 mit 2 vs. VX 4 mit 4 Ausgängen) werden Virtual Heads benutzt [S3].
- **Abbildung (b):** Feed-Belegung pro Rolle und pro Hardware-Profil. Ein Viewer, der eine Rolle übernimmt, bekommt das passende Feed-Layout. Virtual Heads entsprechen logischen Ausgängen, die auf physische Ports gemappt werden.
- **Priorität:** wertvoll.

#### 32. Sockpuppet
- **Was:** disguise behandelt Layer-Typen „as fixture personalities“. Lichtpulte (Art-Net, sACN), OSC- und HTTP-Systeme steuern damit Layer und Parameter, XML-Personalities lassen sich ins Pult exportieren. Seit r30.8 verteilt der Director Steuerdaten synchron an alle Maschinen, vorher war Frame-Sync nicht garantiert [S11].
- **Abbildung (b):** `bindings` erzeugt aus einer Menge von `defcontrol`s eine exportierbare Fixture-Personality (z. B. GDTF/XML) für das Lichtpult. Eingehende DMX-Werte laufen über das Tick-Log, damit ist frame-synchrone Verteilung automatisch gegeben, ein Vorteil gegenüber dem disguise-Problem vor r30.8.
- **Priorität:** wertvoll.

#### 33. Track, Sections und Play-Modi (disguise)
- **Was:** Normales Play „does not respect section boundaries“. **Play-to-end-of-section** hält den Playhead am Sektionsende an, der Content läuft dabei aber weiter. Loop-section springt zurück. „Next section“ ist laut Handbuch „the equivalent of hitting the next cue“. Sektionen enden „just before the next cue point“, und Set-Lists ordnen Tracks [S9]. WATCHOUT unterscheidet Pause (eingefroren) und Stop (nicht mehr gerendert) [S17]. Hippotizer hat Play-Modi wie Ping Pong, Out Frame (halten) und Inner Loop (Intro/Loop/Outro) [S19].
- **Problem:** Im Theater wartet man auf den Schauspieler. Das Bild soll „halten“, generative Inhalte sollen aber weiterleben.
- **Abbildung (b):** `timeline` bekommt Sections und einen Transport-Modus `:play | :to-section-end | :loop-section`, und `GO` (aus `cues`) heißt „nächste Section“. Wichtig für uns: **„Hold“ ist nicht „Pause“**. Die Zeit der Timeline steht, die Zeit der Islands läuft weiter. Die Sprache braucht dafür zwei Uhren, Timeline-Zeit und Welt-/Tick-Zeit. Ein Inner Loop (Intro → Loop bis GO → Outro) ist dasselbe Muster auf Clip-Ebene.
- **Priorität:** unverzichtbar.

#### 34. Timecode-Chase
- **Was:** disguise „can chase external SMPTE timecode“ (LTC, MTC) und reagiert zusätzlich auf MIDI-Noten, MSC, OSC und Art-Net [S8]. TC-Tags setzen Startpunkte, bei mehreren passenden Tracks gewinnt der erste der Set-List, und **TC adjust** verzögert pro Track, etwa für Front-of-House-Laufzeiten [S10]. Hippotizer: Der Play-Modus bestimmt, wie ein Clip unter Timecode reagiert, z. B. Halten auf dem Out-Frame [S19]. Smode weist Timelines und Cue-Lists LTC/MTC-Eingänge zu [S21].
- **Abbildung (b):** `(timeline … :clock (ltc :in "audio-3") :offset -40ms)`. Das Verhalten bei Timecode-Ausfall (Freewheel, Halten, Stoppen) war in den gelesenen Seiten nicht beschrieben, wir müssen es selbst festlegen: `:on-dropout :freewheel 2s :then :hold`.
- **Priorität:** wertvoll.

#### 35. Indirections (disguise)
- **Was:** Indirections sind „keyframes that can be replaced remotely when the user sends a specified command“. Der Keyframe zeigt auf einen Controller vom Typ Manual, List (Index), Sequenced (eigener Layer), OSC, DMX oder UDP. Anwendungen sind Logo-Tausch und Zweitbesetzung („when a different performer covers a role“). OSC-, DMX- und UDP-Werte überleben keinen Neustart [S12].
- **Abbildung (a)/(b):** Unsere Inhalte-Ebene (Kunden-CMS, Content-Store mit Publish) deckt das Prinzip ab. Ergänzung: ein benannter **`slot`** im Patch, der auf Content-Store-Einträge zeigt, mit Selektor (manuell, Liste mit Index, Signal). Aus dem disguise-Fallstrick folgt: Slot-Belegungen müssen persistent sein (Content-Store), nicht flüchtig.
- **Priorität:** wertvoll.

#### 36. WATCHOUT-Variablen und Conditional Cues
- **Was:** Variablen sind „the bridge between external inputs and show behavior“. Jede hat einen Key pro Protokoll, Glättung (linear oder zirkulär, Default 50 ms), Clamp und einen Default. Variable Cues animieren Variablen per Tween. Bei Konflikten gilt „The cue that starts later in time wins“, zwischen Timelines gewinnt die oberste. Undefinierte Namen ergeben still 0.0, „which can cause hard-to-spot bugs“. Conditional Cues rendern nur bei wahrem Ausdruck [S16].
- **Abbildung (a):** `defsignal` und `defcontrol` decken das ab. Zwei Lehren: (1) Eine **explizite Konfliktregel**, wenn mehrere Automationen denselben Wert schreiben, das gehört zu unseren Modi `:touch`/`:latch`/`:write`. (2) Undefinierte Namen müssen ein **Compile-Fehler** sein, kein stilles 0.0.
- **Priorität:** wertvoll (als Designregel).

#### 37. Control Cues zwischen Timelines
- **Was:** WATCHOUT: Run, Pause, Stop, Jump (ToTime/ToCue). Bei gleichzeitigen Befehlen gilt „Stop > Pause > Run“. Das Targeting ist Legacy, List oder All mit Ausnahmen, „Skip Self“ verhindert Selbst-Retrigger [S17].
- **Abbildung (b):** `timeline` und `cues` bekommen Befehle auf andere Timelines mit einer **definierten Prioritätsregel**. Das ist deterministisch auflösbar, weil alles in einem Tick passiert.
- **Priorität:** wertvoll.

#### 38. TouchDesigner Perform Mode und Engine COMP
- **Was:** Perform Mode rendert nur ein Window COMP, der Netzwerk-Editor ist zu, das spart Speicher, ermöglicht Fullscreen-Exclusive gegen Stutter und senkt das Risiko versehentlicher Änderungen [S43]. Engine COMP lädt ein .tox in einem eigenen Prozess, hat „Reload on Crash“ und Puffer für unterschiedliche Cook-Raten. Parameter fließen nur in eine Richtung [S44].
- **Abbildung (a)/(b):** Der Perform Mode entspricht unserer Trennung von Viewer- und Editor-Rolle. Engine COMP entspricht einem **prozessisolierten Actor bzw. Island mit Supervisor** (OTP-Restart) und **Puffern zwischen verschiedenen Tick-Raten**. Das passt zu „je eigene Bildrate pro Viewer“.
- **Priorität:** nett (Konzepte schon vorhanden; Bestätigung des Designs).

#### 39. Notch Exposed Parameters
- **Was:** Notch-Blocks geben Parameter an Host-Medienserver weiter (Seitentitel: „Exposing properties to host applications / media servers“). Details waren nicht abrufbar.
- **Abbildung (a):** `defcontrol` als öffentliche Schnittstelle eines Patches.
- **Priorität:** nett.

### C. VJ-Software

#### 40. Layer-Stack mit Blend-Modes
- **Was:** Resolume: „Every layer is a layer of paint on your canvas“. Der Default-Blend-Mode ist Add, der die Ausgabe schnell aufhellt, Multiply und Darken helfen dagegen. Es gibt V/A-Fader und einen Master pro Layer [S23]. „Only one clip from each layer can play at a time“ [S26]. In OBS liegt eine Quelle, die in der Liste höher steht, „on top“ [S36].
- **Abbildung (b):** `compose` mit typisierten Blend-Modes. Für uns relevante Punkte: (1) Ein Blend-Mode ist ein **diskreter** Wert, Morphing zwischen Blend-Modes heißt beide rendern und blenden (Regel aus Nr. 16). (2) Der Farbraum der Mischung (linear vs. sRGB, Bit-Tiefe) muss explizit sein. Resolume bietet 8/16 bpc als Kompositionseinstellung [S24]. (3) „Ein Clip pro Layer“ ist eine nützliche Invariante für Clip-Launching.
- **Priorität:** unverzichtbar.

#### 41. Groups und Crossfader-Busse
- **Was:** Resolume-Gruppen sind „little sub compositions“ [S26]. Layer und Gruppen lassen sich Bus A oder B zuweisen, „then fade between buses“, mit eigenem Blend-Mode und Kurve. Die gebusten Layer müssen im Stack zusammenhängen, sonst gibt es unerwartete Ergebnisse [S24].
- **Abbildung (b):** `(bus :a [...] :b [...] :crossfader c)` innerhalb von `compose`. Die Resolume-Einschränkung (zusammenhängende Layer) können wir vermeiden, wenn A und B echte Teilkompositionen sind, die erst danach in den Stack eingehen.
- **Priorität:** wertvoll.

#### 42. Columns/Scenes und „Ignore Column Trigger“
- **Was:** Resolume-Columns lösen ganze Spalten aus. „Ignore Column Trigger“ schützt Clips oder Layer, etwa „a background clip or a continuous audio track“ [S22]. Bei Ableton sind Scenes Zeilen, „Scene Launch“ startet alle Clips der Zeile, danach wird automatisch die nächste Szene vorgewählt. Scenes können Tempo und Taktart setzen [S30]. Bei Millumin repräsentiert jede Dashboard-Spalte „a moment of your show“ [S20].
- **Abbildung (b):** Eine Szene ist ein Preset über Clip-Slots. `:sticky` bzw. `:ignore-scene` an Layern entspricht Resolumes Schutz. Die automatische Vorwahl der nächsten Szene ist dasselbe wie „nächster Cue steht in PVW“, eine Brücke zwischen VJ- und Mischer-Welt.
- **Priorität:** wertvoll.

#### 43. Decks vs. Composition
- **Was:** Resolume: Decks teilen Clips auf, Deckwechsel geht sofort und ohne Unterbrechung. Ein Kompositionswechsel „takes a moment“ [S26].
- **Abbildung (a):** Das spiegelt exakt unsere Ebenen: Deck = Werte- bzw. UI-Ebene (keine Strukturänderung), Composition = Struktur-Ebene. Wir sollten im UI sichtbar machen, auf welcher Ebene ein Wechsel liegt.
- **Priorität:** nett.

#### 44. Trigger-/Launch-Modi
- **Was:** Resolume hat Normal (Retrigger startet neu), Toggle und Piano (läuft nur, solange gedrückt) [S22]. Ableton hat Trigger, Gate, Toggle und Repeat („triggered repeatedly at the clip quantization rate“) sowie Velocity-Einfluss [S31].
- **Abbildung (b):** `launch :mode` in `bindings`. Repeat ist interessant für generative Stößel, z. B. Partikel-Bursts im Takt.
- **Priorität:** wertvoll.

#### 45. Beat Snap / Launch-Quantisierung
- **Was:** Resolume Beat Snap lässt Clips „wait until the next beat, the next bar, in 2 bars, in 4 bars and so on“, pro Clip oder „Composition determined“ [S22]. Bei Ableton gilt Quantisierung auch für Follow Actions [S31]. Tempo-Quellen sind laut Resolume-Übersicht Ableton Link, Denon StageLinQ und SMPTE [S29].
- **Abbildung (c):** **Quantisierte Bedien-Events**: Ein Event im Tick-Log trägt ein `:at`-Ziel (`(next :bar)`, `(next 4 :bars)`, `(next :section)`, `(next :phrase)`), das gegen eine **musikalische Uhr** aufgelöst wird. Weil die Auflösung im Server-Tick passiert und das Ergebnis (Ziel-Tick) im Log steht, ist das replizierbar und replayfähig. Dasselbe Konstrukt quantisiert auch `take`, Cue-GO und Preset-Recalls, also nicht nur Clips. Das ist allgemeiner als bei Resolume.
- **Priorität:** unverzichtbar.

#### 46. Legato
- **Was:** Ableton: Ein Clip in Legato Mode „takes over the play position from whatever clip was played in that track before … without ever losing the sync“ [S31].
- **Abbildung (b):** `launch :legato true`. Für generative Szenen heißt das: Die neue Szene übernimmt Phase und Zeitbasis (z. B. LFO-Phase, Loop-Position) der alten.
- **Priorität:** wertvoll.

#### 47. Autopilot / Follow Actions
- **Was:** Resolume Autopilot spielt beim Clip-Ende Next, Previous, Random, First, Last oder einen bestimmten Clip, mit Loop-Anzahl vorher [S22]. Ableton Follow Actions haben Chance A/B in Prozent, Linked (am Clipende) und Unlinked (nach fester Zeit) sowie Jump zu Slot oder Szene [S31].
- **Abbildung (b):** `states` bzw. `cues` mit `:follow`. Zufall kommt aus einem **seeded RNG im Island**, damit Replay und Standby identisch bleiben. Für Installationen im Dauerbetrieb (Kirchen, Foyers) ist das die Grundlage für unbeaufsichtigte, nicht repetitive Abläufe, zusammen mit `schedule`.
- **Priorität:** wertvoll.

#### 48. Clip Target
- **Was:** Resolume: Own Layer, Active Layer oder Free Layer, „pairs well with Piano trigger style for playing chords“ [S22].
- **Abbildung (b):** `launch :target :free` mit einem Pool von Layern (Voice Allocation).
- **Priorität:** nett.

#### 49. Dashboard
- **Was:** Resolume: Jeder Parameter, auch Toggles, Dropdowns und Farbpaletten, kann auf einen Dial. Ein Dial kann viele Parameter steuern, „Great for AV effects, or to create complex looks using a single dial“, mit In/Out-Punkten, Invert und Dial Range [S25].
- **Abbildung (a):** Das ist unser `defcontrol` mit `fit-curve`. Bestätigt das Design. Aus Resolume übernehmen: **Dial Range** (Teilbereich des Reglers pro Ziel) als Standard-Mapping-Option.
- **Priorität:** abgedeckt.

#### 50.–54. Weitere
- **Tempo-Quellen (50):** `defclock` mit Quelle Link, MIDI-Clock, StageLinQ, Tap oder LTC [S29]. (b), wertvoll.
- **Layer Transition (51):** Resolume-Übergang bei neuem Clip im Layer, 0–10 s [S23]. (a) `xfade` pro Layer.
- **Szenen-Tempo (52):** Ableton-Szenen setzen Tempo und Taktart beim Start [S30]. (b) nett.
- **Millumin-Columns (53):** „each column of the dashboard represents a moment of your show“ [S20]. (a) `cues`.
- **Smode (54):** „Cue lists seamlessly coexist with timelines“, Marker pausieren oder lösen Events aus, LTC/MTC-Zuweisung [S21]. (a) `cues` + `timeline`.

---

## 3. Top 8 für unsere Sprache

Die Syntax ist ein Vorschlag im Stil der bestehenden Expander (`cues`, `presets`, `bindings`, `defcontrol`, `defsignal`, `xfade`). Kommentare mit `;`.

### Top 1: Program/Preview-Bus mit `take`, Warmhalten und Preview Transition
**Warum:** Das ist das wichtigste Sicherheitskonzept der Live-Regie [S1][S36], und bei generativen Inhalten ist es noch wichtiger: Die PVW-Szene ist eine *laufende* Simulation, kein Standbild. Zusammen mit `:warm` löst es das Ruckelproblem (Shader-Compile, Decoder, Sim-Start) [S19][S10]. Weil `take` ein Event im Tick-Log ist, schalten alle Viewer frame-genau zum selben Tick um, auch bei unterschiedlichen Bildraten (jeder Viewer wendet den Take auf seinen ersten Frame mit t ≥ t_take an).

```lisp
(defbus main
  :program  (scene :intro)
  :preview  (scene :malerei-live)
  :warm     [:preview (next-cue show)]   ; vorwärmen: laden, kompilieren, mitsimulieren
  :on-take  :continue                    ; PVW-Island läuft live weiter (:restart möglich)
  :transition (xfade :mix 1.2s :curve :ease-in-out)
  :out      {:program [:stage] :preview [:multiview/pvw :editor]})

;; Bedienung (Ebene "Bedienung", landet im Tick-Log)
(take main)                                   ; Default-Transition
(cut main)
(take main :with (xfade :dip :via (color :black) 0.8s))
(take main :at (next :bar))                   ; quantisiert, siehe Top 5
(preview-transition main :on)                 ; Übergang auf PVW-Ausgang proben

;; Stinger: verdeckt einen harten Struktur-Swap (beide Szenen müssen nicht parallel laufen)
(take main :with (stinger "stinger/tinte.mov" :pre-roll 4f :cut-at 0.4s :duration 1.5s))
```

### Top 2: Blind Edit als Island-Fork (Preview-vor-Program für Code)
**Warum:** WATCHOUT zeigt das Muster Kopie, Follow, Apply/Discard mit Isolation der Seiteneffekte [S18][S17]. Für Live-Coding mit LLM als Mitarbeiter ist das *der* Mechanismus, um Vorschläge risikofrei zu prüfen. Unsere Islands erlauben mehr als WATCHOUT: Der Fork bekommt denselben Zustand und dieselben Eingangs-Events und zeigt die Änderung im echten aktuellen Kontext (z. B. auf Julias aktueller Zeichnung).

```lisp
(blind fork-1
  :of       (scene :malerei-live)
  :patch    "git:wip/partikel-v2"         ; oder Editor-Buffer / LLM-Vorschlag
  :state    :snapshot                     ; Start aus aktuellem Live-Zustand
  :inputs   :mirror                       ; dieselben Tick-Log-Events (Strokes, Signale)
  :follow   main/program                  ; Uhr mitlaufen (WATCHOUT "Follow")
  :effects  :sandboxed                    ; keine Actor-Messages/DMX/Control-Cues nach außen
  :render   [:editor :multiview/blind (viewer :previz)])

(apply-blind fork-1 :via (xfade :merge 2s))   ; Struktur crossfadet, gemeinsame Knoten morphen
(apply-blind fork-1 :via :hot-swap :migrate-state true)
(discard-blind fork-1)
```

### Top 3: Stage-Modell (Bühne → Flächen → Feeds → Ausgänge), Previz, Study
**Warum:** disguise trennt Stage, Feed und Output [S5][S6], Resolume Slices und Routing [S27][S28], Pixera und disguise binden Ausgänge an Namen bzw. Rollen [S13][S3]. Ohne dieses Modell bleibt „viewer pro Projektor/LED-Wand“ eine Verkabelungsfrage. Mit ihm wird die Show hardware-portabel, previsualisierbar (auch im WASM-Editor beim Kunden) und analysierbar (Projector Study [S7]).

```lisp
(defstage kirche-erfurt
  (surface  :apsis  :mesh "scan/apsis.glb" :uv :auto)
  (surface  :boden  :rect [12m 8m] :pose (pose :pos [0 0 0] :rot [-90 0 0]))
  (led-wall :links  :pixels [3840 1080] :pitch 2.6mm :pose ...)
  (projector :p1 :res [1920 1200] :lumens 20000 :throw 1.2 :pose ... :blend-with [:p2])
  (projector :p2 :res [1920 1200] :lumens 20000 :throw 1.2 :pose ...)
  (camera   :publikum :pose ...))                       ; Visualiser-Blickpunkt

(defmapping malerei->apsis :content (layer :malerei) :surface :apsis :type :uv)
(defmapping band->wand     :content (tap :clean)     :surface :links :type :feed
            :region [0 0 3840 1080])

(defoutputs kirche-erfurt
  (feed :beamer-l  :projector :p1)                       ; logische Namen = Identität
  (feed :beamer-r  :projector :p2)
  (feed :wand      :led-wall  :links)
  (aux  :julia-monitor :source main/program :device (display "tablet-mirror"))
  (aux  :stream        :source (tap :clean) :device (ndi "KOPF-CLEAN")))

(defviewer va :host "render-a" :feeds [:beamer-l :beamer-r] :fps 60)
(defviewer vb :host "render-b" :feeds [:wand] :fps 50)
(defviewer previz :mode :previz :stage kirche-erfurt :camera :publikum)

(study kirche-erfurt :metric :lux :target 300 :overlap true :export "study/erfurt.pdf")
```

### Top 4: Redundanz: Understudy, Hot Standby, Failover-Policy, Viewer-Autonomie
**Warum:** Alle drei Medienserver lösen dasselbe Problem unterschiedlich. disguise übernimmt Rolle und Feeds und schaltet die Matrix [S2][S4], Pixera setzt auf Hot Standby mit identischen Namen und Automatik nur bei Festinstallationen [S13][S14], WATCHOUT degradiert graceful (Runner laufen ohne Director) [S15]. Wir können das mit deterministischen Islands besser machen: Ein Hot-Standby-Viewer rechnet aus dem Tick-Log *denselben* Frame, und ein Viewer ohne Server läuft autonom weiter.

```lisp
(defviewer va'  :understudy-of va :mode :hot)       ; rechnet mit, rendert ins Leere/auf Monitor
(defviewer any  :understudy-of [va vb] :mode :warm) ; N+1: lädt Rolle erst bei Übernahme

(failover va
  :detect      (heartbeat 100ms :miss 3)
  :policy      (venue-case :show :manual :installation :auto)   ; Pixera-Empfehlung
  :fence       true                                  ; Ausgefallenen logisch ausschließen
  :on-takeover (send :matrix (route :in "va'" :out [:beamer-l :beamer-r]))
  :restore     :manual)                              ; kein Auto-Restore mitten in der Show

(autonomy :viewers
  :when-server-lost :continue-islands                ; deterministisch weiterrechnen
  :max 5min
  :then (:fallback :last-frame))                     ; danach Notbild/letzter Frame

(not-replicated [:audio-driver :gpu-driver])         ; explizit (Lehre aus Pixera)
```

### Top 5: Quantisierte Events auf einer musikalischen Uhr (Launch, Legato, Follow)
**Warum:** Beat Snap und Launch-Quantisierung sind der Kern von VJ-Software und Session View [S22][S31]. Bei uns wird daraus ein allgemeines Prinzip für alle Bedien-Events (Clip, `take`, GO, Preset-Recall). Weil der Ziel-Tick im Tick-Log steht, bleibt das deterministisch und replayfähig. Follow Actions mit seeded RNG ergeben generative, aber reproduzierbare Abfolgen für Installationen.

```lisp
(defclock show
  :source (first-of (link) (midi-clock "DJM-900") (stagelinq) (tap :key "T"))
  :bpm 124 :meter 4/4 :phrase 16)

(clips malerei-loops
  :clock show :quantize 1 :bar
  (lane :hintergrund :sticky true                    ; "Ignore Column Trigger"
    (clip :nebel  :mode :trigger))
  (lane :akzente
    (clip :wellen :mode :gate   :legato true)
    (clip :funken :mode :repeat :quantize 1/8)
    (clip :kreise :follow (choose 0.7 :next 0.3 :random) :after (bars 8))))

(launch :wellen)                                     ; im Log: {:at (tick 48211) ...}
(launch-scene :refrain :at (next :phrase))
(recall lichtstimmung-b :at (next 4 :bars) :over (bars 2))
```

### Top 6: Layer-Stack mit Blend-Modes, Groups, Bussen, Downstream-Layern und Taps
**Warum:** Resolume liefert das VJ-Modell (Layer = Farbschicht, Blend-Modes, Groups, A/B-Busse) [S23][S24][S26], die Mischer liefern die Upstream/Downstream-Grenze und den Clean Feed [S1], vMix die Overlays mit eigener In/Out-Transition [S33]. Zusammen ergibt das eine präzise Semantik dafür, was eine `xfade`-Region umfasst und was nicht.

```lisp
(compose buehne
  :color-space :linear :depth :f16
  (layer :himmel  (scene :himmel) :blend :normal)
  (group :malerei :blend :screen
    (layer :striche  (julia/strokes)                  :blend :normal)
    (layer :partikel (fx/particles :emit-from :striche) :blend :add :opacity 0.6))
  (bus :a [:himmel] :b [:malerei] :crossfader cf-1 :curve :s-curve)
  (tap :clean)                                        ; alles darüber = downstream
  (downstream :logo   (still "logo.png") :tie main :in (xfade :mix 0.5s))
  (downstream :hinweis (text "Notausgang ->") :when (signal :evakuierung))
  (downstream :fallback :last-frame :when (signal :render-fault)))

;; Blend-Mode ist diskret: Morph zwischen Modi = beide rendern und blenden (Regel aus Top 7)
(morph (layer :partikel) {:blend :multiply} :over 2s)
```

### Top 7: Merge-xfade und Recall-Regeln für diskrete Werte
**Warum:** vMix Merge morpht gematchte Elemente und blendet den Rest [S32], Ross Effects Dissolve slewt nur interpolierbare Werte und wendet Diskretes zuerst an, Memory-Attribute begrenzen den Recall-Scope [S38][S37]. Damit wird unser Prinzip „Werte morphen, Struktur crossfadet“ zu einer einzigen, präzise definierten Operation, und GPU-Last entsteht nur für den tatsächlich strukturell verschiedenen Teil.

```lisp
;; Typ-Ebene: jede getypte Größe ist Lerp oder Discrete
(deftype BlendMode :discrete :snap :crossfade)       ; lokal doppelt rendern
(deftype ClipRef   :discrete :snap :at-start)        ; Ross-Default: zuerst umschalten
(deftype Color     :lerp     :space :oklab)

;; Szenenwechsel: gleiche Identität morphen, Rest crossfaden
(take main :with (xfade :merge 1.5s
                   :match :by-id                      ; stabile Node-IDs aus Graph/Text
                   :unmatched (xfade :mix)))

;; Preset-Recall mit Scope (Memory-Attribute) und Dauer aus dem Ziel (Effects Dissolve)
(defpreset abendrot :scope [:himmel/* :partikel/farbe] :over 4s
  {:himmel/sonne 0.2 :himmel/farbe (oklab 0.6 0.15 0.08) :partikel/farbe ...})
(recall abendrot)                                     ; nutzt :over 4s des Ziels
(recall abendrot :scope [:himmel/*] :discrete :at-end)
```

### Top 8: Tally als abfragbarer On-Air-Status
**Warum:** Tally (rot = live, grün = preview) [S1], Lifecycle-Trigger [S34] und Autoplay nach Mischeraktivität [S41] beruhen alle auf demselben Wissen: Was ist gerade wo sichtbar? Bei uns steuert das zusätzlich das **GPU-Budget** (nur sichtbare oder vorgewärmte Szenen rechnen voll), gibt den **Performern Feedback** (Julias Tablet) und speist den Multiviewer.

```lisp
(tally (scene :malerei-live))       ;=> #{:program} | #{:preview} | #{:warm} | #{:idle} | #{:aux :stream}

(defsignal julia-on-air (contains? (tally (layer :striche)) :program))

(scene :partikel-sturm
  :budget   {:program :full  :preview (res 0.5)  :warm :simulate-only  :idle :sleep}
  :on-enter (fn [] (launch :donner :at (next :bar)))  ; vMix OnTransitionIn
  :on-exit  (fn [] (release :donner)))

(bindings
  (tablet/led   :rot  julia-on-air)
  (tablet/frame :gruen (contains? (tally (layer :striche)) :preview)))

(clip :intro-film :autoplay :on-program)               ; TriCaster-Autoplay

(defviewer regie :mode :multiview
  :tiles [main/program main/preview fork-1 (tap :clean) (camera :saal)]
  :tally-borders true)
```

### Knapp dahinter (nicht in den Top 8, aber bald nötig)
- **Sections mit „Hold ist nicht Pause“** (disguise Play-to-end-of-section [S9]): verlangt zwei Uhren (Timeline-Zeit und Welt-Tick). Lässt sich als Erweiterung von `timeline` sofort umsetzen und ist für Theater unverzichtbar.
- **Macros aus dem Tick-Log** [S1][S39]: Bedien-Sequenz aufnehmen und als `cue` speichern, mit `:await :transition-done` statt fester Pausen.
- **Sockpuppet-Export** [S11]: `defcontrol`-Mengen als Lichtpult-Personality.
- **Slots/Indirections** [S12]: persistente Content-Slots für Logo-Tausch und Zweitbesetzung.
- **Instant Replay der Entstehung** [S35]: Re-Simulation der Strokes aus dem Tick-Log als Show-Moment beim Projection Painting.

---

## 4. Quellen

- [S1] Blackmagic Design, ATEM Switchers Manual (EN, PDF): https://www.canford.co.uk/ProductResources/resources/B/Blackmagic/Blackmagic_Design_ATEM_Switchers_Manual%20-%20English.pdf
- [S2] disguise, Failover (Understudies): https://help.disguise.one/designer/networking/failover
- [S3] disguise, Alternate Feed Scenes: https://help.disguise.one/designer/feed-outputs/alternate-feed-scenes
- [S4] disguise, RenderStream Failover: https://help.disguise.one/workflows/renderstream/renderstream-failover
- [S5] disguise, GUI overview (Stage/Feed/Output): https://legacy-help.disguise.one/en/Content/Fundamentals/Designer/GUI-overview.html
- [S6] disguise, Feed Mapping: https://legacy-help.disguise.one/en/Content/Sequencing/Content-Mapping/Mapping-Types/Feed-mapping.html
- [S7] disguise, Projector studies: https://legacy-help.disguise.one/en/Content/Stage-Setup/Projector-studies.htm
- [S8] disguise, Transports overview: https://legacy-help.disguise.one/en/Content/Configuring/Transports/Transports-overview.html
- [S9] disguise, Transport controls: https://legacy-help.disguise.one/en/Content/Sequencing/Timeline/Transport-controls.html
- [S10] disguise, Triggering cues with Timecode: https://legacy-help.disguise.one/en/Content/Configuring/Transports/Timecode/Triggering-playback-with-Timecode.html
- [S11] disguise, Sockpuppet overview: https://download.disguise.one/workflows/sockpuppet/sockpuppet-overview
- [S12] disguise, Indirections: https://legacy-help.disguise.one/en/Content/Configuring/Indirections.htm
- [S13] PIXERA, Client Backup: https://pixera.helpjuice.com/client-backup
- [S14] PIXERA, Manager Backup: https://pixera.helpjuice.com/manager-backup
- [S15] Dataton, WATCHOUT 7 Architecture: https://docs.dataton.com/watchout-7/.architecture.html
- [S16] Dataton, Variables and Variable Cues: https://docs.dataton.com/watchout-7-new/watchout/timeline-and-cues/variables-and-variable-cues.html
- [S17] Dataton, Control Cues: https://docs.dataton.com/watchout-7-new/watchout/timeline-and-cues/control-cues.html
- [S18] Dataton, Blind Edit Mode: https://docs.dataton.com/guide/watchout/timeline-and-cues/blind-edit-mode.html
- [S19] Green Hippo, Hippotizer V4 Transport Controls: https://www.manula.com/manuals/green-hippo/hippotizer-v4/4.8.4/en/topic/transport-controls
- [S20] Millumin, Dashboard: https://help.millumin.com/v4/playback/dashboard/
- [S21] Smode, Animations (Timelines, Cue Lists): https://www.smode.io/en/feature/animations
- [S22] Resolume, Clips: https://resolume.com/support/en/clips
- [S23] Resolume, Layers: https://resolume.com/support/en/layers
- [S24] Resolume, Composition: https://resolume.com/support/en/composition
- [S25] Resolume, Dashboard: https://resolume.com/support/en/dashboard
- [S26] Resolume, Basic Vocabulary: https://resolume.com/support/en/vocabulary
- [S27] Resolume, Input Selection (Advanced Output): https://resolume.com/article/50
- [S28] Resolume, Slice Routing: https://resolume.com/support/en/slice-routing
- [S29] Resolume, Transport (Übersicht: Ableton Link, Denon StageLinQ, SMPTE): https://resolume.com/support/en/transport
- [S30] Ableton Live 12 Manual, Session View: https://www.ableton.com/en/live-manual/12/session-view/
- [S31] Ableton Live 12 Manual, Launching Clips: https://www.ableton.com/en/live-manual/12/launching-clips/
- [S32] vMix Help 29, Merge Effect: https://1.vmix.com/help29/MergeEffect.html
- [S33] vMix Help 29, Overlay: https://1.vmix.com/help29/Overlay.html
- [S34] vMix Help 29, Triggers: https://1.vmix.com/help29/Triggers.html
- [S35] vMix Help 24, Instant Replay: https://www.vmix.com/help24/InstantReplay1.html
- [S36] OBS Studio Wiki, Overview: https://github.com/obsproject/obs-studio/wiki/obs-studio-overview
- [S37] Ross Video, Memory Attributes (Carbonite): https://help.rossvideo.com/carbonite-01/Tasks/Setup/Memories/DB-Attributes.html
- [S38] Ross Video, Effects Dissolve (Acuity): https://help.rossvideo.com/acuity/Topics/Operation/Memories/EffDiss.html
- [S39] Ross Video, Features (MiniME, CustomControls, Memories): https://help.rossvideo.com/ultra/Topics/Features/Features.html
- [S40] Ross Video, ME Re-Entry (Acuity): https://help.rossvideo.com/acuity/Topics/Operation/Panel/Basics/Re-entry.html
- [S41] NewTek TriCaster 8000 User Manual, Buffers (S. 35): https://www.manualsdir.com/manuals/782231/newtek-tricaster-8000.html?page=35
- [S42] NewTek TriCaster 8000 User Manual, Hotspots (S. 304–305): https://www.manualsdir.com/manuals/782231/newtek-tricaster-8000.html?page=304 und https://www.manualsdir.com/manuals/782231/newtek-tricaster-8000.html?page=305
- [S43] Derivative, TouchDesigner Perform Mode: https://docs.derivative.ca/Perform_Mode
- [S44] Derivative, TouchDesigner Engine COMP: https://docs.derivative.ca/Engine_COMP
