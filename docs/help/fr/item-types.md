---
section: administration
order: 1
permission: manage item types
---

# Gérer les types d’items

Les types d’items se gèrent depuis **Types d’items**, dans l’en-tête de l’application (sur un téléphone, sous son bouton
de menu, à gauche). Chaque type s’affiche sous forme de carte, avec son nom et son nombre de propriétés. Pour savoir à
quoi servent les types et les propriétés, voir [Types d’items, propriétés et items](concepts.md).

## Créer un type d’item

1. Sélectionnez **Nouveau type d’item**, ou **Créer un type d’item** s’il n’y en a encore aucun.
2. Remplissez la définition :
   - **Nom au singulier** et **Nom au pluriel**, comme `Figurine` et `Figurines`. Omnia propose le pluriel; quand les
     règles du français et de l’anglais diffèrent, il propose les deux.
   - **Genre en français**, pour accorder les textes avec le nom, comme « Nouvelle figurine ».
   - **Slug**, qui suit le pluriel tant que vous ne le changez pas. Il se compose de lettres minuscules et de chiffres,
     en mots reliés par un seul trait d’union, comme `bandes-dessinees`, et il est unique parmi les types d’items.
3. Sélectionnez **Propriétés →**. Si le slug est déjà utilisé, Omnia le signale à cette étape.
4. Ajoutez au moins une propriété : sélectionnez **Ajouter une propriété**, remplissez son **Libellé**, son **Type**
   et si elle est **Obligatoire**, puis sélectionnez **Ajouter**. Les champs sont décrits dans
   [Types de propriétés](property-kinds.md). Glissez les propriétés par leur poignée pour les ordonner.
5. Sélectionnez **En-tête →**.
6. Vérifiez comment les items de ce type s’afficheront. Omnia propose un en-tête qui convient à la plupart des types;
   modifiez-le au besoin, comme l’explique [Configurer l’en-tête](#configurer-len-tête).
7. Sélectionnez **Créer**.

Si vous revenez à **Propriétés** et retirez une propriété, ou changez son type pour **Texte long** ou **Oui/Non**,
l’en-tête la retire; s’il ne reste aucun gabarit, l’en-tête proposé revient.

## Configurer l’en-tête

L’en-tête nomme chaque item : il détermine quelles propriétés forment le titre et le sous-titre de l’item, affichés en
haut de sa fiche, ainsi que dans les listes et les sélecteurs. L’étape et la fenêtre **En-tête** le rappellent sous leur
titre. L’en-tête est une liste de **gabarits** : Omnia utilise le premier dont toutes les propriétés ont une valeur, et
les suivants prennent le relais pour les items auxquels il manque des valeurs. Vous le configurez à la dernière étape de
la [création d’un type](#créer-un-type-ditem), ou plus tard avec le bouton **En-tête** de sa carte.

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

- Pour ajouter une propriété à une zone, sélectionnez **Ajouter une propriété** dans cette zone, puis choisissez-en
  une. Le menu ne propose que les propriétés que la zone peut encore recevoir : les propriétés **Texte** et **Nombre**
  (voir [Types de propriétés](property-kinds.md)) que le gabarit n’utilise pas encore, puisque chacune n’y figure
  qu’une fois. Quand il n’en reste aucune, le bouton est désactivé.
- Le titre exige au moins une propriété. Le sous-titre peut rester vide.
- Pour retirer une propriété, sélectionnez son ×. Pour les réordonner, glissez-les par leur poignée.
- Pour déplacer une propriété vers l’autre zone du même gabarit, glissez-la par sa poignée jusque dans cette zone.
  Lâchée sur une propriété, elle prend sa place parmi elles; lâchée sur l’espace libre de la zone, ou dans une zone
  vide, elle va à la fin. Le contour de la zone devient plein pendant que la propriété s’y trouve. La propriété garde
  son préfixe et son suffixe. Lâchée hors de son gabarit, elle revient à sa place. Un gabarit d’une seule propriété n’a
  rien à déplacer : sa poignée est alors grisée.

Omnia met une espace entre les valeurs d’une zone, comme « Frank Herbert 1965 ».

### Ajouter un préfixe ou un suffixe

Sur une propriété d’une zone, sélectionnez son bouton de préfixe et de suffixe, l’icône à curseurs avant son ×
(**Préfixe et suffixe de Année** pour Année), puis remplissez son **Préfixe**, son **Suffixe**, ou les deux : `(` et `)`
autour d’une année, `Vol. ` devant un numéro de volume, ou `,` après un auteur. Ils s’affichent seulement avec la
valeur, et seulement dans cette zone de ce gabarit : la même propriété peut en avoir d’autres ailleurs. Chacun contient
au plus 20 caractères, espaces compris. La propriété les affiche autour de son nom, chaque espace en ␣.

Omnia sépare déjà les valeurs par une espace; mettez toute autre ponctuation dans les préfixes et les suffixes. Un
préfixe qui commence par une espace, ou un suffixe qui se termine par une espace, remplace cette espace au lieu d’en
ajouter une autre.

### Ajouter des gabarits de repli

- **Générer les replis**, sur un gabarit, ajoute après lui des copies du gabarit sans une ou plusieurs de ses
  propriétés facultatives, du plus complet au plus simple. Il omet les copies déjà présentes dans la liste et celles
  qui n’auraient pas de titre. Vous pouvez ensuite les modifier ou les supprimer.
- **Ajouter un gabarit** ajoute un gabarit. Les boutons d’un gabarit le dupliquent ou le suppriment. Un type compte au
  plus 100 gabarits : **Ajouter un gabarit** et **Générer les replis** s’arrêtent là.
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

Si le type n’a que des propriétés **Texte long** et **Oui/Non**, l’étape n’a aucun gabarit, et les items affichent
« Livre sans titre ». Ajoutez une propriété **Texte** ou **Nombre** au type pour donner un titre à ses items.

## Modifier un type d’item

Sur la carte du type :

- **Modifier** ouvre sa définition : noms, genre et slug. Renommer un type garde son slug : changez le slug vous-même au
  besoin.
- **Propriétés** ouvre ses propriétés : ajoutez-en, modifiez-les, supprimez-les ou réordonnez-les, puis sélectionnez
  **Enregistrer**. Rien ne change tant que vous n’enregistrez pas.
- **En-tête** ouvre son en-tête : modifiez-le comme l’explique [Configurer l’en-tête](#configurer-len-tête),
  puis sélectionnez **Enregistrer**.

### Supprimer une propriété utilisée dans l’en-tête

Quand vous supprimez une propriété que l’en-tête utilise, ou que vous changez son type pour **Texte long** ou
**Oui/Non**, qui ne peuvent faire partie ni d’un titre ni d’un sous-titre :

- Si la propriété forme à elle seule le titre d’un gabarit, Omnia refuse dans une petite boîte de dialogue qui nomme
  les gabarits. Sélectionnez **OK**, ajoutez une autre propriété à leur titre dans **En-tête**, puis réessayez.
- Sinon, la boîte de dialogue prévient que l’enregistrement retire aussi la propriété des gabarits où elle figure. Les
  gabarits qui deviennent identiques sont fusionnés.

Renommer une propriété, ou changer son slug, ne change pas l’en-tête.

### Supprimer une propriété utilisée par des items

Tant qu’au moins un item, dans la collection de n’importe qui, a une valeur pour une propriété, Omnia refuse de
supprimer la propriété ou de changer son type, puisque ces valeurs seraient perdues. Une petite boîte de dialogue
indique pourquoi, avec le nombre d’items, comme « La propriété Auteur ne peut pas être supprimée » et « 12 livres ont
une valeur pour elle. » Elle s’ouvre par-dessus la boîte de dialogue **Propriétés** quand vous supprimez la propriété,
et par-dessus celle de la propriété quand vous enregistrez un nouveau type. Sélectionnez **OK** pour la fermer : rien
ne change. Vous pouvez toujours renommer la propriété, ou changer son slug : les items gardent leurs valeurs.

Si quelqu’un donne une valeur à la propriété dans un item pendant que votre boîte de dialogue **Propriétés** est
ouverte, l’enregistrement est refusé dans le même genre de boîte de dialogue, intitulée « Les propriétés ne peuvent pas
être enregistrées ». Sélectionnez **OK**, puis **Annuler**, et rouvrez **Propriétés** : elle recompte les items.

## Réordonner les types d’items

Glissez une carte par sa poignée pour la déplacer. Le nouvel ordre est enregistré aussitôt.

## Supprimer un type d’item

Sélectionnez le bouton de suppression de la carte (la corbeille), puis **Supprimer**. Ses propriétés sont aussi
supprimées, tout comme ses items, dans la collection de chaque utilisateur : quand le type a des items, la
confirmation indique combien, comme « Ses propriétés seront aussi supprimées, ainsi que ses 12 livres. » C’est
irréversible.
