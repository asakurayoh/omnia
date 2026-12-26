---
section: administration
order: 2
permission: manage entity types
---

# Gérer les types d’entités

Les types d’entités décrivent les personnes, les entreprises ou les lieux auxquels vos items se rapportent, comme des
auteurs ou des éditeurs. Ils se gèrent depuis **Types d’entités**, dans l’en-tête de l’application (sur un téléphone ou
une tablette, sous son bouton de menu, à droite). Chaque type s’affiche sous forme de carte, avec son nom et son nombre
de propriétés. Pour savoir à quoi servent les types et les propriétés, voir [Types d’items, propriétés et
items](concepts.md#types-dentités-et-entités).

Chaque type a sa propre page, que sa carte ouvre depuis **Entités**, dans l’en-tête. Tous les utilisateurs y ajoutent et
modifient ses entités : voir [Ajouter et modifier des entités](entities.md).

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
   - **Page dédiée**, pour que chaque entité du type ait [sa propre page](entities.md#ouvrir-la-page-dune-entité), avec
     ses propriétés et ce qui l’utilise. L’option est désactivée au départ.
3. Sélectionnez **Propriétés →**. Si un autre type d’entité utilise déjà le slug, Omnia le signale à cette étape.
4. Ajoutez au moins une propriété : sélectionnez **Ajouter une propriété**, remplissez son **Libellé**, son **Type** et
   si elle est **Obligatoire**, puis sélectionnez **Ajouter**. Un **Texte** peut demander un ISBN ou un code-barres, un
   **Nombre** peut avoir des limites, et une **Date** peut toujours être une année, un mois ou un jour. Une **Entité**
   demande aussi son **Type d’entité**. Les champs sont décrits dans [Types de propriétés](property-kinds.md). Glissez
   les propriétés par leur poignée pour les ordonner. **Règles de validation**, sous la liste, sert à ce qu’elles
   exigent les unes des autres : voir [Faire dépendre des propriétés les unes des
   autres](#faire-dépendre-des-propriétés-les-unes-des-autres).
5. Sélectionnez **En-tête →**.
6. Vérifiez comment les entités de ce type seront nommées. Omnia propose un en-tête qui convient à la plupart des types;
   modifiez-le au besoin, comme l’explique [Configurer l’en-tête](#configurer-len-tête).
7. Sélectionnez **Disposition →**.
8. Choisissez les propriétés qu’affiche la carte d’une entité sous son en-tête, comme l’explique
   [Choisir les propriétés affichées](#choisir-les-propriétés-affichées). Toutes les propriétés commencent dans
   **Propriétés disponibles** : si vous les y laissez, les cartes n’affichent que leur en-tête.
9. Sélectionnez **Créer**.

Vous pouvez revenir d’une étape à tout moment sans perdre ce que vous avez rempli. Une propriété retirée quitte
l’en-tête et la carte; une propriété changée pour **Texte long**, **Oui/Non**, **Lien** ou **Galerie** quitte seulement
l’en-tête. Les champs choisis pour une **Entité** partent quand son **Type d’entité** change. S’il ne reste aucun
gabarit, l’en-tête proposé revient. Une propriété ajoutée va dans **Propriétés disponibles**.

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

- **Ajouter une propriété**, dans le **Titre** ou le **Sous-titre** d’un gabarit, propose les propriétés **Texte**,
  **Nombre**, **Date** et **Entité** que le gabarit n’utilise pas encore, sauf une propriété **Entité** qui mène au type
  lui-même. Le titre en exige au moins une; le sous-titre peut rester vide.
- Glissez une propriété par sa poignée pour la réordonner, ou pour la déplacer vers l’autre zone du même gabarit.
  Sélectionnez son × pour la retirer.
- L’icône à curseurs d’une propriété ajoute du texte autour de sa valeur : un **Préfixe**, un **Suffixe**, ou les deux,
  comme `(` et `)` autour d’une année. Chacun contient au plus 20 caractères, espaces compris. Omnia met déjà une espace
  entre deux valeurs. Sous **Affichage**, **Secondaire** rend la valeur plus petite et plus pâle, avec son préfixe et
  son suffixe, dans la liste des entités et dans l’**Aperçu**; dans un sous-titre, déjà pâle, elle devient seulement
  plus petite. **Normal** est le choix par défaut.
- **Générer les replis** ajoute, après un gabarit, des copies de celui-ci sans une ou plusieurs de ses propriétés
  facultatives. **Ajouter un gabarit** en ajoute un vide, retiré à l’enregistrement s’il n’a toujours aucune propriété.
  Les boutons d’un gabarit le dupliquent ou le suppriment. Un type compte au plus 100 gabarits. Glissez les gabarits par
  leur poignée : Omnia les essaie de haut en bas.
- **Position du sous-titre** place tous les sous-titres sous le titre, par défaut, ou au-dessus.
- **Aperçu** montre une entité avec des valeurs d’exemple. Cochez une propriété sous **Simuler vide** pour voir quel
  gabarit prend le relais sans elle.
- Une propriété **Entité** affiche le titre de son entité, ou les champs que vous choisissez (voir [Lier des entités à
  d’autres entités](#lier-des-entités-à-dautres-entités)).

Quand le dernier gabarit a une propriété facultative, un avertissement indique que certaines entités pourraient afficher
« Auteur sans titre » : générez ses replis, ou terminez la liste par un gabarit fait seulement de propriétés
obligatoires. Si le type n’a que des propriétés **Texte long**, **Oui/Non**, **Lien** et **Galerie**, aucune ne peut
servir de titre : ajoutez une propriété **Texte**, **Nombre** ou **Date**, ou une **Entité** qui mène à un autre type.

## Faire dépendre des propriétés les unes des autres

**Obligatoire** exige une propriété à elle seule. Une **règle de validation** en lie plusieurs, comme un auteur qui doit
avoir un nom ou un pseudonyme.

1. Sur la carte du type, sélectionnez **Configurer**, puis **Propriétés**. Quand vous créez un type, vous y êtes à la
   deuxième étape.
2. Sous la liste, sélectionnez **Règles de validation**. Le nombre à côté indique combien le type en a, ou **Aucune**.
3. Sélectionnez **Ajouter une règle**, puis choisissez la **Règle** :

   | Règle | Ce qu’elle exige | Exemple |
   | --- | --- | --- |
   | **Au moins une** | Une ou plusieurs des propriétés cochées ont une valeur | Un nom ou un pseudonyme |
   | **Obligatoire quand** | Les propriétés cochées ont une valeur quand une autre remplit une condition | La date de décès, quand **Décès** est à **Oui** |
   | **Au plus une** | Pas plus d’une des propriétés cochées a une valeur | Une nationalité ou une note « inconnue », jamais les deux |
   | **En ordre** | Un **Nombre** n’en dépasse pas un autre. Ils peuvent être égaux, ou rester vides | La première année d’activité ne dépasse pas la dernière |

4. Remplissez le reste. Pour **Obligatoire quand**, choisissez la propriété sous **Quand**, puis sa **Condition** : **A
   une valeur** ou **N’a aucune valeur** et, pour un **Oui/Non**, **Est à Oui** ou **Est à Non**. La règle s’affiche en
   une phrase sous les champs.
5. Sélectionnez **Ajouter**. Dans la liste, le crayon modifie une règle et la corbeille la supprime. Un type a au plus
   100 règles.
6. Fermez la liste, puis sélectionnez **Enregistrer** dans **Propriétés** : les règles sont enregistrées avec les
   propriétés, et **Annuler** abandonne aussi leurs changements.

`0` et **Non** comptent comme une valeur, contrairement à **Non défini**. Une **Galerie** en a une dès qu’elle a une
image. Les règles s’appliquent partout où une entité est ajoutée, même depuis le formulaire d’un item. Une nouvelle
règle ne change aucune entité : celle qui ne la respecte pas devra être corrigée la prochaine fois que quelqu’un
l’enregistre. [Remplir les champs](my-collection.md#quand-des-champs-dépendent-les-uns-des-autres) montre ce que voient
les utilisateurs.

**Si le nom n’est plus obligatoire,** l’en-tête a besoin d’un gabarit pour chaque propriété qui peut le remplacer : avec
« un nom ou un pseudonyme », un gabarit dont le titre est **Nom**, puis un autre dont le titre est **Pseudonyme**.
Sinon, un auteur qui n’a qu’un pseudonyme s’affiche comme « Auteur sans titre ».

## Choisir ce qui trie les listes

Par défaut, les entités d’un type suivent leur titre, puis leur sous-titre, dans leur liste et quand quelqu’un en
choisit une dans un formulaire. Pour les trier autrement, comme des auteurs par nom de famille alors que les cartes
affichent « Frank Herbert », choisissez un titre de tri. Il sert seulement à trier : aucune carte ne l’affiche.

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
5. Sélectionnez **Enregistrer**. Les lignes sans propriété sont retirées, et les entités changent aussitôt de place.

La première ligne trie les entités, et chacune des suivantes départage celles qui sont encore égales. Une ligne ne
compte que si toutes ses propriétés ont une valeur; sinon, elle est ignorée. Quand aucune ligne n’est complète, l’entité
suit son titre, puis son sous-titre. Pour revenir à cet ordre pour toutes, sélectionnez **Titre, puis sous-titre**, puis
**Enregistrer**.

Vous pouvez utiliser les propriétés **Texte**, **Nombre**, **Date** et **Oui/Non**, même celles qui ne sont pas
**Triables**, ainsi qu’une **Entité** sans **Plusieurs valeurs**, qui compte par le titre de tri de son propre type.

Ce qui mène à ces entités suit aussi : des livres triés par leur auteur utilisent le titre de tri des auteurs. Comme un
titre, un titre de tri ne peut pas dépendre de lui-même : une propriété qui mène à des entités de son propre type n’est
pas proposée, et celle à cause de laquelle deux titres de tri auraient besoin l’un de l’autre est refusée, avec un
message qui la nomme.

## Lier des entités à d’autres entités

Une propriété peut lier les entités d’un type à celles d’un autre, comme un éditeur à son pays, ou à celles du même
type, comme un éditeur à celui qui le possède. Renommez le pays une seule fois, et tous les éditeurs suivent.

1. Sur la carte du type qui a besoin du lien, comme **Éditeurs**, sélectionnez **Configurer**, puis **Propriétés**.
2. Ajoutez une propriété de type **Entité**, et choisissez son **Type d’entité**, comme **Pays**. Créez d’abord ce type
   s’il n’existe pas.
3. Si une entité peut en avoir plus d’une, cochez **Plusieurs valeurs**. Vous pouvez alors [associer une
   valeur](property-kinds.md#une-valeur-pour-chaque-entité) à chacune, comme l’année depuis laquelle un éditeur est
   présent dans chaque pays.
4. Sélectionnez **Ajouter**, puis **Enregistrer**.

Pour l’afficher dans l’en-tête, comme « Royaume-Uni · Europe » sous Gollancz, ajoutez la propriété au **Sous-titre**,
puis sélectionnez son icône à curseurs. **Ajouter un champ** propose les propriétés **Texte**, **Nombre** et **Date** du
pays : choisissez son Nom, puis son Continent avec le préfixe `· `. Une entité affiche seulement les champs pour
lesquels elle a une valeur; si elle n’en a aucune, elle affiche son titre. Sur la carte, dans **Disposition**, l’icône à
curseurs fait de même.

Le titre d’une entité ne peut pas dépendre de lui-même :

- Une propriété qui mène à des entités de son propre type n’est pas proposée dans l’en-tête. Elle peut quand même être
  dans le formulaire et sur la carte. Elle ne peut pas être ajoutée pendant la création du type : ajoutez-la ensuite,
  dans **Propriétés**.
- Une propriété à cause de laquelle deux titres auraient besoin l’un de l’autre est refusée à l’enregistrement, avec un
  message qui la nomme. Par exemple, les éditeurs ne peuvent pas être nommés par leur pays si les pays sont nommés par
  un éditeur. Retirez l’une des deux propriétés de son **Titre** : un **Sous-titre** peut la garder.

Une propriété **Texte** n’est pas convertie. Pour remplacer un Pays saisi comme texte, ajoutez une propriété **Entité**,
avec un autre **Slug**. Dans chaque entité, choisissez le pays et videz le texte, puis supprimez la propriété **Texte**.
Si le texte est **Obligatoire**, décochez d’abord cette case.

## Choisir les propriétés affichées

L’étape et la boîte de dialogue **Disposition** déterminent les propriétés qu’affiche la carte d’une entité sous son
en-tête, et leur ordre. Sa [page dédiée](entities.md#ouvrir-la-page-dune-entité) affiche les mêmes ou, quand la carte
n’en a aucune, toutes celles qui ont une valeur. Elles ont deux parties :

- **Propriétés disponibles**, d’abord : les propriétés que la carte n’affiche pas. Une propriété laissée là s’affiche
  quand même dans l’en-tête si un gabarit l’utilise.
- **Carte** : une carte avec une bande qui représente son en-tête, puis la liste des propriétés qu’elle affiche.

Glissez une propriété par sa poignée des **Propriétés disponibles** vers la carte, ou à l’inverse; glissez-la dans la
carte pour la réordonner. Au clavier, allez à sa poignée avec Tab, appuyez sur Espace ou Entrée pour la saisir,
déplacez-la avec les flèches haut et bas, puis appuyez sur Espace ou Entrée pour la déposer, ou sur Échap pour annuler.

La carte affiche les propriétés dans l’ordre de la liste, seulement celles qui ont une valeur. Un **Texte long** et une
**Galerie** vont sous leur libellé; les autres valeurs sont à côté du leur. Sélectionnez **Aperçu**, à droite de
**Carte**, pour voir une carte avec des valeurs d’exemple.

## Modifier un type d’entité

Sur la carte du type, **Modifier** ouvre sa définition : noms, genre, slug, image et page dédiée. Renommer un type garde
son slug : changez le slug vous-même au besoin. Un nouveau slug change l’adresse de la page du type : les liens vers
l’ancienne ne fonctionnent plus.

Vous pouvez activer ou désactiver **Permettre une image** en tout temps. La désactiver supprime les images des entités
du type, mais pas celles de leurs galeries. Si des entités en ont une, Omnia indique d’abord combien d’images partent :
sélectionnez **Désactiver et supprimer** pour continuer, ou **Annuler** pour revenir au formulaire. Si ce nombre a
augmenté entre-temps, rien n’est enregistré et Omnia redemande une confirmation avec le nouveau. Les images supprimées
ne peuvent pas être récupérées.

Vous pouvez aussi activer ou désactiver **Page dédiée** en tout temps. La désactiver ne supprime rien : les pages des
entités, et les liens qui y mènent, reviennent quand vous la réactivez.

Le menu **Configurer** de la carte ouvre **Propriétés**, **En-tête**, **Titre de tri** et **Disposition**, chacun dans
sa boîte de dialogue. Rien ne change tant que vous ne sélectionnez pas **Enregistrer**, qui reste inactif tant que vous
n’avez rien changé.

Une propriété pour laquelle des entités ont une valeur ne peut pas être supprimée, sauf une **Galerie** (voir plus bas),
ni changer de **Type** ou de **Type d’entité** : une petite boîte de dialogue indique combien l’utilisent. Vous pouvez
quand même la renommer. **Plusieurs valeurs** ne peut pas non plus être décoché tant qu’une entité en a plus d’une, et
la **Précision** d’une **Date** ne peut pas être fixée tant que des entités ont des dates d’une autre précision.

Si vous décochez **Associer une valeur à chaque entité** ou **Plusieurs valeurs**, ou changez le **Type de la valeur**
ou son **Type d’entité**, les valeurs déjà remplies ne conviennent plus. Quand vous enregistrez les propriétés, Omnia
indique combien d’entités en ont : sélectionnez **Enregistrer et supprimer** pour supprimer ces valeurs, ou **Annuler**
pour revenir aux propriétés. Si ce nombre a augmenté entre-temps, rien n’est enregistré et Omnia redemande une
confirmation avec le nouveau. Les entités restent liées. Les valeurs supprimées ne peuvent pas être récupérées.

Vous pouvez supprimer une **Galerie** même quand des entités y ont des images. Quand vous enregistrez les propriétés,
Omnia indique combien d’images partent : sélectionnez **Enregistrer et supprimer** pour les supprimer, ou **Annuler**
pour revenir aux propriétés. Les images supprimées ne peuvent pas être récupérées.

Quand vous supprimez une propriété que l’en-tête utilise, ou la changez de sorte qu’elle ne peut plus faire partie d’un
titre ni d’un sous-titre, parce que son type devient **Texte long**, **Oui/Non**, **Lien** ou **Galerie**, ou parce
qu’elle mène maintenant à son propre type d’entité :

- Si la propriété forme à elle seule le titre d’un gabarit, Omnia refuse dans une petite boîte de dialogue qui nomme les
  gabarits. Sélectionnez **OK**, ajoutez une autre propriété à leur titre dans **En-tête**, puis réessayez.
- Sinon, la boîte de dialogue prévient que l’enregistrement retire aussi la propriété des gabarits où elle figure. Les
  gabarits qui deviennent identiques sont fusionnés.

Un type d’item, ou un autre type d’entité, peut aussi afficher la propriété, dans son en-tête ou sur ses cartes, comme
la nationalité d’un auteur sous le titre d’un livre. Quand vous supprimez une telle propriété, ou changez son type pour
un autre que **Texte**, **Nombre** ou **Date**, Omnia nomme ces types au moment d’enregistrer. Sélectionnez
**Enregistrer et retirer** pour en retirer aussi la propriété, ou **Annuler** pour revenir aux propriétés.

Une propriété que vous supprimez, ou changez pour un type qui ne convient pas, quitte aussi les [règles de
validation](#faire-dépendre-des-propriétés-les-unes-des-autres) qui la nomment. Une règle à qui il reste trop peu de
propriétés, ou qui n’a plus celle sous **Quand**, est supprimée. La boîte de dialogue vous prévient avant
l’enregistrement.

Une propriété supprimée quitte aussi la carte de l’entité. Une propriété renommée, ou dont le type change, y reste.

Une propriété quitte le titre de tri quand vous la supprimez, changez son type pour **Texte long**, **Lien** ou
**Galerie**, cochez **Plusieurs valeurs** ou la faites mener à son propre type d’entité. La boîte de dialogue vous
prévient avant l’enregistrement.

Changer l’en-tête, ou le format d’une propriété qui en fait partie, renomme aussitôt les entités du type, et leur liste
suit leurs nouveaux titres, sauf si un [titre de tri](#choisir-ce-qui-trie-les-listes) l’ordonne autrement. Les items et
les autres entités qui les affichent suivent aussi.

## Réordonner les types d’entités

Glissez une carte par sa poignée pour la déplacer. Le nouvel ordre est enregistré aussitôt. La page
**Entités** le suit.

## Supprimer un type d’entité

Sélectionnez le bouton de suppression de la carte (la corbeille), puis **Supprimer**. Ses propriétés et ses
entités sont aussi supprimées, pour tous les utilisateurs : la confirmation indique combien d’entités partent avec lui.
C’est irréversible.

Si une propriété d’un type d’item ou d’un autre type d’entité y mène, ou s’en sert pour la valeur de chaque entité,
Omnia refuse : une petite boîte de dialogue nomme ces types. Une propriété du type lui-même ne compte pas. Sélectionnez
**OK**. Pour supprimer quand même le type, une personne qui gère ces types doit d’abord changer ces propriétés :

- Quand une propriété mène au type, la supprimer, ou changer son **Type** ou son **Type d’entité**. Ce n’est possible
  qu’une fois qu’aucun item, dans la collection de n’importe qui, ni aucune entité n’a de valeur pour elle.
- Quand une propriété s’en sert seulement pour la valeur de chaque entité, décocher **Associer une valeur à chaque
  entité**, ou changer le **Type de la valeur** ou son **Type d’entité**. C’est possible en tout temps, mais supprime
  les valeurs déjà remplies.

Une propriété partagée entre des types d’items peut aussi mener au type, ou s’en servir pour la valeur de chaque
entité, même si aucun d’eux n’a la propriété. Une personne qui gère les types d’items doit alors la modifier ou la
supprimer dans **Propriétés partagées**, sur la page **Types d’items**.
