---
section: administration
order: 1
permission: manage item types
---

# Gérer les types d’items

Les types d’items se gèrent depuis **Types d’items**, dans l’en-tête de l’application (sur un téléphone ou une tablette,
sous son bouton de menu, à droite). Chaque type s’affiche sous forme de carte, avec son nom et son nombre de propriétés.
Pour savoir à quoi servent les types et les propriétés, voir [Types d’items, propriétés et items](concepts.md).

## Créer un type d’item

1. Sélectionnez **Nouveau type d’item**, ou **Créer un type d’item** s’il n’y en a encore aucun.
2. Remplissez la définition :
   - **Nom au singulier** et **Nom au pluriel**, comme `Figurine` et `Figurines`. Omnia propose le pluriel; quand les
     règles du français et de l’anglais diffèrent, il propose les deux.
   - **Genre en français**, pour accorder les textes avec le nom, comme « Nouvelle figurine ».
   - **Slug**, qui suit le pluriel tant que vous ne le changez pas. Il se compose de lettres minuscules et de chiffres,
     en mots reliés par un seul trait d’union, comme `bandes-dessinees`. Il est unique parmi les types d’items, et forme
     l’adresse de la page du type dans la collection de chacun, comme `/collection/livres`.
3. Sélectionnez **Propriétés →**. Si le slug est déjà utilisé, Omnia le signale à cette étape.
4. Ajoutez au moins une propriété : sélectionnez **Ajouter une propriété**, remplissez son **Libellé**, son **Type** et
   si elle est **Obligatoire**, puis sélectionnez **Ajouter**. Une **Entité**, comme l’auteur d’un livre, demande aussi
   son **Type d’entité** et si elle accepte **Plusieurs valeurs**, chacune accompagnée ou non d’une valeur, comme le
   rôle de chaque acteur dans un film. Un **Item**, comme le livre dont un autre est la suite, demande ses **Types
   d’items** : choisissez **Tous les types d’items** pour mener au type que vous créez, ou ajoutez la propriété une fois
   qu’il est créé. Un **Texte** peut demander un ISBN ou un code-barres, un **Nombre** peut avoir des limites, et une
   **Date** peut toujours être une année, un mois ou un jour. Les champs sont décrits dans [Types de
   propriétés](property-kinds.md). Glissez les propriétés par leur poignée pour les ordonner. **Ajouter une propriété
   partagée** apparaît quand il y en a une à ajouter : voir [Partager une propriété entre des types
   d’items](#partager-une-propriété-entre-des-types-ditems). **Règles de validation**, sous la liste, sert à ce que les
   propriétés exigent les unes des autres : voir [Faire dépendre des propriétés les unes des
   autres](#faire-dépendre-des-propriétés-les-unes-des-autres).
5. Sélectionnez **En-tête →**.
6. Vérifiez comment les items de ce type s’afficheront. Omnia propose un en-tête qui convient à la plupart des types;
   modifiez-le au besoin, comme l’explique [Configurer l’en-tête](#configurer-len-tête).
7. Sélectionnez **Disposition →**.
8. Choisissez les propriétés qu’affiche la carte d’un item sous son en-tête, et leur emplacement, comme l’explique
   [Configurer la disposition de la carte](#configurer-la-disposition-de-la-carte). Toutes les propriétés commencent
   dans **Propriétés disponibles** : si vous les y laissez, les cartes n’affichent que leur en-tête.
9. Sélectionnez **Créer**.

Si vous revenez à **Propriétés** et retirez une propriété, ou changez son type pour **Texte long**, **Oui/Non**,
**Lien**, **Galerie** ou **Item**, l’en-tête la retire; s’il ne reste aucun gabarit, l’en-tête proposé revient.
L’en-tête retire aussi les [champs choisis pour une entité](#choisir-ce-qui-saffiche-dune-entité) quand la propriété ne
mène plus au même **Type d’entité**, tout comme la disposition de la carte. Celle-ci garde les propriétés là où vous les
avez placées, même renommées : une propriété retirée quitte la carte, et une propriété ajoutée va dans **Propriétés
disponibles**.

## Faire dépendre des propriétés les unes des autres

**Obligatoire** exige une propriété à elle seule. Une **règle de validation** en lie plusieurs, comme un livre qui doit
avoir un titre ou une série, ou un tome obligatoire dès que la série est remplie.

1. Sur la carte du type, sélectionnez **Configurer**, puis **Propriétés**. Quand vous créez un type, vous y êtes à la
   deuxième étape.
2. Sous la liste, sélectionnez **Règles de validation**. Le nombre à côté indique combien le type en a, ou **Aucune**.
3. Sélectionnez **Ajouter une règle**, puis choisissez la **Règle** :

   | Règle | Ce qu’elle exige | Exemple |
   | --- | --- | --- |
   | **Au moins une** | Une ou plusieurs des propriétés cochées ont une valeur | Un titre ou une série |
   | **Obligatoire quand** | Les propriétés cochées ont une valeur quand une autre remplit une condition | Le tome, quand la série a une valeur |
   | **Au plus une** | Pas plus d’une des propriétés cochées a une valeur | Un éditeur ou une note « autoédité », jamais les deux |
   | **En ordre** | Un **Nombre** n’en dépasse pas un autre. Ils peuvent être égaux, ou rester vides | Le nombre minimal de joueurs ne dépasse pas le maximal |

4. Remplissez le reste. Pour **Obligatoire quand**, choisissez la propriété sous **Quand**, puis sa **Condition** : **A
   une valeur** ou **N’a aucune valeur** et, pour un **Oui/Non**, **Est à Oui** ou **Est à Non**. La règle s’affiche en
   une phrase sous les champs.
5. Sélectionnez **Ajouter**. Dans la liste, le crayon modifie une règle et la corbeille la supprime. Un type a au plus
   100 règles.
6. Fermez la liste, puis sélectionnez **Enregistrer** dans **Propriétés** : les règles sont enregistrées avec les
   propriétés, et **Annuler** abandonne aussi leurs changements.

Ce qui compte comme une valeur :

- `0` et **Non** en sont une. Un **Oui/Non** laissé à **Non défini** n’en a pas.
- Une **Galerie** a une valeur dès qu’elle a une image, et une **Date** dès qu’elle a une année.
- Un **Item** ne peut pas faire partie d’une règle, car supprimer un item retire les liens qui y mènent.

Une nouvelle règle ne change aucun item. Celui qui ne la respecte pas reste tel quel jusqu’à ce que quelqu’un
l’enregistre de nouveau : il faut alors le corriger. [Remplir les
champs](my-collection.md#quand-des-champs-dépendent-les-uns-des-autres) montre ce que voient les utilisateurs.

Une propriété que vous supprimez, ou dont vous changez le **Type** pour un autre qui ne convient pas à une règle, quitte
les règles qui la nomment. Une règle à qui il reste trop peu de propriétés est supprimée, comme une règle **Obligatoire
quand** dont la propriété sous **Quand** a disparu ou ne convient plus à sa condition. La boîte de dialogue
**Propriétés** vous prévient avant l’enregistrement.

**Si le titre n’est plus obligatoire,** l’en-tête a besoin d’un gabarit pour chaque propriété qui peut le remplacer :
avec « un titre ou une série », un gabarit dont le titre est **Titre**, puis un autre dont le titre est **Série**.
Sinon, un livre qui n’a qu’une série s’affiche comme « Livre sans titre ».

## Configurer l’en-tête

L’en-tête nomme chaque item : il détermine quelles propriétés forment le titre et le sous-titre de l’item, affichés en
haut de sa fiche, ainsi que dans les listes et les sélecteurs. L’étape et la fenêtre **En-tête** le rappellent sous leur
titre. L’en-tête est une liste de **gabarits** : Omnia utilise le premier dont toutes les propriétés ont une valeur, et
les suivants prennent le relais pour les items auxquels il manque des valeurs. Vous le configurez à la troisième étape
de la [création d’un type](#créer-un-type-ditem), ou plus tard avec **Configurer**, puis **En-tête**, sur sa carte.

Par exemple, des livres avec trois gabarits :

| Gabarit | Titre | Sous-titre | Dune s’affiche |
| --- | --- | --- | --- |
| 1 | Titre | Auteur, Année entre `(` et `)` | Dune<br>Frank Herbert (1965) |
| 2 | Titre | Auteur | Dune<br>Frank Herbert |
| 3 | Titre | | Dune |

Dune utilise le gabarit 1. Sans année, il utiliserait le gabarit 2; sans auteur non plus, le gabarit 3. Quand aucun
gabarit ne peut servir, l’item affiche « Livre sans titre ».

### Choisir les propriétés d’un gabarit

Chaque gabarit a deux zones, **Titre** et **Sous-titre**.

- Pour ajouter une propriété à une zone, sélectionnez **Ajouter une propriété** dans cette zone, puis choisissez-en une.
  Le menu ne propose que les propriétés que la zone peut encore recevoir : les propriétés **Texte**, **Nombre**,
  **Date** et **Entité** (voir [Types de propriétés](property-kinds.md)) que le gabarit n’utilise pas encore, puisque
  chacune n’y figure qu’une fois. Quand il n’en reste aucune, le bouton est désactivé.
- Le titre exige au moins une propriété. Le sous-titre peut rester vide.
- Pour retirer une propriété, sélectionnez son ×. Pour les réordonner, glissez-les par leur poignée.
- Pour déplacer une propriété vers l’autre zone du même gabarit, glissez-la par sa poignée jusque dans cette zone.
  Lâchée sur une propriété, elle prend sa place parmi elles; lâchée sur l’espace libre de la zone, ou dans une zone
  vide, elle va à la fin. Le contour de la zone devient plein pendant que la propriété s’y trouve. La propriété garde
  son préfixe, son suffixe, son affichage et ses champs. Lâchée hors de son gabarit, elle revient à sa place. Un gabarit
  d’une seule propriété n’a rien à déplacer : sa poignée est alors grisée.

Omnia met une espace entre les valeurs d’une zone, comme « Frank Herbert 1965 ».

### Ajouter un préfixe ou un suffixe

Sur une propriété d’une zone, sélectionnez l’icône à curseurs avant son × (**Préfixe, suffixe et affichage de Année**
pour Année), puis remplissez son **Préfixe**, son **Suffixe**, ou les deux : `(` et `)` autour d’une année, `Vol. `
devant un numéro de volume, ou `,` après un auteur. Ils s’affichent seulement avec la valeur, et seulement dans cette
zone de ce gabarit : la même propriété peut en avoir d’autres ailleurs. Chacun contient au plus 20 caractères, espaces
compris. La propriété les affiche autour de son nom, chaque espace en ␣.

Omnia sépare déjà les valeurs par une espace; mettez toute autre ponctuation dans les préfixes et les suffixes. Un
préfixe qui commence par une espace, ou un suffixe qui se termine par une espace, remplace cette espace au lieu d’en
ajouter une autre.

### Choisir ce qui s’affiche d’une entité

Par défaut, une propriété **Entité**, comme l’auteur d’un livre, affiche le titre de chaque entité. Vous pouvez afficher
d’autres propriétés de l’entité à la place, chacune avec son préfixe, son suffixe et son affichage. Par exemple, avec le
Nom des auteurs d’un livre, puis leur Nationalité avec le préfixe `· `, Good Omens affiche « Terry Pratchett ·
Britannique, Neil Gaiman · Britannique ».

1. Sur la propriété, dans sa zone, sélectionnez l’icône à curseurs.
2. Sélectionnez **Ajouter un champ**, puis choisissez une propriété. Le menu propose les propriétés **Texte**,
   **Nombre** et **Date** du type d’entité qui n’y sont pas encore.
3. Remplissez son **Préfixe** et son **Suffixe** au besoin. Le bouton à deux lettres A, avant son ×, rend le champ plus
   petit et plus pâle.
4. Glissez les champs par leur poignée pour les ordonner. L’exemple sous la liste montre le résultat.

- Une entité affiche seulement les champs pour lesquels elle a une valeur. Si elle n’en a aucune, elle affiche son
  titre. Les champs ne changent jamais le gabarit utilisé.
- Le préfixe et le suffixe sous **Autour de tous les auteurs** s’affichent une seule fois, autour de toute la liste,
  comme `par ` devant le premier auteur. Une propriété sans **Plusieurs valeurs** indique plutôt **Autour de la
  valeur**.
- Avec des champs, chacun a son propre affichage : **Affichage** disparaît donc pour l’ensemble de la propriété. Retirez
  tous les champs pour revenir aux titres.
- Quand quelqu’un modifie une entité, comme la nationalité d’un auteur, tous les items qui l’affichent suivent.
- Les champs valent seulement pour cette zone de ce gabarit : choisissez-les dans chaque gabarit qui en a besoin, ou
  avant de générer les replis, qui les reprennent.
- Si vous changez le **Type** ou le **Type d’entité** de la propriété, ses champs ne conviennent plus. Dans la boîte de
  dialogue **Propriétés** d’un type existant, Omnia vous prévient, et l’enregistrement les retire.

### Rendre une valeur plus petite et plus pâle

Par défaut, toutes les valeurs d’un titre ont la même apparence : dans « The Matrix (1999) », l’année ressort autant que
le nom du film. Pour l’atténuer, sélectionnez la même icône à curseurs, puis **Secondaire** sous **Affichage**. La
valeur devient plus petite et plus pâle, avec son préfixe et son suffixe, et l’exemple sous le choix montre le résultat.
Dans un sous-titre, dont le texte est déjà pâle, elle devient seulement plus petite. Le nom de la propriété devient
aussi plus petit et plus pâle dans sa zone. **Normal** redonne l’apparence habituelle.

Le choix vaut seulement pour cette zone de ce gabarit : faites-le dans chaque gabarit qui en a besoin, ou avant de
générer les replis, qui le reprennent. Il se voit sur les cartes et dans l’**Aperçu**. Là où un titre est du texte
simple, comme dans le titre d’une boîte de dialogue ou le journal d’activité, rien ne change.

### Ajouter des gabarits de repli

- **Générer les replis**, sur un gabarit, ajoute après lui des copies du gabarit sans une ou plusieurs de ses
  propriétés facultatives, du plus complet au plus simple. Il omet les copies déjà présentes dans la liste et celles
  qui n’auraient pas de titre. Vous pouvez ensuite les modifier ou les supprimer.
- **Ajouter un gabarit** ajoute un gabarit. Les boutons d’un gabarit le dupliquent ou le suppriment. Un type compte au
  plus 100 gabarits : **Ajouter un gabarit** et **Générer les replis** s’arrêtent là. Un gabarit laissé sans aucune
  propriété est retiré quand vous enregistrez ou passez à l’étape suivante.
- Glissez un gabarit par sa poignée pour réordonner la liste : Omnia essaie les gabarits de haut en bas.

Une propriété obligatoire a toujours une valeur : un gabarit fait seulement de propriétés obligatoires peut donc
toujours servir. Quand le dernier gabarit a une propriété facultative, un avertissement indique que certains items
pourraient afficher « Livre sans titre » : générez ses replis, ou terminez la liste par un gabarit fait seulement de
propriétés obligatoires.

### Placer le sous-titre au-dessus du titre

**Position du sous-titre** s’applique à tout le type d’item : **Sous le titre**, par défaut, ou
**Au-dessus du titre**. Avec **Au-dessus du titre**, chaque gabarit présente d’abord sa zone **Sous-titre**, dans
l’ordre du résultat.

### Vérifier l’en-tête dans l’aperçu

Sélectionnez **Aperçu**, à droite de **Gabarits** : il montre un item avec des valeurs d’exemple, et le gabarit qu’il
utilise, comme « Gabarit 1 utilisé ». Pour voir quel gabarit prend le relais quand une valeur manque, cochez la
propriété sous **Simuler vide**. Sélectionnez **Fermer** pour revenir aux gabarits : les propriétés cochées le restent
tant que vous restez sur l’en-tête.

### Quand aucune propriété ne peut servir de titre

Si le type n’a que des propriétés **Texte long**, **Oui/Non**, **Lien**, **Galerie** et **Item**, l’étape n’a aucun
gabarit, et les items affichent « Livre sans titre ». Ajoutez une propriété **Texte**, **Nombre**, **Date** ou
**Entité** au type pour donner un titre à ses items.

## Configurer la disposition de la carte

Dans **Ma collection**, la carte d’un item affiche son titre et son sous-titre, tirés de
l’[en-tête](#configurer-len-tête), puis les propriétés que la disposition de la carte place sous eux. L’étape et la
boîte de dialogue **Disposition** ont deux parties :

- **Propriétés disponibles**, d’abord : les propriétés que la carte n’affiche pas. Une propriété laissée là s’affiche
  quand même dans l’en-tête si un gabarit l’utilise.
- **Carte** : une carte avec une bande qui représente son en-tête, puis trois zones, sans nom : deux colonnes côte à
  côte en haut, et une zone pleine largeur en dessous, pour les textes longs comme un résumé.

Chaque propriété se trouve à un seul endroit. Glissez-la par sa poignée des **Propriétés disponibles** vers une zone,
d’une zone à l’autre, ou à l’inverse; glissez-la dans une zone pour la réordonner. Au clavier, allez à sa poignée avec
Tab, appuyez sur Espace ou Entrée pour la saisir, déplacez-la avec les flèches, puis appuyez sur Espace ou Entrée pour
la déposer, ou sur Échap pour annuler. **Propriétés disponibles** garde l’ordre des propriétés du type. Une **Galerie**
va seulement dans la zone pleine largeur.

Par exemple, des livres avec Éditeur dans la colonne de gauche, Lu dans celle de droite et Résumé en pleine largeur :

| Zone | Propriétés | Dune affiche |
| --- | --- | --- |
| Colonne de gauche | Éditeur | Éditeur : Chilton Books |
| Colonne de droite | Lu | Lu : Oui |
| Pleine largeur | Résumé | Résumé, son libellé au-dessus de ses paragraphes |
| Propriétés disponibles | Titre, Auteur, Année | Seulement dans l’en-tête : Dune, Frank Herbert (1965) |

Sur la carte :

- Une propriété s’affiche dans sa zone seulement si elle a une valeur : une propriété vide est masquée, tout comme un
  **Oui/Non** laissé à **Non défini**. Une zone qui n’a rien à afficher ne prend aucune place.
- Une propriété placée dans une zone s’affiche même si l’en-tête l’affiche aussi. Pour qu’une propriété s’affiche
  seulement dans l’en-tête, laissez-la dans **Propriétés disponibles**.
- Sur un écran étroit, comme celui d’un téléphone, les colonnes s’empilent : celle de gauche, puis celle de droite,
  puis la zone pleine largeur.

Un type dont toutes les propriétés sont disponibles n’affiche rien sous l’en-tête de ses items tant que vous n’en placez
pas.

### Choisir ce que la carte affiche d’une entité

Par défaut, une propriété **Entité** placée sur la carte, comme l’éditeur d’un livre, affiche le titre de chaque entité.
Comme dans l’[en-tête](#choisir-ce-qui-saffiche-dune-entité), vous pouvez afficher d’autres propriétés de l’entité à la
place. Par exemple, avec le Nom d’un éditeur, puis sa Ville avec le préfixe `· `, Good Omens affiche « Éditeur :
Gollancz · Londres ».

1. Glissez la propriété dans une zone de la carte. Elle a alors une icône à curseurs, à sa droite (**Champs de Éditeur**
   pour Éditeur).
2. Sélectionnez cette icône, puis **Ajouter un champ**, et choisissez une propriété. Le menu propose les propriétés
   **Texte**, **Nombre** et **Date** du type d’entité qui n’y sont pas encore.
3. Remplissez son **Préfixe** et son **Suffixe** au besoin. Le bouton à deux lettres A rend le champ plus petit et plus
   pâle.
4. Glissez les champs par leur poignée pour les ordonner. L’exemple sous la liste montre le résultat.

- Une entité affiche seulement les champs pour lesquels elle a une valeur. Si elle n’en a aucune, elle affiche son
  titre.
- La valeur associée à une entité, comme le rôle d’un acteur, vient après ses champs, entre parenthèses : « Keanu Reeves
  · Canadien (Neo) ».
- La carte et l’en-tête ont chacun leurs champs : changer les uns laisse les autres tels quels.
- Les champs suivent la propriété d’une zone à l’autre. Si vous enregistrez pendant qu’elle est dans **Propriétés
  disponibles**, ils sont perdus.

### Vérifier la carte dans l’aperçu

Sélectionnez **Aperçu**, à droite de **Carte** : il montre la carte d’un item avec des valeurs d’exemple, les mêmes que
pour l’en-tête, comme Dune de Frank Herbert, Chilton Books comme éditeur, un résumé de deux paragraphes et Oui. Une
**Entité** affiche les champs choisis pour la carte, et une **Galerie** des cases grises à la place de ses images. Une
propriété qui associe une valeur à chaque entité en montre aussi un exemple, entre parenthèses. Le rectangle gris, à
gauche, est la place de l’image d’un item. Sélectionnez **Fermer** pour revenir à la disposition.

### Quand les propriétés changent

Une propriété ajoutée au type va dans **Propriétés disponibles**. Une propriété supprimée quitte la carte. Une propriété
dont le type change reste où elle est, sauf si elle était dans une colonne et devient une **Galerie**. Une propriété
renommée ou déplacée dans la liste reste aussi en place : l’ordre des propriétés n’ordonne que **Propriétés
disponibles**. Une propriété **Entité** dont le **Type** ou le **Type d’entité** change perd les champs choisis pour
elle : la boîte de dialogue **Propriétés** vous prévient avant l’enregistrement.

## Choisir ce qui trie les listes

Quand quelqu’un trie une liste par **Titre**, les items suivent le titre que leur donne l’en-tête, puis leur sous-titre.
Le titre qui se lit le mieux n’est pas toujours celui qui se trie le mieux : pour garder ensemble et en ordre les tomes
d’une série, choisissez un titre de tri. Il sert seulement à trier : aucune carte ne l’affiche.

1. Sur la carte du type, sélectionnez **Configurer**, puis **Titre de tri**.
2. Sous **Trier par**, sélectionnez **Personnalisé**. La première fois, la liste contient les propriétés du titre et du
   sous-titre du premier gabarit de l’en-tête, chacune sur sa ligne, sauf celles qui ne peuvent pas faire partie d’un
   titre de tri.
3. Sélectionnez le **+** d’une ligne pour y ajouter une propriété, ou **Ajouter une ligne**. Une propriété ne peut y
   figurer qu’une fois, et un titre de tri compte au plus 100 lignes. Le × d’une propriété la retire de sa ligne, et la
   corbeille supprime toute la ligne.
4. Glissez les lignes par leur poignée pour les réordonner, et les propriétés dans leur ligne ou vers une autre. Au
   clavier, allez à la poignée avec Tab, appuyez sur Espace ou Entrée pour la saisir, déplacez-la avec les flèches, puis
   appuyez sur Espace ou Entrée pour la déposer, ou sur Échap pour annuler.
5. Sélectionnez **Enregistrer**. Les lignes sans propriété sont retirées, et les items déjà présents changent aussitôt
   de place.

La première ligne trie les items, et chacune des suivantes départage ceux qui sont encore égaux. Une ligne ne compte que
si toutes ses propriétés ont une valeur; sinon, elle est ignorée. Par exemple, avec **Série** et **Tome** sur la
première ligne, **Titre** sur la deuxième et **Année** sur la troisième :

| Livre | Trié par |
| --- | --- |
| Avec une série et un tome | Série, tome, titre, année |
| Avec une série sans tome, ou sans l’une ni l’autre | Titre, année |

Pour garder un livre sans tome à côté de sa série, mettez **Série** et **Tome** sur deux lignes. Quand aucune ligne
n’est complète, l’item suit son titre, puis son sous-titre.

Vous pouvez utiliser les propriétés **Texte**, **Nombre**, **Date** et **Oui/Non**, même celles qui ne sont pas
**Triables**, ainsi qu’une **Entité** sans **Plusieurs valeurs**. Une entité compte par le titre de tri de son propre
type.

Pour revenir à l’ordre habituel, sélectionnez **Titre, puis sous-titre**, puis **Enregistrer**. Si vous supprimez une
propriété du titre de tri, ou la changez de sorte qu’elle ne convient plus, la boîte de dialogue **Propriétés** vous
prévient, et l’enregistrement l’en retire.

## Modifier un type d’item

Sur la carte du type, **Modifier** ouvre sa définition : noms, genre et slug. Renommer un type garde son slug : changez
le slug vous-même au besoin. Un nouveau slug change l’adresse de la page du type : les liens vers l’ancienne ne
fonctionnent plus.

Le menu **Configurer** de la carte ouvre le reste, chacun dans sa boîte de dialogue :

- **Propriétés** : ajoutez-en, modifiez-les, supprimez-les ou réordonnez-les, ou changez leurs [règles de
  validation](#faire-dépendre-des-propriétés-les-unes-des-autres), puis sélectionnez **Enregistrer**. Rien ne change
  tant que vous n’enregistrez pas, sauf ce que vous modifiez dans une propriété [partagée avec d’autres types
  d’items](#la-modifier-pour-tous-les-types).
- **En-tête** : modifiez-le comme l’explique [Configurer l’en-tête](#configurer-len-tête), puis sélectionnez
  **Enregistrer**.
- **Titre de tri** : modifiez-le comme l’explique [Choisir ce qui trie les listes](#choisir-ce-qui-trie-les-listes).
- **Disposition** : modifiez-la comme l’explique [Configurer la disposition de la
  carte](#configurer-la-disposition-de-la-carte), puis sélectionnez **Enregistrer**, qui reste indisponible tant que
  vous n’avez rien changé.

### Supprimer une propriété utilisée dans l’en-tête

Quand vous supprimez une propriété que l’en-tête utilise, ou que vous changez son type pour **Texte long**, **Oui/Non**,
**Lien**, **Galerie** ou **Item**, qui ne peuvent faire partie ni d’un titre ni d’un sous-titre :

- Si la propriété forme à elle seule le titre d’un gabarit, Omnia refuse dans une petite boîte de dialogue qui nomme
  les gabarits. Sélectionnez **OK**, ajoutez une autre propriété à leur titre dans **En-tête**, puis réessayez.
- Sinon, la boîte de dialogue prévient que l’enregistrement retire aussi la propriété des gabarits où elle figure. Les
  gabarits qui deviennent identiques sont fusionnés.

Renommer une propriété, ou changer son slug, ne change pas l’en-tête.

### Supprimer ou modifier une propriété utilisée par des items

Tant qu’au moins un item, dans la collection de n’importe qui, a une valeur pour une propriété, Omnia refuse de
supprimer la propriété, sauf si c’est une **Galerie** (voir la fin de cette section), ou de changer son type, puisque
ces valeurs seraient perdues. Une petite boîte de dialogue indique pourquoi, avec le nombre d’items, comme « La
propriété Auteur ne peut pas être supprimée » et « 12 livres ont une valeur pour elle. » Elle s’ouvre par-dessus la
boîte de dialogue **Propriétés** quand vous supprimez la propriété, et par-dessus celle de la propriété quand vous
enregistrez un nouveau type. Sélectionnez **OK** pour la fermer : rien ne change. Vous pouvez toujours renommer la
propriété, ou changer son slug : les items gardent leurs valeurs.

Il en va de même pour le **Type d’entité** d’une propriété **Entité**. Vous pouvez décocher **Plusieurs valeurs** tant
qu’aucun item n’en a plus d’une; sinon, la boîte de dialogue indique combien en ont, comme « 3 livres en ont
plusieurs. » Il en va de même pour la **Précision** d’une **Date** : vous pouvez la fixer tant qu’aucun item n’a de date
d’une autre précision (voir [Précision d’une date](property-kinds.md#précision-dune-date)).

Si quelqu’un donne une valeur à la propriété dans un item pendant que votre boîte de dialogue **Propriétés** est
ouverte, l’enregistrement est refusé dans le même genre de boîte de dialogue, intitulée « Les propriétés ne peuvent pas
être enregistrées ». Sélectionnez **OK**, puis **Annuler**, et rouvrez **Propriétés** : elle recompte les items.

Vous pouvez changer ou retirer la valeur qu’une propriété associe à chaque entité, comme le rôle de chaque acteur, même
quand des items l’utilisent. Si vous décochez **Associer une valeur à chaque entité** ou **Plusieurs valeurs**, ou
changez le **Type de la valeur** ou son **Type d’entité**, les valeurs déjà remplies ne conviennent plus. Quand vous
enregistrez les propriétés, Omnia indique combien d’items en ont : sélectionnez **Enregistrer et supprimer** pour
supprimer ces valeurs, pour tout le monde, ou **Annuler** pour revenir aux propriétés. Si ce nombre a augmenté
entre-temps, rien n’est enregistré et Omnia redemande une confirmation avec le nouveau. Les entités restent dans les
items. Les valeurs supprimées ne peuvent pas être récupérées. Changer le **Libellé de la valeur**, ou son format, ses
longueurs, ses limites et sa précision, ne supprime rien.

Vous pouvez supprimer une **Galerie** même quand des items y ont des images. Quand vous enregistrez les propriétés,
Omnia indique combien d’images partent : sélectionnez **Enregistrer et supprimer** pour les supprimer, pour tout le
monde, ou **Annuler** pour revenir aux propriétés. Les images supprimées ne peuvent pas être récupérées. Le **Type**
d’une **Galerie** ne peut pas changer tant qu’un item y a une image.

### Modifier une propriété qui lie des items

Une fois que des items sont liés par une propriété **Item**, les règles ci-dessus s’appliquent, et certains de ses
autres champs ne peuvent plus changer non plus, car les liens en dépendent. Une petite boîte de dialogue dit pourquoi :

- **Bidirectionnelle** ne peut être ni coché ni décoché.
- **Libellé dans l’autre sens** ne peut être ni ajouté ni retiré. Vous pouvez en changer le texte.
- **Types d’items** garde les types des items auxquels d’autres sont liés. Vous pouvez ajouter des types en tout temps.
- Une propriété **Bidirectionnelle** ne peut pas cesser d’être partagée.

Pour changer un de ces choix, les utilisateurs doivent d’abord retirer les liens. Voir [Liens entre des
items](property-kinds.md#liens-entre-des-items) pour savoir à quoi servent ces champs.

## Partager une propriété entre des types d’items

Quand plusieurs types ont besoin de la même propriété, comme l’année des livres, des disques et des films,
définissez-la une seule fois et partagez-la. Un changement à son libellé ou à ses limites s’applique alors à tous les
types qui l’utilisent.

Ces éléments sont communs à tous les types : le libellé, le slug, le type, le type d’entité ou les types d’items, le
choix **Bidirectionnelle** et le libellé dans l’autre sens, **Plusieurs valeurs**, la valeur de chaque entité, le
format, les longueurs, les limites et la précision, le choix **Filtrable**, le filtre par défaut, ainsi que le choix
**Triable**. Chaque type garde son propre choix **Obligatoire**, l’ordre de ses propriétés, son en-tête, son titre de
tri, sa carte et ses [règles de validation](#faire-dépendre-des-propriétés-les-unes-des-autres).

### Créer une propriété partagée

1. Dans **Types d’items**, sous les types, repérez **Propriétés partagées**. Chacune indique les types d’items qui
   l’utilisent, ou **Pas encore utilisée**.
2. Sélectionnez **Nouvelle propriété partagée**, remplissez-la comme toute [propriété](property-kinds.md), puis
   sélectionnez **Ajouter**.

### L’utiliser dans un type d’item

1. Sur la carte du type, sélectionnez **Configurer**, puis **Propriétés**.
2. Sélectionnez **Ajouter une propriété partagée**, puis choisissez-en une. Le menu propose seulement celles que le type
   n’utilise pas encore.
3. Sélectionnez **Enregistrer**. La propriété porte l’étiquette **Partagée**. Placez-la dans l’**En-tête** ou la
   **Disposition** si vous voulez qu’elle s’affiche.

Pour la rendre **Obligatoire** dans ce type seulement, ouvrez-la avec son crayon, cochez **Obligatoire**, puis
sélectionnez **Enregistrer** dans cette boîte de dialogue, et de nouveau dans **Propriétés**.

Si une autre propriété du type a le même slug, Omnia refuse. Changez le slug de l’une d’elles, puis réessayez.

### Partager une propriété qui existe déjà

1. Dans **Propriétés**, ouvrez la propriété avec son crayon.
2. Cochez **Partager avec d’autres types d’items**, puis sélectionnez **Enregistrer** dans cette boîte de dialogue, et
   de nouveau dans **Propriétés**.

Les items gardent leurs valeurs, et l’en-tête et la carte ne changent pas. La propriété n’est pas fusionnée avec celles
d’autres types, même si elles ont le même libellé : un type qui a déjà sa propre **Année** la garde.

### La modifier pour tous les types

Ouvrez-la depuis **Propriétés partagées**, ou depuis les propriétés de n’importe quel type qui l’utilise. Une note nomme
les types d’items qui changent avec elle, comme « Partagée par Livres, Disques et Films. » Quand vous sélectionnez
**Enregistrer**, le changement s’applique aussitôt à tous. Seul **Obligatoire**, quand vous l’ouvrez depuis un type,
attend que vous enregistriez les propriétés du type.

Les règles d’une [propriété utilisée par des items](#supprimer-ou-modifier-une-propriété-utilisée-par-des-items)
s’appliquent aux items de tous ces types : quand l’un d’eux empêche le changement, Omnia le nomme. Omnia refuse aussi
un nouveau **Type** qui ne peut pas faire partie d’un titre quand la propriété forme à elle seule le titre d’un gabarit,
et nomme les types d’items dont l’en-tête a ce gabarit.

Quand un nouveau **Type** ou **Type d’entité** ne convient plus aux en-têtes, aux titres de tri ou aux cartes de
certains types d’items, ou quand vous cochez **Plusieurs valeurs** pour une propriété d’un titre de tri, une note les
nomme avant que vous enregistriez. L’enregistrement retire alors la propriété des en-têtes et des titres de tri où elle
ne convient plus, ou les champs qu’ils affichent de chaque entité. Les [règles de
validation](#faire-dépendre-des-propriétés-les-unes-des-autres) sont propres à chaque type, comme **Obligatoire**. La
note nomme aussi les types dont les règles n’acceptent pas le nouveau **Type** : l’enregistrement en retire la
propriété, ou les supprime.

### La retirer ou la supprimer

- **D’un seul type** : supprimez-la dans les **Propriétés** du type, comme toute propriété. Les autres types la gardent.
- **Pour de bon** : dans **Propriétés partagées**, sélectionnez son bouton de suppression (la corbeille), puis
  **Supprimer**. Omnia refuse tant qu’un type d’item l’utilise, et nomme ces types.

### Ne plus partager

1. Ouvrez la propriété, puis sélectionnez **Ne plus partager**. Le bouton est là dès qu’un type d’item utilise la
   propriété. Si vous venez de l’ajouter à un type, enregistrez d’abord les propriétés de ce type.
2. Sélectionnez de nouveau **Ne plus partager** pour confirmer.

Chaque type qui l’utilisait garde sa propre propriété, avec les mêmes réglages et les valeurs de ses items. Un
changement à l’une ne change plus les autres.

## Réordonner les types d’items

Glissez une carte par sa poignée pour la déplacer. Le nouvel ordre est enregistré aussitôt. Les onglets de **Ma
collection**, et les types d’items sous celle-ci dans le menu d’un téléphone ou d’une tablette, le suivent.

## Supprimer un type d’item

Sélectionnez le bouton de suppression de la carte (la corbeille), puis **Supprimer**. Ses propriétés sont aussi
supprimées, tout comme ses items, dans la collection de chaque utilisateur : quand le type a des items, la
confirmation indique combien, comme « Ses propriétés seront aussi supprimées, ainsi que ses 12 livres. » C’est
irréversible.

Les [liens vers ces items](property-kinds.md#liens-entre-des-items) sont retirés des items des autres types, et la
confirmation indique combien en perdent un. Omnia refuse de supprimer le type quand une propriété d’un autre type, ou
une propriété partagée qu’aucun type n’utilise, ne mène qu’à ses items, car elle ne mènerait plus à rien : ajoutez un
autre type à ses **Types d’items**, ou supprimez-la d’abord. Une propriété partagée que seul ce type utilise, et qui ne
mène qu’à ses items, est supprimée avec lui.
