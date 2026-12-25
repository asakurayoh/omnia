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
libellé, un slug et un type (texte, texte long, nombre, oui/non, date, lien, galerie, entité ou item), et peut être
obligatoire. Certaines peuvent aussi dépendre les unes des autres, comme un livre qui doit avoir un titre ou une série.

Définir les propriétés une seule fois, sur le type, garde les items de ce type cohérents : chaque livre a les mêmes
champs, dans le même ordre.

Une propriété dont plusieurs types ont besoin, comme l’année des livres, des disques et des films, peut être
**partagée** : vous la définissez une seule fois, et chacun de ces types l’utilise. Changer son libellé ou ses limites
la change alors partout. Chaque type décide quand même si elle est obligatoire et où elle s’affiche.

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

### Lier des items entre eux

Un item peut mener à d’autres items de votre collection, comme un livre à sa suite ou un film au livre dont il est tiré.
Il faut pour cela une propriété de type **Item**, qu’un administrateur ajoute au type d’item. Le lien peut s’afficher
sur un seul des deux items, ou sur les deux : « Le Messie de Dune » est la suite de « Dune », et « Dune » est suivi du
« Messie de Dune ».

## Types d’entités et entités

Un **type d’entité** décrit ce à quoi vos items se rapportent, plutôt que ce que vous possédez : des personnes, des
entreprises ou des lieux, comme des auteurs ou des éditeurs. Une **entité** est l’un d’eux, comme Frank Herbert.

Un type d’entité fonctionne comme un type d’item : il a des noms, un genre en français, un slug, des propriétés, et un
en-tête qui forme le titre et le sous-titre de ses entités, comme le nom d’un auteur, avec sa nationalité en dessous. Sa
disposition est plus simple : une seule liste des propriétés qu’affiche la carte d’une entité sous l’en-tête, comme une
année de naissance, puis une biographie.

Contrairement aux items, les entités sont partagées : un seul Frank Herbert sert à tout le monde. Tous les utilisateurs
en ajoutent et les modifient, et seuls les administrateurs les suppriment ou les fusionnent, comme l’explique [Ajouter
et modifier des entités](entities.md).

### Lier des items à des entités

Une propriété d’un type d’item peut contenir un texte ou mener à des entités. Un auteur saisi comme texte est retapé
pour chaque livre, avec sa propre orthographe. Avec une entité, tout le monde choisit le même Frank Herbert, et le
renommer change son nom sur tous les livres. Le texte convient à ce que les items ne partagent pas, comme une référence.

Les entités peuvent mener à d’autres entités de la même façon, comme un éditeur à son pays.

## Qui définit quoi

Les administrateurs créent les types d’items et les types d’entités, avec leurs propriétés, sous **Types d’items** et
**Types d’entités**, dans l’en-tête de l’application (sur un téléphone ou une tablette, sous son bouton de menu, à
droite); leurs pages d’aide **Gérer les types d’items** et **Gérer les types d’entités** expliquent comment. Le compte
créé à la configuration d’Omnia est un administrateur qui a toutes les permissions : il gère les types d’items, les
types d’entités et les paramètres, et consulte le journal d’activité.
