---
slug: trees
title: Bäume
part: greenspaces
summary: Bäume erfassen und verwalten, die Baumliste mit Suche, Filtern und Sortierung, die Detailseite eines Baums und Bäume aus dem Baumkataster, auch ohne den Aufgabenbereich Bewässerung.
routes: ['/trees', '/trees/$treeId', '/map/trees/new']
module: trees
---

Der Bestand **Bäume** führt die Bäume einer Organisation mit Baumnummer, Baumart,
Pflanzjahr und Standort. Er steht einem Mandanten erst zur Verfügung, wenn der Betreiber
der Instanz ihn für ihn [freigegeben](./admin-tenants.md#module-freigeben-und-sperren) hat.
Ob der Mandant ihn nutzt, legt er auf der Seite
[Aufgabenbereiche](./settings-areas.md#aufgabenbereiche-ein-und-ausschalten) fest. Dort
lässt sich der Bestand allein einschalten, und er ist auf jeden Fall eingeschaltet, solange
die [Bewässerung](./irrigation.md) läuft, denn sie baut auf ihm auf. Sobald der Bestand
eingeschaltet ist, erscheinen der Eintrag **Bäume** unter **Grünflächen** in der
Seitennavigation und die Bäume auf der [Karte](./map.md).

Der Bestand zeigt nur, was zu einem Baum selbst gehört. Bewässerungszustand, letzte
Bewässerung, Bewässerungsgruppen und Gießtouren liefert der Aufgabenbereich Bewässerung.
Ist er ausgeschaltet, trägt kein Baum einen Bewässerungszustand, weder in der Liste noch
auf der Karte oder der Detailseite, und Filter und Sortierungen danach fehlen. Was mit
eingeschalteter Bewässerung dazukommt, beschreibt das Kapitel
[Bewässerung](./irrigation.md#was-die-bewasserung-den-baumen-hinzufugt).

## Die Baumliste und ihre Filter

Die Seite **Bäume** zeigt jeden Baum mit seiner Baumnummer und seiner Art. Darunter stehen
der verknüpfte Sensor, und fehlt er, sagt die Zeile **kein Sensor**, statt die Angabe
einfach wegzulassen, sowie das Pflanzjahr. Ein Klick auf einen Eintrag führt zur
Detailseite. Über das Suchfeld durchsuchst du die Liste nach Baumnummer und Art, ohne
Rücksicht auf Groß- und Kleinschreibung; die Suche greift erst kurz nach dem letzten
Tastendruck, und der gefundene Teil des Textes erscheint in den Ergebnissen hervorgehoben.

Unter dem Suchfeld stehen die Filter **Sensor** mit den Optionen **Mit Sensor** und
**Ohne Sensor** sowie **Pflanzjahr**. Beide wirken sofort, ohne dass eine Bestätigung nötig
wäre. Wird die Auswahl lang, wie beim Pflanzjahr, bringt der Filter ein eigenes Suchfeld
mit, über das du die Liste einengst, statt sie durchzublättern. Jede gesetzte Auswahl
erscheint darunter als entfernbarer Chip, daneben ein Link, der alle Filter auf einmal
zurücksetzt, sowie die Anzahl der gefundenen Bäume. Mit eingeschalteter Bewässerung
kommen die Filter **Status** und **Gruppe** hinzu, und jede Zeile trägt den
Bewässerungszustand des Baums, seine Bewässerungsgruppe oder **keine Gruppe** sowie das
Datum der letzten Bewässerung. Bei einem schmalen Fenster entfällt das Datum, damit die
Zeile nicht umbricht.

Über das Sortiermenü ordnest du die Liste nach Baumnummer, Art oder Pflanzjahr, jeweils
auf- oder absteigend. Bei der Baumnummer werden die Ziffern als Zahl verglichen, 9 steht
also vor 1005; Nummern mit einem Buchstaben davor bilden dahinter eigene Blöcke, in denen
wieder numerisch sortiert wird. Suchbegriff, Filter, Sortierung und die aktuelle Seite
stehen in der Adresszeile: Eine gefilterte Ansicht lässt sich damit als Link weitergeben,
und der Zurück-Button des Browsers macht eine Filteränderung rückgängig.

Findet sich zu den aktuellen Filtern kein Baum, bietet die Anwendung an, sie
zurückzusetzen; ist überhaupt noch kein Baum erfasst, weist sie stattdessen darauf hin.
Wer einen neuen Baum anlegen darf, findet oben die Schaltfläche **Neuen Baum erstellen**;
sie führt zur Erfassung [auf der Karte](./map.md#baume-und-gruppen-direkt-auf-der-karte-erfassen),
denn ein Baum braucht immer einen Standort.

![Die Baumliste mit Suchbegriff, zwei aktiven Filtern und dem Bewässerungszustand in jeder Zeile](../images/tree-list.png)

## Die Detailseite lesen

Der Kopf der Detailseite zeigt die Baumnummer, die Baumart und, sofern hinterlegt, die
Kurzbeschreibung. Die Karte im Abschnitt **Standort** zeigt den Baum an seiner Position,
mit einem Link **Auf der Karte anzeigen**, der direkt dorthin führt.

Der Abschnitt **Sensor** zeigt bei einem ausgestatteten Baum den Verbindungszustand,
Signalstärke, Batteriestand und den Zeitpunkt der letzten Übertragung; ein Klick darauf
öffnet den Sensor. Ist kein Sensor verbaut, sagt die Anwendung das an derselben Stelle.
Zugeordnet wird ein Sensor nicht am Baum, sondern beim Einbau über den
[Aktivierungsassistenten](./sensor-installation.md#sensor-aktivieren) oder später auf der
[Detailseite des Sensors](./sensor-readings.md#sensor-deaktivieren-und-neu-verknupfen). Die
**Stammdaten** darunter fassen Baumart, Baumnummer, Pflanzjahr, den Ursprung der Daten,
die Koordinaten und den Zeitpunkt der letzten Aktualisierung zusammen.

Mit eingeschalteter Bewässerung trägt der Kopf zusätzlich den Bewässerungszustand, und
unter dem Standort folgen die Kennzahlen zur Bewässerung und die Bewässerungsgruppe des
Baums, siehe [Bewässerung](./irrigation.md#was-die-bewasserung-den-baumen-hinzufugt).

![Die Detailseite eines Baums mit verknüpftem Sensor und den Angaben der Bewässerung](../images/tree-detail.png)

## Geplante Bäume

Ein Pflanzjahr darf in der Zukunft liegen. Damit lässt sich eine Pflanzung erfassen,
bevor der Baum tatsächlich im Boden steht. Solange dieses Jahr nicht erreicht ist,
kennzeichnen die Stammdaten den Baum als **Noch nicht gepflanzt** und erklären darunter,
was daraus folgt.

Einem solchen Baum lässt sich kein Sensor zuordnen, denn es gibt noch keine Wurzeln, um
die herum sich Bodenfeuchte messen ließe. Der Aktivierungsassistent und die Detailseite
eines Sensors weisen ihn als Ziel ab, solange das Pflanzjahr in der Zukunft liegt. Mit
eingeschalteter Bewässerung steht er aus demselben Grund auf **Unbekannt**, unabhängig
davon, welche Messwerte eintreffen.

Sobald das Pflanzjahr erreicht ist, verschwindet die Kennzeichnung von selbst, und der
Baum verhält sich wie jeder andere. Willst du ihm schon vorher einen Sensor geben, korrigiere
zuerst das Pflanzjahr.

> [!NOTE]
> Auch der umgekehrte Weg ist gesperrt: Trägt ein Baum bereits einen Sensor, lässt sich
> sein Pflanzjahr nicht nachträglich in die Zukunft setzen. Hebe in diesem Fall zuerst auf
> der Detailseite des Sensors die Baumverknüpfung auf. Danach nimmt die Anwendung das neue
> Pflanzjahr an.

## Baum erfassen und bearbeiten

Sowohl das Anlegen als auch das Bearbeiten eines Baums laufen über die Karte, weil ein
Standort dazu gehört: den Ablauf beschreibt das
[Kartenkapitel](./map.md#baume-und-gruppen-direkt-auf-der-karte-erfassen). Von der
Detailseite eines Baums aus gelangst du über **Baum bearbeiten** direkt dorthin, mit
bereits ausgefüllten Werten und dem Marker an der bisherigen Position; wie beim Anlegen
lässt er sich weiterhin verschieben, um den Standort anzupassen. Das Formular enthält
Baumnummer, Baumart, Pflanzjahr und eine Kurzbeschreibung. Einen Sensor enthält es nicht,
er bleibt beim Bearbeiten unverändert zugeordnet. Auch eine Bewässerungsgruppe wählst du
hier nicht: Welche Bäume zu einer Gruppe gehören, legst du an der Gruppe fest, siehe
[Bäume zuordnen](./treecluster.md#baume-zuordnen). Über **Baum löschen** entfernst du den
Baum endgültig; die Anwendung fragt vor dem Löschen noch einmal nach, weil sich die Aktion
nicht rückgängig machen lässt.

![Das Formular zum Bearbeiten eines Baums mit Baumnummer, Baumart, Pflanzjahr und Kurzbeschreibung](../images/tree-form.png)

Neben **Baum bearbeiten** öffnet der Pfeil das Menü **Weitere Aktionen** mit dem Eintrag
**In andere Organisation verschieben**, sofern du Bäume in mindestens einer weiteren
Organisation bearbeiten darfst. Im Dialog wählst du die Zielorganisation; ein verknüpfter
Sensor zieht mit dem Baum um. Gehört der Baum zu einer Bewässerungsgruppe, lehnt die
Anwendung das Verschieben ab und nennt den Grund, denn ein Baum verlässt seine Gruppe nicht
allein. Nimm ihn in diesem Fall zuerst aus der Gruppe heraus oder verschiebe die ganze
Gruppe, siehe [Bewässerungsgruppen](./treecluster.md#das-gruppendashboard-lesen).

## Bäume auf der Karte

Die Karte zeigt die Bäume als Symbole, sobald du nah genug herangezoomt hast; aus der
Ferne bleiben einzelne Bäume ausgeblendet, damit die Karte übersichtlich bleibt. Ohne
Bewässerung sind alle Symbole gleich gefärbt, und die Legende hat keinen Abschnitt für
Bäume. Mit eingeschalteter Bewässerung färbt die Karte sie nach ihrem Zustand und fasst
sie aus der Ferne zu Gruppensymbolen zusammen, siehe
[Die Karte lesen](./map.md#die-karte-lesen). Ein Klick auf einen Baum führt zu seiner
Detailseite.

## Bäume aus dem Baumkataster

Manche Bäume stammen nicht aus einer manuellen Erfassung, sondern wurden aus dem
kommunalen Baumkataster übernommen. Auf der Detailseite erkennst du das am Feld
**Ursprung der Daten** in den Stammdaten: Bei einem manuell erfassten Baum steht dort
**Manuell erstellt**, bei einem übernommenen Baum die Kennung des liefernden Systems.

> [!NOTE]
> Bei einem Baum aus dem Kataster fehlen im Bearbeitungsformular die Felder für
> Baumnummer, Baumart und Pflanzjahr vollständig, der Marker lässt sich nicht mehr
> verschieben und es gibt keine Schaltfläche zum Löschen. Diese Angaben pflegt das
> Katastersystem, nicht Green Ecolution. Bearbeiten lässt sich bei einem solchen Baum nur
> die Kurzbeschreibung. Einen Sensor ordnest du ihm wie jedem anderen Baum über die
> Sensorseiten zu, und in eine Bewässerungsgruppe nimmst du ihn wie jeden anderen Baum an
> der Gruppe auf.

## Rechte

Die Berechtigung `tree` regelt, wer Bäume ansehen, anlegen, bearbeiten und löschen darf.
Sie wirkt nur in Organisationen, in denen der Bestand eingeschaltet ist, siehe
[Mitarbeitende und Rollen](./settings-team.md#der-berechtigungskatalog).
