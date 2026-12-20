---
section: using
order: 3
---

# Types d’items, propriétés et items

Omnia sert à cataloguer n’importe quelle collection : livres, vinyles, figurines, jeux de société, ou tout ce que vous
collectionnez. Il ne sait pas d’avance ce que vous collectionnez : vous commencez donc par le décrire. Trois notions
rendent cela possible.

## Types d’items

Un **type d’item** est une sorte de chose que vous collectionnez, comme les livres ou les vinyles. Il a un nom au
singulier et au pluriel, pour qu’Omnia puisse écrire « 1 livre » et « 3 livres ». Il connaît aussi le genre du nom en
français, pour écrire « Nouveau livre », mais « Nouvelle figurine ».

Chaque type d’item a aussi un **slug** : un nom court en lettres minuscules, chiffres et traits d’union, comme
`bandes-dessinees`. Il identifie le type dans les adresses et ne change pas quand on renomme le type.

## Propriétés

Les **propriétés** d’un type d’item sont les champs qu’a chaque item de ce type. Des livres peuvent avoir un auteur, un
nombre de pages et le fait d’avoir été lus; des vinyles, un artiste et une vitesse. Chaque propriété a un libellé, un
slug et une sorte (texte, texte long, nombre ou oui/non), et peut être obligatoire.

Définir les propriétés une seule fois, sur le type, garde tous les items de ce type cohérents : tous vos livres ont
les mêmes champs, dans le même ordre.

## Items et collections

Un **item** est une chose que vous possédez, comme un livre en particulier, avec une valeur pour chaque propriété de
son type. Votre **collection**, c’est l’ensemble de vos items.

## Qui définit quoi

Seuls les administrateurs définissent les types d’items et leurs propriétés, depuis **Types d’items** dans l’en-tête;
leur aide explique comment.
