---
section: using
order: 1
---

# Types d’items, propriétés et items

Omnia sert à cataloguer n’importe quelle collection : livres, disques, figurines, jeux de société, ou tout ce que vous
collectionnez. Il ne sait pas d’avance ce que vous collectionnez : vous commencez donc par le décrire, avec des types
d’items et leurs propriétés.

Chaque utilisateur ajoute ensuite ses items, les choses qu’il possède, à sa collection.

## Types d’items

Un **type d’item** est une sorte de chose que vous collectionnez, comme les livres ou les disques. Il a un nom au
singulier et au pluriel, pour qu’Omnia puisse écrire « 1 livre » et « 3 livres ». Il connaît aussi le genre du nom en
français, pour écrire « Nouveau livre », mais « Nouvelle figurine ».

Chaque type d’item a aussi un **slug** : un nom court en lettres minuscules, chiffres et traits d’union, comme
`bandes-dessinees`. Il identifie le type dans les adresses et ne change pas quand on renomme le type.

## Propriétés

Les **propriétés** d’un type d’item sont les champs qui décrivent un item de ce type. Des livres peuvent avoir un
auteur, un nombre de pages et le fait d’avoir été lus; des disques, un artiste et une vitesse. Chaque propriété a un
libellé, un slug et un type (texte, texte long, nombre ou oui/non), et peut être obligatoire.

Définir les propriétés une seule fois, sur le type, garde les items de ce type cohérents : chaque livre a les mêmes
champs, dans le même ordre.

Le type choisit aussi les propriétés qui forment l’**en-tête** de ses items, leur titre et leur sous-titre, comme le
titre d’un livre, avec son auteur en dessous. L’en-tête nomme chaque item, en haut de sa fiche et dans les listes. La
**disposition de sa carte** choisit les autres propriétés qu’affiche la carte d’un item sous l’en-tête, et leur
emplacement, comme l’éditeur et le résumé d’un livre.

## Items et collections

Un **item** est une chose que vous possédez, comme un livre en particulier, avec des valeurs pour les propriétés de son
type : son titre, son auteur, le fait de l’avoir lu ou non. Les propriétés obligatoires ont toujours une valeur; les
autres peuvent rester vides. Votre **collection**, c’est l’ensemble de vos items, et les autres utilisateurs ne la
voient pas. Vous ajoutez, modifiez et supprimez vos items sous **Ma collection**, comme l’explique
[Gérer sa collection](my-collection.md).

## Qui définit quoi

Les administrateurs créent les types d’items et leurs propriétés sous **Types d’items**, dans l’en-tête de l’application
(sur un téléphone, sous son bouton de menu, à gauche); leur page d’aide **Gérer les types d’items** explique comment. Le
compte créé à la configuration d’Omnia est un administrateur qui a toutes les permissions : il gère les types d’items et
les paramètres, et consulte le journal d’activité.
