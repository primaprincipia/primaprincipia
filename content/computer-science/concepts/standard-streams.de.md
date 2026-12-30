---
title: Standardkanäle
original: "dbe5a829"
---

Die drei Verbindungen, mit denen jedes Programm startet: Von der Standardeingabe
liest es, in die Standardausgabe gehen seine Ergebnisse, und in die
Standardfehlerausgabe seine Fehlermeldungen.

Normalerweise ist die erste deine Tastatur, und die anderen beiden sind dein
Bildschirm. Das Programm muss das nicht wissen, denn die Shell kann sie auch mit
etwas anderem verbinden, zum Beispiel mit einer Datei oder einer
[Pipe](concept:pipe).

Jeder Kanal hat eine Nummer: 0 für die Standardeingabe, 1 für die Standardausgabe
und 2 für die Standardfehlerausgabe.
