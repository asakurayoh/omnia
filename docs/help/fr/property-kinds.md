---
section: administration
order: 2
permission: manage item types
---

# Types de propriétés

Chaque propriété d’un type d’item a un type, choisi dans **Type** quand on l’ajoute ou la modifie.

| Type | Ce qu’il contient | Exemple |
| --- | --- | --- |
| **Texte** | Une courte ligne | Un auteur, un éditeur, une référence |
| **Texte long** | Des paragraphes | Une description, des notes |
| **Nombre** | Une quantité ou un montant | Un nombre de pages, un prix |
| **Oui/Non** | Un choix entre oui et non | Lu, autographié, complet |

## Autres champs d’une propriété

| Champ | Ce qu’il fait |
| --- | --- |
| **Libellé** | Le nom de la propriété, tel que les utilisateurs le voient |
| **Slug** | Identifie la propriété : lettres minuscules et chiffres, en mots reliés par un seul trait d’union, comme `premiere-edition`. Unique dans son type; deux types peuvent tous deux avoir une propriété `auteur`. Il suit le libellé tant que vous ne le changez pas |
| **Obligatoire** | Si la propriété doit avoir une valeur |

Voir [Gérer les types d’items](item-types.md) pour ajouter ou modifier des propriétés.
