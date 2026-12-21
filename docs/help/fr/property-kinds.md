---
section: administration
order: 3
permission: manage item types, manage entity types
---

# Types de propriétés

Chaque propriété d’un type d’item ou d’un type d’entité a un type, choisi dans **Type** quand on l’ajoute ou la
modifie.

| Type | Ce qu’il contient | Exemple | Titre et sous-titre |
| --- | --- | --- | --- |
| **Texte** | Une courte ligne | Un auteur, un éditeur, une référence | Oui |
| **Texte long** | Des paragraphes | Une description, des notes | Non, trop long |
| **Nombre** | Un nombre entier | Un nombre de pages, une année | Oui |
| **Oui/Non** | Un choix entre oui et non | Lu, autographié, complet | Non |

**Titre et sous-titre** indique si la propriété peut faire partie du titre ou du sous-titre d’un item ou
d’une entité, dans l’**En-tête** de son type.

## Autres champs d’une propriété

| Champ | Ce qu’il fait |
| --- | --- |
| **Libellé** | Le nom de la propriété, tel que les utilisateurs le voient |
| **Slug** | Identifie la propriété : lettres minuscules et chiffres, en mots reliés par un seul trait d’union, comme `premiere-edition`. Unique dans son type; deux types peuvent tous deux avoir une propriété `auteur`. Il suit le libellé tant que vous ne le changez pas |
| **Obligatoire** | Si la propriété doit avoir une valeur. Un **Oui/Non** obligatoire doit valoir **Oui** ou **Non** |

## Dans le formulaire

Quand les utilisateurs ajoutent ou modifient un item ou une entité, chaque propriété est un champ, avec son **Libellé**,
et son type détermine le champ et ce qu’il accepte : un nombre entier pour un **Nombre**, jusqu’à 255 caractères pour un
**Texte**. Voir [Gérer sa collection](my-collection.md#remplir-les-champs) pour le champ de chaque type.

Pour ajouter ou modifier des propriétés, voir la page d’aide **Gérer les types d’items** ou **Gérer les types
d’entités**, selon ce que vous gérez.
