---
title: Umleitung
original: "4ceb5a4b"
---

Die Eingabe oder Ausgabe eines Programms mit einer Datei verbinden, statt mit der
Tastatur oder dem Bildschirm.

Die Shell macht das, bevor sie das Programm startet, und es merkt nichts davon:

- `< datei` liest die Eingabe aus einer Datei.
- `> datei` schreibt die Ausgabe in eine Datei und ersetzt, was darin war.
- `>> datei` hängt die Ausgabe an eine Datei an.
- `2> datei` macht dasselbe wie `>`, aber mit Fehlermeldungen.

Das klappt mit allen Programmen, weil jedes dieselben
[Standardkanäle](concept:standard-streams) benutzt.
