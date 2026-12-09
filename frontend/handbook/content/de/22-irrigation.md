---
slug: irrigation
title: Bewässerung
part: greenspaces
summary: Was der Aufgabenbereich Bewässerung den Bäumen hinzufügt, vom Bewässerungszustand in Liste, Karte und Detailseite bis zu Gruppen und Gießtouren, und wie Bäume in eine Gruppe kommen.
routes: []
module: irrigation
---

Der Aufgabenbereich **Bewässerung** steht für Gießstatus, Gruppen und Gießtouren. Er baut
auf dem Bestand [Bäume](./trees.md) auf und ergänzt dessen Bäume um alles, was mit ihrer
Bewässerung zu tun hat: den Bewässerungszustand und die letzte Bewässerung jedes Baums, die
[Bewässerungsgruppen](./treecluster.md), die Gießtouren in den
[Einsatzplänen](./watering-plans.md), die [Auswertung](./evaluations.md) und auf dem
[Dashboard](./dashboard.md) die trockenen Gruppen sowie den Gießwagen in der Stadt der
Einrichtung.

Der Aufgabenbereich steht einem Mandanten erst zur Verfügung, wenn der Betreiber der
Instanz ihn für ihn [freigegeben](./admin-tenants.md#module-freigeben-und-sperren) hat. Der
Mandant schaltet ihn danach auf der Seite
[Aufgabenbereiche](./settings-areas.md#aufgabenbereiche-ein-und-ausschalten) ein, seine
Unterorganisationen folgen ihm. Damit ist auch der Bestand Bäume eingeschaltet, und die
Anwendung hält ihn an, solange die Bewässerung läuft. Schaltest du die Bewässerung aus,
bleiben die Bäume mit allen Stammdaten, ihrem Standort und ihren Sensoren erhalten. Sie
tragen dann aber keinen Bewässerungszustand mehr, und Gruppen, Gießtouren und Auswertung
sind nicht mehr erreichbar. Die Daten der Bewässerung bleiben dabei unberührt und stehen
wieder zur Verfügung, sobald du sie erneut einschaltest.

## Was die Bewässerung den Bäumen hinzufügt

In der [Baumliste](./trees.md#die-baumliste-und-ihre-filter) trägt jede Zeile hinter der
Baumart den Bewässerungszustand des Baums; unter Sensor und Pflanzjahr nennt sie seine
Bewässerungsgruppe und das Datum der letzten Bewässerung, bei einem nie gegossenen Baum
**noch nie gegossen**. Dazu kommen zwei Filter. **Status** schränkt die
Liste auf einen oder mehrere der fünf Zustände ein. **Gruppe** bietet die einzelnen
Bewässerungsgruppen zur Auswahl und außerdem **Mit Gruppe** und **Ohne Gruppe** für die
bloße Zugehörigkeit, gleich zu welcher Gruppe; bei vielen Gruppen hilft das Suchfeld im
Filter. Das Sortiermenü ordnet zusätzlich nach Bewässerungszustand, letzter Bewässerung
und Bewässerungsgruppe. Die Sortierung nach Bewässerungszustand richtet sich nach der
Dringlichkeit, sodass der schlechteste Zustand zuerst erscheint; Bäume mit unbekanntem
Zustand stehen in beiden Richtungen am Ende.

Auf der [Detailseite](./trees.md#die-detailseite-lesen) eines Baums steht der
Bewässerungszustand als Badge im Kopf. Unter dem Standort folgen die Kennzahlen
**Bewässerungszustand** und **Letzte Bewässerung**. Letztere aktualisiert sich erst, sobald
ein Einsatzplan mit diesem Baum als **Beendet** markiert wird, nicht schon während der
Fahrt. Darunter steht die **Bewässerungsgruppe** des Baums mit ihrem Zustand, ihrer
Baumzahl und ihrer Region; ein Klick führt zum Dashboard der Gruppe. Weicht der Zustand des
Baums vom Zustand der Gruppe ab, weist ein Hinweis darauf hin, dass der Gruppenzustand ein
Mehrheitswert ist. Ist der Baum keiner Gruppe zugeordnet, erklärt die Anwendung an
derselben Stelle, dass ohne Gruppe die Bodenart fehlt und sich der Bewässerungszustand
deshalb nicht aus Feuchtemesswerten berechnen lässt.

Auf der [Karte](./map.md) färbt die Bewässerung die Bäume nach ihrem Zustand, und die
Legende erhält den Abschnitt **Bewässerungsstatus**. Aus der Ferne fasst die Karte die
Bäume zu Gruppensymbolen zusammen, und jede Gruppe erscheint als eingefärbte Umrandung um
ihre Bäume. Diese Umrandungen liegen auch unter den kleinen Karten, die Bäume zeigen, etwa
im Abschnitt **Standort** der Detailseite und beim Setzen oder Verschieben eines Baums. Über
der Karte stehen die Suche nach einer Gruppe, der Filter nach dem Zustand mit den
Schnellwahlen **Sehr trocken** und **Leicht trocken** sowie **Gruppe anlegen**.

Auch die Sensorseiten nennen die Gruppe. In der [Sensorliste](./sensors.md#die-gerateliste-lesen)
steht sie in der Zeile eines Sensors, dessen Baum zu einer Gruppe gehört, und der Filter
**Gruppe** zeigt nur die Sensoren an den Bäumen der gewählten Gruppen. Auf der
[Detailseite eines Sensors](./sensor-readings.md#einsatzort-und-messprofil) steht die Gruppe
beim Baum, an dem er sitzt, und wählst du beim Aktivieren oder Umhängen eines Sensors einen
Baum aus, nennt die Auswahl zu jedem Baum seine Gruppe.

## Bäume einer Gruppe zuordnen

Welche Bäume zu einer Bewässerungsgruppe gehören, legst du immer an der Gruppe fest, nicht
am einzelnen Baum: beim Anlegen oder Bearbeiten der Gruppe auf der Karte, indem du die Bäume
anklickst. Das Formular eines Baums hat deshalb kein Feld für die Gruppe. Den Ablauf
beschreibt [Bäume zuordnen](./treecluster.md#baume-zuordnen).

Ein Baum, der zu einer Gruppe gehört, wechselt nicht allein in eine andere Organisation. Die
Anwendung lehnt das Verschieben ab und sagt, dass der Baum erst aus seiner Gruppe entfernt
werden muss. Verschiebst du dagegen die Gruppe, ziehen ihre Bäume mit.

## Gießtouren abschließen

Wird ein Einsatzplan als **Beendet** markiert, wechseln seine Gruppen und alle ihre Bäume auf
**Soeben bewässert**, und bei jedem dieser Bäume aktualisiert sich die letzte Bewässerung.
Wie lange der Zustand anhält, legt der Wert **Frisch gegossen gilt für** auf der Seite
[Aufgabenbereiche](./settings-areas.md#werte) fest. Wie der Zustand eines Baums und einer
Gruppe sonst zustande kommt, erklärt
[Bewässerungsstatus und wie er zustande kommt](./treecluster.md#bewasserungsstatus-und-wie-er-zustande-kommt).

## Rechte

Die Berechtigung `tree_cluster` regelt, wer Bewässerungsgruppen ansehen, anlegen,
bearbeiten und löschen darf. Wer Bäume sehen und bearbeiten darf, regelt dagegen die
Berechtigung `tree` des Bestands, siehe
[Mitarbeitende und Rollen](./settings-team.md#der-berechtigungskatalog).
