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
| **Texte** | Une courte ligne | Un titre, une référence, un numéro de série | Oui |
| **Texte long** | Des paragraphes | Une description, des notes | Non, trop long |
| **Nombre** | Un nombre entier | Un nombre de pages, une année | Oui |
| **Oui/Non** | Un choix entre oui et non | Lu, autographié, complet | Non |
| **Date** | Une année, un mois ou un jour | La première publication d’un livre, la date de son achat | Oui |
| **Lien** | Une adresse web, avec un texte facultatif à afficher à sa place | Le site d’un éditeur, une page sur l’item | Non |
| **Galerie** | Plusieurs images, dans un ordre | Des photos, une quatrième de couverture, des traces d’usure | Non |
| **Entité** | Un lien vers une ou plusieurs entités partagées | Les auteurs d’un livre, le pays d’un éditeur | Oui, sauf si elle mène à des entités du même type |
| **Item** | Un lien vers un ou plusieurs autres items du même utilisateur; pour les types d’items seulement | Le livre dont un autre est la suite, une autre édition | Non |

**Titre et sous-titre** indique si la propriété peut faire partie du titre ou du sous-titre d’un item ou
d’une entité, dans l’**En-tête** de son type.

Dans un titre ou un sous-titre, une **Entité** affiche son propre titre, ou les champs choisis dans l’**En-tête** du
type, comme le nom et la nationalité d’un auteur. S’il y en a plusieurs, des virgules les séparent, comme « Terry
Pratchett, Neil Gaiman ». Ailleurs sur la carte, les champs se choisissent dans la **Disposition**. Pour choisir entre
un **Texte** et une **Entité**, voir [Types d’items, propriétés et items](concepts.md#lier-des-items-à-des-entités).

Un **Lien** s’ouvre dans un nouvel onglet depuis la carte (voir [Ajouter une adresse
web](my-collection.md#ajouter-une-adresse-web)). Une propriété qui a des valeurs ne peut pas passer de **Texte** à
**Lien**, ni l’inverse : pour faire des liens avec les adresses d’un **Texte**, ajoutez une propriété **Lien** et
remplissez-la.

Une **Galerie** s’ajoute à l’image qu’un item ou une entité peut déjà avoir, sans la remplacer. Un type peut en avoir
plusieurs, chacune avec son nom, comme **Photos** et **Dommages**. Sur la carte d’un item, elle va seulement dans la
zone pleine largeur (voir [Ajouter plusieurs images](my-collection.md#ajouter-plusieurs-images)).

Un **Item** lie des items entre eux (voir [Liens entre des items](#liens-entre-des-items)). La carte affiche leurs
titres, qui mènent chacun à la page de l’item.

## Autres champs d’une propriété

| Champ | Ce qu’il fait |
| --- | --- |
| **Libellé** | Le nom de la propriété, tel que les utilisateurs le voient |
| **Slug** | Identifie la propriété : lettres minuscules et chiffres, en mots reliés par un seul trait d’union, comme `premiere-edition`. Unique dans son type; deux types peuvent tous deux avoir une propriété `auteur`. Il suit le libellé tant que vous ne le changez pas |
| **Type d’entité** | Pour une **Entité** seulement : les entités qu’elle propose, comme **Auteurs**. Une propriété d’un type d’entité peut mener à des entités du même type. Tant qu’aucun administrateur n’a créé de type d’entité, **Entité** ne peut pas être choisi |
| **Types d’items** | Pour un **Item** seulement : les items qu’il propose, ceux d’un type, de plusieurs ou de **Tous les types d’items**, même ceux ajoutés plus tard. Le type de la propriété elle-même peut en faire partie |
| **Validation/Format** | Pour un **Texte** seulement : ce que les utilisateurs peuvent écrire (voir [Formats](#formats)) |
| **Longueur minimale**, **Longueur maximale** | Pour un **Texte long**, ou un **Texte** en **Texte libre** : combien de caractères il faut, et combien il peut y en avoir. Un **Texte** n’en a jamais plus de 255 |
| **Minimum**, **Maximum** | Pour un **Nombre** seulement : le plus petit et le plus grand nombre acceptés, comme 1450 et 2100 pour une année |
| **Précision** | Pour une **Date** seulement : ce que les utilisateurs choisissent (voir [Précision d’une date](#précision-dune-date)) |
| **Nombre maximal d’images** | Pour une **Galerie** seulement : combien d’images elle prend, de 1 à 50; 10 au départ. Le baisser ne supprime rien : une galerie qui en a plus garde ses images, et n’en prend pas d’autre tant qu’elle n’en a pas moins |
| **Filtrable** | Si [les listes](my-collection.md#filtrer-une-liste) ont un filtre pour la propriété. Coché au départ, sauf pour un **Texte long**, un **Lien** et une **Galerie**. Choisir un autre **Type** le remet au choix habituel de ce type, sauf si vous l’avez modifié depuis l’ouverture de la boîte de dialogue. Le filtre d’un **Lien** ou d’une **Galerie** trouve seulement les vides ou les remplis. Un **Item** n’a pas de filtre, donc n’a pas ce champ. Avec un filtre, les noms d’une **Entité** sont des [liens sur les cartes](my-collection.md#suivre-un-auteur-ou-une-autre-entité) de la page d’un type d’item. Sans filtre, la propriété reste dans les formulaires et sur les cartes, et ses valeurs sont conservées |
| **Filtre par défaut** | Pour un **Nombre** ou une **Date** **Filtrable** seulement : la façon dont son filtre commence, dans [les listes](my-collection.md#filtrer-une-liste). **Exactement** cherche une seule valeur, comme un nombre de joueurs; **Entre** cherche de l’une à l’autre, comme des années. Les utilisateurs peuvent passer à l’autre |
| **Triable** | Si [les listes](my-collection.md#trier-une-liste) peuvent être triées par la propriété. Décoché au départ. Un **Texte long**, un **Lien**, une **Galerie**, un **Item** et une **Entité** à **Plusieurs valeurs** ne peuvent pas servir au tri, donc n’ont pas ce champ. Une **Entité** se trie comme dans sa propre liste triée par **Titre**. Le **Titre de tri** d’un type n’a pas besoin de cette case |
| **Plusieurs valeurs** | Pour une **Entité** ou un **Item** seulement : si un item, ou une entité, peut mener à plusieurs, comme un livre à deux auteurs. Sinon, il ne mène qu’à un seul élément. Une propriété **Bidirectionnelle** en accepte toujours plusieurs |
| **Associer une valeur à chaque entité** | Pour une **Entité** à **Plusieurs valeurs** seulement : si quelque chose est précisé sur chacune des entités (voir [Une valeur pour chaque entité](#une-valeur-pour-chaque-entité)) |
| **Obligatoire** | Si la propriété doit avoir une valeur : son champ a alors un `*` dans les formulaires. Un **Oui/Non** obligatoire doit valoir **Oui** ou **Non**, et une **Galerie** obligatoire a besoin d’au moins une image. Une propriété **Bidirectionnelle** n’est jamais obligatoire. Pour en exiger une dans certains cas seulement, utilisez les **Règles de validation**, à la fin des **Propriétés** du type : tous les types de propriétés peuvent en faire partie, sauf un **Item** |
| **Partager avec d’autres types d’items** | Pour une propriété d’un type d’item seulement : si d’autres types d’items peuvent aussi l’utiliser. Les noms d’une **Entité** partagée sont des [liens sur les cartes](my-collection.md#suivre-un-auteur-ou-une-autre-entité) de **Tout** |
| **Bidirectionnelle**, **Libellé dans l’autre sens** | Pour un **Item** partagé seulement : si chaque lien s’affiche sur les deux items, et ce que dit l’autre (voir [Liens entre des items](#liens-entre-des-items)) |

Les formats, les longueurs et les limites sont facultatifs, tout comme la précision d’une date, qui a [ses propres
règles](#précision-dune-date). Vous pouvez changer un format, une longueur ou une limite en tout temps, même quand des
items ou des entités ont des valeurs : celles déjà là restent telles quelles. Celle qui ne respecte plus une longueur ou
une limite doit être corrigée la prochaine fois que quelqu’un enregistre son item ou son entité. Celle qui n’est pas
dans un nouveau format peut rester : son formulaire montre l’erreur, avec **Enregistrer malgré l’erreur** déjà coché.

## Formats

| Format | Ce qu’il accepte | Comment il s’affiche |
| --- | --- | --- |
| **Texte libre** | N’importe quoi | Tel qu’il est écrit |
| **ISBN** | Le numéro d’un livre : 13 chiffres qui commencent par 978 ou 979, ou 10 chiffres, dont le dernier peut être un X | `978-2-07-036822-8` ou `2-07-036822-X` |
| **Code-barres** | Le numéro sous un code-barres : un UPC de 12 chiffres, ou un EAN de 8 ou 13 | `9782070368228` |

Les utilisateurs peuvent écrire un **ISBN** ou un **Code-barres** avec ou sans espaces et traits d’union : les cartes,
les titres et les listes l’affichent de la même façon. Omnia vérifie son dernier chiffre, qui révèle la plupart des
fautes de frappe. Quand le numéro imprimé sur un item est vraiment erroné, les utilisateurs peuvent l’enregistrer quand
même (voir [Corriger une valeur refusée](my-collection.md#corriger-une-valeur-refusée)).

Les traits d’union d’un ISBN sont à leurs places officielles, qui dépendent de son pays et de son éditeur. Omnia les
obtient de l’Agence internationale de l’ISBN, et les met à jour chaque semaine. Un ISBN que l’agence n’a pas attribué à
un éditeur s’affiche sans traits d’union.

## Précision d’une date

Une date peut être connue en partie seulement, comme un livre publié en 1965. **Précision** fixe ce que les utilisateurs
en donnent :

| Précision | Ce que les utilisateurs choisissent | Comment elle s’affiche |
| --- | --- | --- |
| **Au choix dans le formulaire** | Une année, un mois ou un jour, pour chaque date | Avec la précision entrée, sans plus |
| **Année** | Une année | 1965 |
| **Mois** | Un mois et son année | août 1965 |
| **Jour** | Une date complète | 1er août 1965 |

Vous pouvez revenir à **Au choix dans le formulaire** en tout temps. Les trois autres ne peuvent pas être choisies tant
que des items ou des entités ont des dates d’une autre précision : une petite boîte de dialogue en indique le nombre,
comme « 5 livres ont une date plus précise : 3 au mois et 2 au jour ». Corrigez d’abord ces dates, ou gardez **Au choix
dans le formulaire**.

## Une valeur pour chaque entité

Un film n’a pas seulement des acteurs : chacun y joue un rôle. Avec **Associer une valeur à chaque entité**, les
utilisateurs remplissent ce rôle à côté de chaque acteur. Cette option a ses propres champs :

| Champ | Ce qu’il fait |
| --- | --- |
| **Libellé de la valeur** | Le nom de la valeur, comme « Rôle » |
| **Type de la valeur** | **Texte**, **Nombre**, **Date**, **Entité** ou **Oui/Non**. Une **Entité** demande aussi son **Type d’entité**, comme « Personnages » |
| **Validation/Format**, longueurs, limites et **Précision** | Les mêmes que pour une propriété, selon le **Type de la valeur** |
| **Valeur obligatoire pour chaque entité** | Si chaque entité doit avoir une valeur : son libellé a alors un `*` dans les formulaires |

La valeur s’affiche sur la carte de l’item, entre parenthèses après l’entité : « Keanu Reeves (Neo, Thomas Anderson) ».
Un **Oui/Non** affiche son libellé quand il vaut **Oui**, et rien autrement. Les titres et les sous-titres n’affichent
que les entités. Pour une propriété d’un type d’entité, la valeur se lit dans le formulaire de l’entité et, si elle en a
une, sur sa page.

Une propriété a une seule valeur de ce genre au plus. Pour la changer ou la retirer une fois qu’elle est remplie, voir
la page d’aide **Gérer les types d’items** ou **Gérer les types d’entités**, selon ce que vous gérez.

## Liens entre des items

Une propriété **Item** lie un item à d’autres de la même collection, comme un livre à sa suite. Les utilisateurs n’y
trouvent que leurs propres items, et ne voient que leurs propres liens.

Au départ, un lien va dans un seul sens : avec **Suite de**, « Le Messie de Dune » indique « Suite de : Dune », et
« Dune » n’indique rien. Pour l’afficher sur les deux, cochez **Partager avec d’autres types d’items**, puis
**Bidirectionnelle**. Ajouter ou retirer le lien sur un item fait alors de même sur l’autre.

**Libellé dans l’autre sens** est ce que dit l’autre item :

| Libellé | Libellé dans l’autre sens | Le Messie de Dune indique | Dune indique |
| --- | --- | --- | --- |
| Suite de | Suivi de | Suite de : Dune | Suivi de : Le Messie de Dune |
| Autres éditions | Vide | Autres éditions : Dune | Autres éditions : Le Messie de Dune |

Avec un second libellé, les utilisateurs ont deux champs, un pour chaque sens, car un livre peut être la suite d’un
livre et être suivi d’un autre. Ils restent ensemble dans le formulaire et sur la carte.

- **Pour choisir les types des deux items,** nommez-les tous dans **Types d’items** : chaque champ ne trouve que les
  items de ces types.
- **Les deux types devraient utiliser la propriété.** Un lien vers un item dont le type ne l’utilise pas est conservé,
  et s’affiche sur cet item une fois que son type l’utilise.
- **Une fois que des items sont liés,** une partie de ces choix ne peut plus changer (voir la page d’aide **Gérer les
  types d’items**).

Quand une propriété nomme plusieurs types, ou tous, chaque item lié indique le sien après son titre : « Dune · Film ».

## Dans le formulaire

Quand les utilisateurs ajoutent ou modifient un item ou une entité, chaque propriété est un champ, avec son **Libellé**,
et son type détermine le champ et ce qu’il accepte : un nombre entier pour un **Nombre**, une année, un mois ou un jour
pour une **Date**, jusqu’à 255 caractères pour un **Texte**, selon le format, les longueurs, les limites et la précision
que vous fixez. Voir [Gérer sa collection](my-collection.md#remplir-les-champs) pour le champ de chaque type.

Pour ajouter ou modifier des propriétés, voir la page d’aide **Gérer les types d’items** ou **Gérer les types
d’entités**, selon ce que vous gérez.
