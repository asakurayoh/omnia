---
section: administration
order: 2
permission: manage entity types
---

# Gérer les types d’entités

Les types d’entités décrivent les personnes, les entreprises ou les lieux auxquels vos items se rapportent, comme des
auteurs ou des éditeurs. Ils se gèrent depuis **Types d’entités**, dans l’en-tête de l’application (sur un téléphone ou
une tablette, sous son bouton de menu, à gauche). Chaque type s’affiche sous forme de carte, avec son nom et son nombre
de propriétés. Pour savoir à quoi servent les types et les propriétés, voir [Types d’items, propriétés et
items](concepts.md#types-dentités-et-entités).

Chaque type a sa propre page, dans le menu **Entités** de l’en-tête, où tous les utilisateurs ajoutent et modifient ses
entités : voir [Ajouter et modifier des entités](entities.md).

## Créer un type d’entité

1. Sélectionnez **Nouveau type d’entité**, ou **Créer un type d’entité** s’il n’y en a encore aucun.
2. Remplissez la définition :
   - **Nom au singulier** et **Nom au pluriel**, comme `Auteur` et `Auteurs`. Omnia propose le pluriel; quand les règles
     du français et de l’anglais diffèrent, il propose les deux.
   - **Genre en français**, pour accorder les textes avec le nom, comme « Nouvel auteur ».
   - **Slug**, qui suit le pluriel tant que vous ne le changez pas. Il se compose de lettres minuscules et de chiffres,
     en mots reliés par un seul trait d’union, comme `maisons-edition`. Il est unique parmi les types d’entités, et
     forme l’adresse de la page du type, comme `/entities/auteurs`.
   - **Permettre une image**, pour que chaque entité du type puisse en avoir une, comme le portrait d’un auteur ou le
     logo d’un éditeur. L’option est désactivée au départ.
3. Sélectionnez **Propriétés →**. Si un autre type d’entité utilise déjà le slug, Omnia le signale à cette étape.
4. Ajoutez au moins une propriété : sélectionnez **Ajouter une propriété**, remplissez son **Libellé**, son **Type** et
   si elle est **Obligatoire**, puis sélectionnez **Ajouter**. Un **Texte** peut demander un ISBN ou un code-barres, et
   un **Nombre** peut avoir des limites. Les champs sont décrits dans [Types de propriétés](property-kinds.md). Glissez
   les propriétés par leur poignée pour les ordonner.
5. Sélectionnez **En-tête →**.
6. Vérifiez comment les entités de ce type seront nommées. Omnia propose un en-tête qui convient à la plupart des types;
   modifiez-le au besoin, comme l’explique [Configurer l’en-tête](#configurer-len-tête).
7. Sélectionnez **Disposition →**.
8. Choisissez les propriétés qu’affiche la carte d’une entité sous son en-tête, comme l’explique
   [Choisir les propriétés affichées](#choisir-les-propriétés-affichées). Toutes les propriétés commencent dans
   **Propriétés disponibles** : si vous les y laissez, les cartes n’affichent que leur en-tête.
9. Sélectionnez **Créer**.

Vous pouvez revenir d’une étape à tout moment sans perdre ce que vous avez rempli. Une propriété retirée quitte
l’en-tête et la carte; une propriété changée pour **Texte long**, **Oui/Non** ou **Lien** quitte seulement l’en-tête.
S’il ne reste aucun gabarit, l’en-tête proposé revient. Une propriété ajoutée va dans **Propriétés disponibles**.

## Configurer l’en-tête

L’en-tête nomme chaque entité : il détermine quelles propriétés forment son titre et son sous-titre. C’est une liste de
**gabarits** : Omnia utilise le premier dont toutes les propriétés ont une valeur, et les suivants prennent le relais
pour les entités auxquelles il manque des valeurs. Vous le configurez à la troisième étape de la
[création d’un type](#créer-un-type-dentité), ou plus tard avec **Configurer**, puis **En-tête**, sur sa carte.

Par exemple, des auteurs avec deux gabarits :

| Gabarit | Titre | Sous-titre | Frank Herbert s’affiche |
| --- | --- | --- | --- |
| 1 | Nom | Nationalité | Frank Herbert<br>Américain |
| 2 | Nom | | Frank Herbert |

Sans nationalité, il utiliserait le gabarit 2. Quand aucun gabarit ne peut servir, l’entité affiche « Auteur sans
titre ».

- **Ajouter une propriété**, dans le **Titre** ou le **Sous-titre** d’un gabarit, propose les propriétés **Texte** et
  **Nombre** que le gabarit n’utilise pas encore. Le titre en exige au moins une; le sous-titre peut rester vide.
- Glissez une propriété par sa poignée pour la réordonner, ou pour la déplacer vers l’autre zone du même gabarit.
  Sélectionnez son × pour la retirer.
- L’icône à curseurs d’une propriété ajoute du texte autour de sa valeur : un **Préfixe**, un **Suffixe**, ou les deux,
  comme `(` et `)` autour d’une année. Chacun contient au plus 20 caractères, espaces compris. Omnia met déjà une espace
  entre deux valeurs. Sous **Affichage**, **Secondaire** rend la valeur plus petite et plus pâle, avec son préfixe et
  son suffixe, dans la liste des entités et dans l’**Aperçu**; dans un sous-titre, déjà pâle, elle devient seulement
  plus petite. **Normal** est le choix par défaut.
- **Générer les replis** ajoute, après un gabarit, des copies de celui-ci sans une ou plusieurs de ses propriétés
  facultatives. **Ajouter un gabarit** en ajoute un vide. Les boutons d’un gabarit le dupliquent ou le suppriment. Un
  type compte au plus 100 gabarits. Glissez les gabarits par leur poignée : Omnia les essaie de haut en bas.
- **Position du sous-titre** place tous les sous-titres sous le titre, par défaut, ou au-dessus.
- **Aperçu** montre une entité avec des valeurs d’exemple. Cochez une propriété sous **Simuler vide** pour voir quel
  gabarit prend le relais sans elle.

Quand le dernier gabarit a une propriété facultative, un avertissement indique que certaines entités pourraient afficher
« Auteur sans titre » : générez ses replis, ou terminez la liste par un gabarit fait seulement de propriétés
obligatoires. Si le type n’a que des propriétés **Texte long**, **Oui/Non** et **Lien**, aucune ne peut servir de
titre : ajoutez une propriété **Texte** ou **Nombre**.

## Choisir les propriétés affichées

L’étape et la boîte de dialogue **Disposition** déterminent les propriétés qu’affiche la carte d’une entité sous son
en-tête, et leur ordre. Elles ont deux parties :

- **Propriétés disponibles**, d’abord : les propriétés que la carte n’affiche pas. Une propriété laissée là s’affiche
  quand même dans l’en-tête si un gabarit l’utilise.
- **Carte** : une carte avec une bande qui représente son en-tête, puis la liste des propriétés qu’elle affiche.

Glissez une propriété par sa poignée des **Propriétés disponibles** vers la carte, ou à l’inverse; glissez-la dans la
carte pour la réordonner. Au clavier, allez à sa poignée avec Tab, appuyez sur Espace ou Entrée pour la saisir,
déplacez-la avec les flèches haut et bas, puis appuyez sur Espace ou Entrée pour la déposer, ou sur Échap pour annuler.

La carte affiche les propriétés dans l’ordre de la liste, seulement celles qui ont une valeur. Un **Texte long** va sous
son libellé; les autres valeurs sont à côté du leur. Sélectionnez **Aperçu**, à droite de **Carte**, pour voir une carte
avec des valeurs d’exemple.

## Modifier un type d’entité

Sur la carte du type, **Modifier** ouvre sa définition : noms, genre, slug et image. Renommer un type garde son slug :
changez le slug vous-même au besoin. Un nouveau slug change l’adresse de la page du type : les liens vers l’ancienne ne
fonctionnent plus.

Vous pouvez activer ou désactiver **Permettre une image** en tout temps. La désactiver supprime les images des entités
du type. S’il y en a, Omnia indique d’abord combien : sélectionnez **Désactiver et supprimer** pour continuer, ou
**Annuler** pour revenir au formulaire. Les images supprimées ne peuvent pas être récupérées.

Le menu **Configurer** de la carte ouvre **Propriétés**, **En-tête** et **Disposition**, chacun dans sa boîte de
dialogue. Rien ne change tant que vous ne sélectionnez pas **Enregistrer**, qui reste inactif tant
que vous n’avez rien changé.

Une propriété pour laquelle des entités ont une valeur ne peut pas être supprimée ni changer de type : une petite boîte
de dialogue indique combien l’utilisent. Vous pouvez quand même la renommer.

Quand vous supprimez une propriété que l’en-tête utilise, ou que vous changez son type pour **Texte long**, **Oui/Non**
ou **Lien**, qui ne peuvent faire partie ni d’un titre ni d’un sous-titre :

- Si la propriété forme à elle seule le titre d’un gabarit, Omnia refuse dans une petite boîte de dialogue qui nomme les
  gabarits. Sélectionnez **OK**, ajoutez une autre propriété à leur titre dans **En-tête**, puis réessayez.
- Sinon, la boîte de dialogue prévient que l’enregistrement retire aussi la propriété des gabarits où elle figure. Les
  gabarits qui deviennent identiques sont fusionnés.

Un type d’item peut aussi afficher la propriété, dans son en-tête ou sur ses cartes, comme la nationalité d’un auteur
sous le titre d’un livre. Quand vous supprimez une telle propriété, ou changez son type pour **Texte long**, **Oui/Non**
ou **Lien**, Omnia nomme ces types d’items au moment d’enregistrer. Sélectionnez **Enregistrer et retirer** pour en
retirer aussi la propriété, ou **Annuler** pour revenir aux propriétés.

Une propriété supprimée quitte aussi la carte de l’entité. Une propriété renommée, ou dont le type change, y reste.

Changer l’en-tête, ou le format d’une propriété qui en fait partie, renomme aussitôt les entités du type, et leur liste
suit le nouvel ordre alphabétique. Les items qui les affichent suivent aussi.

## Réordonner les types d’entités

Glissez une carte par sa poignée pour la déplacer. Le nouvel ordre est enregistré aussitôt. Le menu
**Entités** le suit.

## Supprimer un type d’entité

Sélectionnez le bouton de suppression de la carte (la corbeille), puis **Supprimer**. Ses propriétés et ses
entités sont aussi supprimées, pour tous les utilisateurs : la confirmation indique combien d’entités partent avec lui.
C’est irréversible.

Si une propriété d’un type d’item mène au type d’entité, ou s’en sert pour la valeur de chaque entité, Omnia refuse :
une petite boîte de dialogue nomme les types d’items. Sélectionnez **OK**. Pour supprimer quand même le type, une
personne qui gère les types d’items doit d’abord changer ces propriétés :

- Quand une propriété mène au type, la supprimer, ou changer son **Type** ou son **Type d’entité**. Ce n’est possible
  qu’une fois qu’aucun item, dans la collection de n’importe qui, n’a de valeur pour elle.
- Quand une propriété s’en sert seulement pour la valeur de chaque entité, décocher **Associer une valeur à chaque
  entité**, ou changer le **Type de la valeur** ou son **Type d’entité**. C’est possible en tout temps, mais supprime
  les valeurs déjà remplies.

Une propriété partagée entre des types d’items peut aussi mener au type, ou s’en servir pour la valeur de chaque
entité, même si aucun d’eux n’a la propriété. Une personne qui gère les types d’items doit alors la modifier ou la
supprimer dans **Propriétés partagées**, sur la page **Types d’items**.
