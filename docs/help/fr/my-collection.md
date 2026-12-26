---
section: using
order: 5
---

# Gérer sa collection

Votre collection, c’est l’ensemble de vos items : les livres, les disques ou tout ce que vous collectionnez, chacun
décrit par les propriétés de son type d’item. Ouvrez-la depuis **Ma collection**, dans l’en-tête de l’application (sur
un téléphone ou une tablette, sous son bouton de menu, à droite); c’est aussi la page où vous arrivez à la connexion.
Les autres utilisateurs ne voient pas votre collection et ne peuvent pas la modifier; les administrateurs qui consultent
le journal d’activité voient ce que vous ajoutez, modifiez et supprimez. Pour savoir ce que sont les types d’items et
les propriétés, voir [Types d’items, propriétés et items](concepts.md).

## Avant votre premier item

Chaque item appartient à un type d’item. Tant qu’il n’y en a aucun, **Ma collection** l’indique. Si vous gérez les
types d’items, sélectionnez **Créer un type d’item**; sinon, demandez à un administrateur d’en créer un.

## Voir les items d’un seul type

Chaque type d’item a sa propre page, avec seulement vos items de ce type. Le nombre à côté de son nom indique combien
vous en avez.

- Sur un ordinateur, ouvrez **Ma collection**, puis sélectionnez un onglet sous l’en-tête, comme **Livres**. Quand il y
  a trop d’onglets pour la largeur, faites-les défiler de côté.
- Sur un téléphone ou une tablette, sélectionnez le bouton de menu, à droite de l’en-tête, puis le type sous **Ma
  collection**.

**Tout**, ou **Ma collection** dans le menu d’un téléphone ou d’une tablette, revient à l’ensemble de vos items. Tant
que vous n’avez aucun item d’un type, sa page l’indique, comme « Aucun livre pour l’instant », avec le bouton pour en
ajouter un.

## Voir les items d’un auteur ou d’une autre entité

1. Ouvrez la liste de l’entité, comme **Auteurs**, depuis le menu **Entités** (voir [Ouvrir une liste
   d’entités](entities.md#ouvrir-une-liste-dentités)).
2. Dans la colonne **Items**, sélectionnez le nombre sur sa ligne. **Aucun** ne se sélectionne pas : aucun de vos items
   n’utilise cette entité.
3. Si [la page de l’entité](entities.md#ouvrir-la-page-dune-entité) s’ouvre, vos items sont sous ses propriétés. Pour
   les trier ou en sélectionner plusieurs, sélectionnez **Voir dans Ma collection**.

**Ma collection** affiche alors seulement ces items, de tous les types, avec l’entité sous le titre, comme « Auteur :
Frank Herbert ». Sélectionnez le × à côté pour revoir toute votre collection.

Sous **Tout**, vous pouvez aussi sélectionner le nom de l’entité sur une carte (voir [Suivre un auteur ou une autre
entité](#suivre-un-auteur-ou-une-autre-entité)).

Si vous ajoutez ou copiez un item à partir de là, vous revenez à toute votre collection. Quand plus aucun de vos items
n’utilise l’entité, la page indique « Aucun item correspondant » : sélectionnez **Afficher toute la collection**.

## Ajouter un item

1. Sur la page d’un type, sélectionnez son bouton, comme **Ajouter un livre** : son formulaire s’ouvre aussitôt. Sous
   **Tout**, sélectionnez **Ajouter un item**. Dès qu’il y a des items, le bouton se trouve à droite du titre de la page.
2. Sous **Tout**, s’il y a plusieurs types d’items, choisissez le type du nouvel item. Avec un seul type, le formulaire
   s’ouvre aussitôt.
3. Remplissez le formulaire, qui porte le nom du type, comme « Nouveau livre » ou « Nouvel album ». Il a un champ par
   propriété du type, dans l’ordre du type. Un champ dont le libellé est suivi d’un `*` exige une valeur; les
   autres peuvent rester vides.
4. Au besoin, [ajoutez une image](#ajouter-une-image), comme la couverture d’un livre.
5. Sélectionnez **Ajouter**.

Un message le confirme, comme « Livre **Dune** ajouté. », et la liste s’ouvre à la page où se trouve l’item : la page de
son type, ou **Tout** si vous l’avez ajouté de là. Le nouvel item est en haut, sauf si vous avez choisi [un autre
ordre](#trier-une-liste).

### Ajouter plusieurs items de suite

Pour garder le formulaire ouvert pour l’item suivant, sélectionnez plutôt la flèche à côté de **Ajouter**, puis :

- **Ajouter et en créer un autre** (ou **une autre**, selon le type) : l’item est ajouté, et le formulaire s’ouvre de
  nouveau, vide.
- **Ajouter et copier** : l’item est ajouté, et le formulaire s’ouvre de nouveau avec les mêmes valeurs et la même
  image, comme la [copie](#copier-un-item) de l’item que vous venez d’ajouter. Le texte du premier champ est
  sélectionné : tapez pour le remplacer. C’est pratique pour les tomes d’une série.

Pour terminer, sélectionnez **Ajouter** pour le dernier item, ou **Annuler** s’il n’y a plus rien à ajouter : les items
déjà ajoutés restent dans votre collection.

## Remplir les champs

Chaque champ dépend du type de sa propriété :

| Type de propriété | Champ | Ce qu’il accepte |
| --- | --- | --- |
| **Texte** | Une ligne | Jusqu’à 255 caractères, ou un numéro comme un ISBN ou un code-barres quand la propriété en demande un |
| **Texte long** | Une zone pour des paragraphes | Toute longueur. Les sauts de ligne sont conservés |
| **Nombre** | Un nombre | Un nombre entier, comme `1965` : pas de décimales |
| **Date** | Un bouton qui ouvre le choix de la date | Une année, un mois ou un jour, ou seulement ce que la propriété demande (voir [Choisir une date](#choisir-une-date)) |
| **Lien** | **Adresse** et **Texte à afficher** | Une adresse `http` ou `https` d’au plus 2048 caractères, et un texte facultatif d’au plus 255 (voir [Ajouter une adresse web](#ajouter-une-adresse-web)) |
| **Galerie** | Les images, puis une case **Ajouter** | Plusieurs images, jusqu’au nombre indiqué à côté du nom de la propriété (voir [Ajouter plusieurs images](#ajouter-plusieurs-images)) |
| **Entité** | Une liste de choix, avec un bouton **+** | Une entité, ou plusieurs quand la propriété le permet (voir [Choisir un auteur, un éditeur ou une autre entité](#choisir-un-auteur-un-éditeur-ou-une-autre-entité)) |
| **Item** | Une liste de choix | Un autre de vos items, ou plusieurs quand la propriété le permet (voir [Lier un item à d’autres](#lier-un-item-à-dautres)) |
| **Oui/Non** | **Non défini**, **Oui** et **Non** | Laissez **Non défini** quand la propriété ne s’applique pas ou que vous ne savez pas. Quand la propriété est obligatoire, seuls **Oui** et **Non** sont proposés, et il faut en choisir un |

Une propriété peut aussi demander une certaine longueur, ou un nombre entre deux limites, comme une année entre 1450 et
2100. Un ISBN ou un code-barres peut s’écrire avec ou sans espaces et traits d’union : Omnia l’affiche à sa façon.

### Quand des champs dépendent les uns des autres

Les administrateurs peuvent lier plusieurs propriétés, comme un livre qui doit avoir un titre ou une série. Le `*` suit
alors ce que vous remplissez : **Titre** et **Série** l’ont tous deux tant qu’ils sont vides, et le perdent dès que l’un
d’eux a une valeur. Un autre champ peut le recevoir à cause d’un choix que vous avez fait, comme une note dès que **Lu**
est à **Oui**.

Quand vous enregistrez et qu’il manque une valeur, ou que des valeurs ne vont pas ensemble, le formulaire va à la
première erreur :

- un message sous un champ, comme « Obligatoire quand Lu est à Oui. », concerne ce champ seulement;
- un message dans la boîte rouge du haut, comme « Entrez une valeur pour Titre ou Série. », concerne plusieurs champs,
  qui sont rouges aussi. En changer un efface le message.

`0` et **Non** comptent comme une valeur. **Non défini** n’en est pas une.

### Choisir une date

Vous n’avez pas besoin de la date complète : une année suffit, ou un mois et son année.

1. Sélectionnez le champ, qui montre la date choisie ou indique **Choisir une date**, ou bien **Choisir une année** ou
   **Choisir un mois** quand la propriété demande seulement l’année ou le mois.
2. Sélectionnez **Année**, **Mois** ou **Jour**, selon ce que vous savez de la date. Ces boutons n’y sont pas quand la
   propriété demande toujours la même précision.
3. Pour **Année**, sélectionnez l’année. Pour **Mois** ou **Jour**, sélectionnez l’année en haut pour en choisir une
   autre et, pour **Jour**, le mois à côté. Les flèches mènent au mois, à l’année ou aux 12 années d’avant et d’après.
4. Pour **Mois**, sélectionnez ensuite le mois. Pour **Jour**, sélectionnez le jour.

Vous pouvez aussi taper l’année, dans la case au-dessus des années : toute année de 1 à 9999, comme 476. Appuyez ensuite
sur Entrée ou, si le clavier de votre téléphone n’a pas cette touche, sélectionnez l’année sous la case : les années
affichées suivent ce que vous tapez à partir du troisième chiffre.

La date est choisie, et le choix se referme, dès que vous en sélectionnez la dernière partie. Pour vider le champ,
sélectionnez le **×** à sa droite.

### Ajouter une adresse web

Une propriété **Lien** a deux champs, côte à côte, ou l’un sous l’autre sur un téléphone :

- **Adresse** : l’adresse de la page, comme `https://example.com`. Si vous omettez `https://` devant un domaine,
  comme dans `example.com/page`, Omnia l’ajoute. Une adresse d’un autre type que `http` ou `https`, comme `mailto:`, est
  refusée, tout comme celle qui contient un nom d’utilisateur ou un mot de passe.
- **Texte à afficher** : ce que la carte montre à la place de l’adresse, comme « Page de l’éditeur ». Sans lui, la carte
  montre le domaine du site, comme « example.com ».

### Corriger une valeur refusée

Quand une valeur est refusée, la raison s’affiche sous son champ, ou sous sa ligne dans une liste d’entités. Quand elle
concerne [plusieurs champs](#quand-des-champs-dépendent-les-uns-des-autres), elle est en haut du formulaire. Corrigez la
valeur, puis enregistrez de nouveau.

Un ISBN ou un code-barres est refusé quand il n’a pas le bon nombre de chiffres, ou quand son dernier chiffre ne
correspond pas aux autres : c’est souvent une faute de frappe. Si c’est vraiment ce qui est imprimé sur votre item,
cochez **Enregistrer malgré l’erreur**, sous le message, puis enregistrez : la carte l’affiche tel que vous l’avez
écrit. Aucune autre erreur ne peut être ignorée.

Une valeur acceptée auparavant peut être refusée plus tard, quand un administrateur change la propriété. Elle reste dans
l’item tant que vous ne l’enregistrez pas de nouveau : il faut alors la corriger. Un ISBN ou un code-barres peut rester
tel quel, car **Enregistrer malgré l’erreur** est déjà coché.

## Ajouter une image

Un item peut avoir une image, comme la couverture d’un livre ou une photo que vous avez prise. Elle est toujours
facultative. Dans le formulaire, elle se trouve à gauche des champs, ou au-dessus sur un téléphone.

1. Glissez une image n’importe où sur le formulaire, ou sélectionnez la boîte en pointillés pour en choisir une. Sur un
   téléphone ou une tablette, sélectionnez **Choisir une image**.
2. L’image s’affiche aussitôt. Rien n’est enregistré tant que vous n’avez pas sélectionné **Ajouter** ou
   **Enregistrer**.

Omnia accepte les images JPEG, PNG, WebP et AVIF, jusqu’à 10 Mo et 64 millions de pixels, mais pas un AVIF animé. Quand
un fichier est refusé, la raison s’affiche sous l’image, et l’image déjà là reste en place. Certains fichiers endommagés
ne sont refusés qu’au moment de sélectionner **Ajouter** ou **Enregistrer** : choisissez-en un autre, ou annulez.

Pour changer d’image, glissez-en une autre n’importe où sur le formulaire, ou sélectionnez **Remplacer l’image** (les
deux flèches). Pour l’enlever, sélectionnez **Retirer l’image** (la corbeille). **Annuler** laisse l’item comme il
était.

Quand vous remplacez ou retirez l’image qu’un item avait déjà, vous pouvez la retrouver avant d’enregistrer :
sélectionnez **Remettre l’image précédente** (la flèche courbée). Cela fonctionne même après plusieurs remplacements, et
les autres champs gardent ce que vous avez écrit.

Vous seul pouvez voir les images de vos items. Omnia garde le fichier tel que vous l’avez envoyé, avec ce qu’il peut
contenir, comme le lieu où une photo a été prise, mais n’affiche que des copies plus petites, sans ces renseignements.

### Ajouter plusieurs images

Quand un type d’item a une propriété **Galerie**, comme **Photos**, son formulaire a une place pour plusieurs images, à
part de celle de l’item. Le nombre à côté de son nom, comme « 5 de 10 », indique combien elle en a et combien elle peut
en avoir.

1. Sélectionnez **Ajouter**, puis choisissez une ou plusieurs images. Sur un ordinateur, vous pouvez aussi les déposer
   sur la galerie : déposée ailleurs sur le formulaire, une image devient celle de l’item.
2. Chaque image est envoyée dès que vous la choisissez, avec une barre qui montre sa progression. **Ajouter** et
   **Enregistrer** attendent la dernière.
3. Pour changer l’ordre, glissez une image à sa place. Sur un écran tactile, maintenez-la d’abord, puis glissez. Au
   clavier, allez à une image avec Tab, appuyez sur Espace ou Entrée pour la saisir, déplacez-la avec les flèches, puis
   appuyez sur Espace ou Entrée pour la déposer, ou sur Échap pour annuler.
4. Pour retirer une image, sélectionnez son ×.

Rien ne change dans l’item tant que vous n’avez pas sélectionné **Ajouter** ou **Enregistrer**. Quand une image est
refusée, un message sous la galerie la nomme et dit pourquoi, et les autres sont ajoutées. Les images au-delà du maximum
sont refusées de la même façon. Les images acceptées sont les mêmes que pour [celle de l’item](#ajouter-une-image).

Si vous laissez le formulaire ouvert plus d’une journée, les images ajoutées peuvent ne plus être là au moment
d’enregistrer : retirez celles qui sont marquées en rouge, puis ajoutez-les de nouveau.

## Choisir un auteur, un éditeur ou une autre entité

Certains champs lient l’item à des [entités](entities.md), comme les auteurs d’un livre. Tout le monde les partage :
vous les choisissez donc dans une liste, plutôt que de les taper. Le formulaire d’une entité fonctionne de la même
façon, comme celui d’un éditeur pour son pays.

1. Sélectionnez le champ : sa liste s’ouvre, dans le même ordre qu’une liste triée par **Titre**, alphabétique
   d’habitude. Une précision en gris, comme « Américain », distingue deux personnes du même nom.
2. Pour chercher, tapez une partie du nom. Les majuscules et les accents ne comptent pas : « elisa » trouve « Élisabeth
   Vonarburg ». Un nom qui contient un ISBN se trouve aussi par ses seuls chiffres. La liste en montre 20 au plus : si
   la vôtre n’y est pas, tapez une plus grande partie de son nom.
3. Sélectionnez l’entité voulue.

Dans un champ qui n’en accepte qu’une, en choisir une autre la remplace, et × la retire. Dans un champ qui en accepte
plusieurs, la recherche ajoute une ligne pour chaque entité choisie, dans l’ordre où vous les ajoutez. Pour remplacer
l’entité d’une ligne, sélectionnez-la et choisissez-en une autre; pour retirer la ligne, sélectionnez le × à sa droite.

Au clavier, parcourez la liste avec les flèches haut et bas, appuyez sur Entrée pour choisir, et sur Échap pour fermer
la liste.

### Remplir la valeur de chaque entité

Certains champs demandent une précision sur chaque entité, comme le rôle de chaque acteur dans un film. Remplissez-la à
côté de l’entité, ou en dessous sur un téléphone. Après avoir choisi une entité, vous pouvez taper sa valeur aussitôt.

Pour un acteur qui a deux rôles, ajoutez-le deux fois, avec un rôle par ligne. Dans ces champs seulement, une entité
peut être là plusieurs fois. La carte l’affiche alors une seule fois, avec toutes ses valeurs : « Keanu Reeves (Neo,
Thomas Anderson) ».

### Ajouter une entité qui manque

1. Sélectionnez le bouton **+**, à droite du champ. Si vous avez tapé un nom dans la recherche, il est déjà rempli.
2. Remplissez le formulaire, puis sélectionnez **Ajouter**. Si le nom existe déjà, Omnia demande une confirmation avant
   d’en ajouter une autre.

La nouvelle entité est choisie dans votre item, et tout le monde peut maintenant l’utiliser. **Annuler** revient à votre
item. Dans les deux cas, le formulaire de l’item garde ce que vous y avez rempli.

Le formulaire de la nouvelle entité peut aussi avoir un **+**, comme celui d’un éditeur pour son pays. Le formulaire
suivant n’en a pas : pour ajouter ce qu’il lui faut, passez d’abord par la page **Entités**.

## Lier un item à d’autres

Quand le type d’item a une propriété pour cela, comme **Suite de**, vous pouvez lier un item à d’autres de votre
collection.

1. Dans le formulaire de l’item, sélectionnez le champ, puis tapez une partie du titre de l’autre item. Seuls vos
   propres items s’affichent, ceux que la propriété accepte. Quand elle accepte plusieurs types, chacun indique le sien,
   comme « Dune · Film ».
2. Sélectionnez l’item. Quand la propriété en accepte plusieurs, il se place sur une ligne sous la recherche, et vous
   pouvez en choisir un autre. Le × d’une ligne le retire.
3. Sélectionnez **Ajouter** ou **Enregistrer**.

Il n’y a pas de bouton **+** : ajoutez d’abord l’autre item à votre collection.

Certains liens s’affichent sur les deux items. Le formulaire peut alors avoir deux champs, l’un après l’autre, comme
**Suite de** et **Suivi de** : remplissez celui qui décrit cet item. Indiquer que « Le Messie de Dune » est la suite de
« Dune » indique aussi que « Dune » est suivi du « Messie de Dune », et retirer le lien d’un côté le retire de l’autre.

Si les formulaires des deux items sont ouverts en même temps, le dernier que vous enregistrez décide s’ils sont liés.

## Consulter sa collection

Les items s’affichent une carte chacun, à partir du dernier ajouté, sauf si vous [triez la liste](#trier-une-liste)
autrement. Pour parcourir plutôt vos images, [affichez-les en grille](#afficher-vos-items-en-grille). Une carte montre :

- l’image de l’item, entière, à gauche, ou un rectangle gris s’il n’en a pas;
- le titre de l’item, souvent avec un sous-titre, comme « Dune » avec « Frank Herbert (1965) » en dessous. Le type
  d’item choisit les propriétés qui les forment, et laisse de côté celles qui sont vides; quand il n’a rien à afficher,
  la carte indique « Livre sans titre »;
- le nom de son type d’item, comme **Livre**, à côté du titre, sous **Tout** seulement;
- en dessous, les propriétés que son type d’item place sur la carte, chacune avec son libellé : deux colonnes côte à
  côte, comme « Éditeur : Chilton Books » et « Lu : Oui », puis les valeurs plus longues en pleine largeur, comme un
  résumé, le libellé au-dessus. Les propriétés vides sont masquées, y compris un Oui/Non laissé à **Non défini**. Sur un
  téléphone, les colonnes s’empilent;
- les images d’une galerie, sur une seule rangée, au bout de laquelle un nombre comme **+6** compte celles qui n’y
  entrent pas. Sélectionnez-le pour toutes les afficher sur place.

Pour voir une image en plus grand, [sélectionnez-la](#voir-une-image-en-plus-grand). Pour voir un item seul, [ouvrez sa
page](#ouvrir-la-page-dun-item).

Un auteur ou un éditeur qui est une entité s’affiche sous son nom actuel : quand quelqu’un le renomme, vos cartes
suivent. S’il y en a plusieurs, des virgules les séparent, comme « Terry Pratchett, Neil Gaiman (1990) ». La carte peut
aussi montrer d’autres détails d’une entité, comme « Terry Pratchett · Britannique », qui suivent également ses
modifications. La valeur remplie pour une entité la suit entre parenthèses, sauf dans le titre et le sous-titre; un
Oui/Non affiche son libellé quand il vaut **Oui**, et rien autrement.

Une date s’affiche en mots, avec la précision entrée, sans plus : « 1965 », « août 1965 » ou « 1er août 1965 ».

Une adresse web s’affiche comme un lien, avec une icône qui indique qu’elle s’ouvre dans un nouvel onglet. Quand elle a
son propre texte, sur un ordinateur, placez le pointeur dessus ou allez-y avec Tab pour voir le domaine où elle mène
vraiment.

Un ISBN s’affiche avec des traits d’union, comme « 978-2-07-036822-8 », ou sans aucun quand l’Agence internationale de
l’ISBN ne l’a pas attribué à un éditeur. Copié depuis les propriétés d’une carte, il ne donne que ses chiffres, prêts à
coller dans une recherche; copié depuis un titre ou un sous-titre, il garde ses traits d’union.

Les propriétés qu’affiche une carte, et leur emplacement, forment la disposition de la carte du type d’item, que les
administrateurs choisissent sous **Types d’items**. Un type dont la disposition ne place rien n’affiche que le titre et
le sous-titre.

**Tout** et la page de chaque type affichent 30 items à la fois. Quand il y en a davantage, **Précédent** et
**Suivant**, sous la dernière carte, permettent de passer d’une page à l’autre. La page figure dans l’adresse : vous
pouvez donc la recharger ou l’ajouter à vos favoris.

Pour voir votre collection en chiffres, comme les auteurs qui reviennent le plus, ouvrez ses
[statistiques](statistics.md).

Pour trouver certains items d’un type, [filtrez sa liste](#filtrer-une-liste). Pour trouver ceux d’un auteur, de tous
les types, voyez [ses items](#voir-les-items-dun-auteur-ou-dune-autre-entité).

Les titres des items [liés à celui-ci](#lier-un-item-à-dautres) sont des liens soulignés en pointillé : sélectionnez-en
un pour ouvrir sa [page](#ouvrir-la-page-dun-item).

### Afficher vos items en grille

Deux icônes jointes passent de **Liste**, les cartes, à **Grille**, les images avec le titre sous chacune. Elles se
trouvent à droite du titre de la page sur un ordinateur, et à droite de l’ordre sur un téléphone ou une tablette.

La grille a les mêmes items, les mêmes filtres, le même ordre et les mêmes pages que la liste. Un item sans image a un
rectangle gris. Sélectionnez un item pour [ouvrir sa page](#ouvrir-la-page-dun-item), où vous pouvez le modifier ou le
supprimer.

Omnia retient votre choix pour chaque liste, sur tous vos appareils. **Tout** et la page de chaque type peuvent
différer. Les listes d’entités n’ont pas de grille.

### Voir une image en plus grand

Sélectionnez l’image d’une carte, ou une image d’une galerie : elle s’ouvre par-dessus la page, avec le titre de l’item
ou de l’entité en dessous. Cela fonctionne aussi sur [la page d’un item](#ouvrir-la-page-dun-item) et sur celle d’une
entité. Dans la grille, sélectionner une image ouvre plutôt la page de l’item.

- **Pour en voir une autre,** utilisez les flèches à l’écran, les touches fléchées gauche et droite, ou balayez un écran
  tactile. Depuis une carte, on parcourt les images des items de la page de la liste. Depuis une galerie, on reste dans
  celle-ci, et le numéro sous l’image indique où vous en êtes, comme « Photos · 2 de 10 ». L’image de la page d’un item
  ou d’une entité est seule.
- **Pour la fermer,** appuyez sur Échap, ou sélectionnez le × ou n’importe où hors de l’image.

### Suivre un auteur ou une autre entité

Sur les cartes, un nom souligné en pointillé est un lien, d’habitude vers les items qui l’ont en commun.
Sélectionnez-le :

- **Sur la page d’un type,** comme **Livres**, la liste ne garde que les items qui ont cet auteur, cet éditeur ou cette
  autre entité. Ce filtre remplace ceux que vous aviez. Le nom est un lien quand la page a un filtre pour sa propriété.
- **Sous Tout,** la liste ne garde que les items, de tous les types, qui l’utilisent. Le nom est un lien quand sa
  propriété est partagée entre des types d’items.
- **Partout ailleurs,** il ouvre [la page de l’entité](entities.md#ouvrir-la-page-dune-entité). Le nom est un lien quand
  l’entité a une page.

Dans une liste, l’[ordre](#trier-une-liste) reste le même. Pour revoir toute la liste, sélectionnez **Tout effacer** ou,
sous **Tout**, le × à côté du nom, sous le titre.

## Ouvrir la page d’un item

Chaque item a sa propre page, avec son image en plus grand et les mêmes propriétés que sur sa carte. Une galerie y
montre toutes ses images, en plus grand aussi.

1. Sur la carte de l’item, sélectionnez le bouton d’ouverture (les deux flèches), en bas à droite, avant l’horloge. Dans
   [la grille](#afficher-vos-items-en-grille), sélectionnez l’item lui-même.
2. Pour revenir, sélectionnez le nom de la liste au-dessus de l’image, comme **‹ Livres**. Vous retrouvez la liste comme
   vous l’aviez laissée, avec ses filtres, son ordre et sa page.

Au bas de la page, vous pouvez [modifier l’item](#modifier-un-item), voir [son
historique](#voir-lhistorique-dun-item) ou [le supprimer](#supprimer-un-item). À côté figure le jour où vous l’avez
ajouté et, si c’est un autre jour, celui où vous l’avez modifié pour la dernière fois. Pour [copier
l’item](#copier-un-item), revenez à sa carte.

Vous pouvez ajouter la page à vos favoris : son adresse reste la même quand le titre change. Ouverte depuis un favori,
elle ramène à la liste de son type. Vous seul pouvez ouvrir les pages de vos items.

## Trier une liste

Vous pouvez trier toutes les listes : **Tout**, la page d’un type d’item et la page d’un type d’entité, comme
**Auteurs**.

- **Sur un ordinateur,** utilisez **Trier par**, à droite de la liste : choisissez le critère de tri, puis l’ordre à
  côté.
- **Sur un téléphone ou une tablette,** sélectionnez l’ordre affiché sous le titre, comme **Date d’ajout, récent**, puis
  un autre, comme **Titre, A à Z**.

La liste change aussitôt et revient à sa première page.

| Trier par | Ordres |
| --- | --- |
| **Date d’ajout** | **Récent** ou **Ancien** en premier |
| **Titre** | **A à Z** ou **Z à A**. Les items de même titre suivent leur sous-titre. Les administrateurs peuvent choisir un autre ordre pour un type, comme la série, puis le tome |
| Un **Texte** ou une **Entité** | **A à Z** ou **Z à A**. Une entité compte comme dans sa propre liste triée par **Titre** |
| Un **Nombre** | **0 à 9** ou **9 à 0** |
| Une **Date** | **Récent** ou **Ancien** en premier |
| Un **Oui/Non** | **Oui** ou **Non** en premier |

**Date d’ajout** et **Titre** sont toujours là. La page d’un type a aussi les propriétés que les administrateurs ont
choisi de rendre triables, comme **Année**. **Tout** ne les a pas, car les types n’ont pas les mêmes propriétés. Les
majuscules et les accents ne comptent pas, les nombres dans un texte sont en ordre, comme « Dune, Tome 9 » puis « Dune,
Tome 11 », et ce qui n’a pas de valeur vient toujours à la fin.

Omnia retient votre choix pour chaque liste, sur tous vos appareils. Il n’appartient qu’à vous : les autres utilisateurs
gardent leur propre ordre. L’ordre figure aussi dans l’adresse : la personne qui ouvre cette adresse voit la liste dans
cet ordre, et garde le sien pour la prochaine fois.

## Filtrer une liste

La page d’un type d’item a un filtre pour chaque propriété que les administrateurs ont choisi de rendre filtrable :
habituellement toutes, sauf les **Texte long**, les **Lien** et les **Galerie**. Une propriété **Item** n’a jamais de
filtre. Sans aucun filtre, la page n’a pas de **Filtres**. **Tout** n’en a jamais, car les types n’ont pas les mêmes
propriétés.

1. Ouvrez [la page d’un type](#voir-les-items-dun-seul-type), comme **Livres**. Sur un ordinateur, les filtres sont à
   droite de la liste. Sur un téléphone ou une tablette, sélectionnez **Filtres**, sous le titre : ils s’ouvrent dans un
   panneau.
2. Remplissez un ou plusieurs filtres. La liste change aussitôt, et garde les items qui correspondent à tous :

   | Propriété | Filtre |
   | --- | --- |
   | **Texte**, **Texte long** | Une partie du texte; les majuscules et les accents ne comptent pas |
   | **Nombre** | **Exactement** un nombre, ou **Entre** deux. Choisissez à côté du nom de la propriété. Avec **Entre**, vous pouvez laisser un côté vide, comme à partir de 2000 |
   | **Date** | **Exactement** une date, ou **Entre** deux. Choisissez à côté du nom de la propriété. **Exactement** trouve aussi les dates plus précises qu’elle contient : 1965 trouve août 1965, mais août 1965 ne trouve pas un livre qui indique seulement 1965. Avec **Entre**, les deux dates sont comprises, et vous pouvez en laisser une vide. Un item correspond alors quand une partie de sa date est dans la période : un livre de 1965 s’affiche à partir de mars 1965 |
   | **Oui/Non** | **Tout**, **Oui**, **Non** ou **Non défini** |
   | **Entité** | L’auteur, l’éditeur ou l’autre entité à trouver : écrivez une partie de son nom, puis sélectionnez-la |
   | **Lien**, **Galerie** | **Tout**, **Vide** ou **Rempli** |

3. Dans le panneau, sélectionnez le bouton qui indique combien d’items correspondent, comme **Afficher 3 livres**, pour
   revenir à la liste.

Pour retirer un filtre, videz-le, ou choisissez **Tout** pour un **Oui/Non**, un **Lien** ou une **Galerie**. Sur un
téléphone ou une tablette, chaque filtre actif a aussi une étiquette sous le titre de la page, comme « Année : à partir
de 2000 » : sélectionnez son ×. **Tout effacer** les retire tous. Quand aucun item ne correspond, la page l’indique,
comme « Aucun livre correspondant », avec le même bouton.

### Trouver les items à compléter

Pour trouver les items dont une propriété n’a pas de valeur, comme les livres sans éditeur :

1. Dans les filtres, ouvrez la petite liste à côté du nom de la propriété. Elle indique comment le filtre fonctionne,
   comme **Contient**, **Exactement**, **Entre** ou **Est**.
2. Sélectionnez **Vide**. Le champ en dessous devient gris et indique **Sans valeur**. Pour trouver plutôt les items qui
   ont une valeur, sélectionnez **Rempli** : un nombre `0` en est une.

Pour filtrer de nouveau par valeur, choisissez une autre façon dans la même liste, comme **Contient**. Pour retirer le
filtre, faites de même, ou sélectionnez **Tout effacer**. Un **Oui/Non**, un **Lien** et une **Galerie** n’ont pas de
petite liste : choisissez **Non défini**, **Vide** ou **Rempli** dans leur champ.

Une propriété **obligatoire** peut aussi être vide, dans un item enregistré avant qu’elle le soit.

### Enregistrer vos filtres comme vue

Une vue conserve sous un nom, comme « Non lus », les filtres que vous utilisez souvent, sur tous vos appareils. Chaque
liste a ses propres vues, et personne d’autre ne voit les vôtres.

Pour en enregistrer une :

1. Remplissez les filtres.
2. Sous **Filtres**, sélectionnez **⋯**, à côté de **Vue**, puis **Enregistrer comme vue…**.
3. Entrez un nom. La fenêtre montre les filtres que la vue conserve. Deux vues d’une même liste ne peuvent pas avoir le
   même nom, même avec d’autres majuscules.
4. Sélectionnez **Enregistrer**.

Pour l’utiliser, choisissez-la sous **Vue** : ses filtres remplacent ceux de la liste. L’[ordre](#trier-une-liste) ne
change pas. Dès que vous modifiez un filtre, la liste revient à **Choisir une vue** et garde vos autres filtres. La vue
elle-même reste comme vous l’avez enregistrée : pour conserver les nouveaux filtres, enregistrez-les comme une autre vue.

Pour renommer ou supprimer une vue, choisissez-la, puis sélectionnez **⋯** et **Renommer…** ou **Supprimer la vue**. La
suppression d’une vue demande une confirmation et ne change pas le contenu de la liste.

Si un administrateur supprime une propriété ou la rend non filtrable, ou si une entité est supprimée, vos vues ignorent
ce filtre et gardent les autres. Si un administrateur [fusionne](entities.md#fusionner-deux-entités) une entité avec une
autre, vos vues filtrent selon l’entité conservée.

### Conserver ou partager une liste filtrée

Les filtres figurent dans l’adresse : vous pouvez recharger la page ou l’ajouter à vos favoris. Une autre personne qui
ouvre la même adresse voit ses propres items, pas les vôtres, et n’a pas accès à vos
[vues](#enregistrer-vos-filtres-comme-vue). Quand vous modifiez un item et qu’il ne correspond plus, il quitte la liste.
Quand vous en ajoutez ou en copiez un, les filtres sont effacés, pour que vous voyiez le nouveau.
L’[ordre](#trier-une-liste) reste.

## Modifier un item

1. Sur la carte de l’item ou sur [sa page](#ouvrir-la-page-dun-item), sélectionnez **Modifier**. Le formulaire s’ouvre,
   rempli, avec le nom de l’item, comme « Modifier Dune ».
2. Changez les valeurs ou l’[image](#ajouter-une-image). **Enregistrer** devient disponible dès que quelque chose a
   changé.
3. Sélectionnez **Enregistrer**. Vous restez à la même page.

Un item garde son type : pour faire d’un livre un disque, ajoutez un nouvel item et supprimez l’ancien.

Pour donner la même valeur à plusieurs items, [modifiez-les à la
fois](#modifier-ou-supprimer-plusieurs-items-à-la-fois).

## Copier un item

Pour ajouter un item qui ressemble à un autre, comme le tome suivant d’une série, copiez-le plutôt que de tout remplir
de nouveau.

1. Sur la carte de l’item, sélectionnez **Copier**. Le formulaire d’un nouvel item s’ouvre, avec « Copié de Dune. » sous
   son titre. Les valeurs, l’image, celles des galeries et les liens vers d’autres items y sont déjà.
2. Changez ce qui diffère. Vous pouvez aussi remplacer ou retirer l’[image](#ajouter-une-image), puis retrouver celle de
   l’original avec **Remettre l’image précédente**.
3. Sélectionnez **Ajouter**, ou la flèche à côté pour [en ajouter plusieurs de
   suite](#ajouter-plusieurs-items-de-suite).

Rien n’est ajouté avant : **Annuler** laisse votre collection comme elle était. L’original ne change jamais, et la copie
a ses propres images : supprimer un des deux items laisse celles de l’autre en place. Quand un lien s’affiche sur les
deux items, les items liés affichent aussi la copie.

Les valeurs sont vérifiées comme celles de tout nouvel item. Une valeur qui n’est plus acceptée doit être
[corrigée](#corriger-une-valeur-refusée), et **Enregistrer malgré l’erreur** doit être coché de nouveau. Si l’original a
perdu son image ou a été supprimé entre-temps, Omnia l’indique quand vous sélectionnez **Ajouter** : retirez l’image, ou
choisissez-en une autre.

## Voir l’historique d’un item

Pour voir ce que vous avez changé dans un item, et quand, sélectionnez le bouton d’historique (l’horloge avec une
flèche) à côté de la corbeille, en bas à droite de sa carte ou au bas de [sa page](#ouvrir-la-page-dun-item).

Les modifications sont regroupées par jour, de la plus récente à la plus ancienne :

- **Modification** montre chaque valeur changée : l’ancienne barrée sur fond rouge, la nouvelle sur fond vert. Dans un
  texte, seuls les mots changés sont colorés, sauf s’il a été presque entièrement réécrit.
- **Ajout** montre les valeurs de départ de l’item.
- Une image s’affiche comme **Ajoutée**, **Remplacée** ou **Retirée**, sans l’image elle-même.
- Une galerie indique combien d’images elle a gagnées et perdues, comme « 2 images ajoutées, 1 retirée ». Un nouvel
  ordre seul ne figure pas dans l’historique.
- Un lien vers un autre item s’affiche avec le titre de cet item. Quand il s’affiche sur les deux items, il figure dans
  l’historique des deux, même si vous l’avez changé d’un seul côté. La suppression d’un item figure aussi dans
  l’historique de chaque item qui perd son lien vers lui.
- **Par l’entremise de Claude**, sous une modification, signifie que vous l’avez faite avec cet [assistant
  IA](assistants.md).

S’il y a beaucoup de modifications, sélectionnez **Afficher plus**, en bas, pour voir les plus anciennes. L’historique
ne permet pas de rétablir une ancienne valeur : pour la reprendre, [modifiez l’item](#modifier-un-item).

Vous seul pouvez ouvrir l’historique de vos items. Il dure aussi longtemps que l’item. « Aucune modification enregistrée
pour l’instant. » signifie qu’Omnia n’en a aucune pour cet item. Les plus anciennes peuvent manquer, quand le journal
d’activité ne les a plus. Un changement apporté au type d’item par un administrateur n’y figure pas.

## Supprimer un item

1. Sur la carte de l’item ou sur [sa page](#ouvrir-la-page-dun-item), sélectionnez le bouton de suppression (la
   corbeille).
2. Sélectionnez **Supprimer**.

L’item est retiré de votre collection, avec ses images. C’est irréversible. Les items [liés à
celui-ci](#lier-un-item-à-dautres) perdent leur lien, même obligatoire : la confirmation indique combien. Vous restez à
la même page, ou passez à la dernière de la liste si c’était son seul item. Depuis la page de l’item, vous revenez à la
liste.

Quand un administrateur supprime un type d’item, ses items sont aussi supprimés, de toutes les collections.

Pour supprimer beaucoup d’items, [sélectionnez-les](#modifier-ou-supprimer-plusieurs-items-à-la-fois) d’abord.

## Modifier ou supprimer plusieurs items à la fois

Sélectionnez d’abord les items, jusqu’à 500 :

1. Sous **Tout** ou sur la page d’un type, sélectionnez **Sélectionner**, à côté du bouton qui ajoute un item.
2. Sur la carte de chaque item, sélectionnez **+ Sélectionner**, qui devient **✓ Sélectionné**. Sélectionnez-le de
   nouveau pour retirer l’item. Pendant ce temps, les cartes n’ont ni bouton d’ouverture, ni bouton d’historique,
   ni corbeille.
   Dans [la grille](#afficher-vos-items-en-grille), sélectionner n’importe où sur l’item fait la même chose.
3. Pour ajouter tous les items qui correspondent aux [filtres](#filtrer-une-liste), sur toutes les pages, sélectionnez
   **Tout sélectionner**. S’ils sont déjà tous sélectionnés, ce bouton les retire plutôt.

Les items sélectionnés sont énumérés par leur nom à droite des cartes. Sur un téléphone ou une tablette, une barre au
bas de l’écran les compte : sélectionnez le nombre pour voir leurs noms et **Tout sélectionner**. Le × à côté d’un nom
retire cet item.

Vous pouvez changer de page, de filtres ou d’ordre : la sélection reste. **Tout** et chaque type ont la leur, que vous
retrouvez en revenant ou en rechargeant la page. Elle prend fin quand vous supprimez les items sélectionnés,
sélectionnez **Terminer** ou fermez l’onglet, ou quand vous vous déconnectez.

### Modifier une propriété des items sélectionnés

1. Sélectionnez **Modifier une propriété**.
2. Choisissez la **Propriété**. Une **Galerie** ou un **Item** n’est pas dans la liste : changez les images et les liens
   de chaque item dans son propre formulaire.
3. Choisissez l’**Action** :
   - **Ajouter**, pour une propriété qui accepte plusieurs entités, comme les auteurs d’un livre : ajoute celles que
     vous choisissez après celles que chaque item a déjà. Un item qui les a toutes ne change pas. Quand la propriété
     [associe une valeur à chaque entité](#remplir-la-valeur-de-chaque-entité), il doit les avoir avec les mêmes
     valeurs.
   - **Remplacer** : donne votre valeur à chaque item, à la place de la sienne.
   - **Vider** : retire la valeur de chaque item. Une propriété obligatoire ne peut pas être vidée.
4. Sauf si vous la videz, remplissez la valeur.
5. Sélectionnez le bouton qui indique le nombre d’items sélectionnés, comme **Modifier 3 livres**.

Sous **Tout**, vous pouvez modifier seulement les propriétés partagées qu’utilisent les types de tous les items
sélectionnés. S’il n’y en a aucune, **Modifier une propriété** n’est pas disponible : retirez les items de certains
types, ou passez par la page d’un seul type. Si un des types exige la propriété, elle ne peut pas être vidée.

Les items restent sélectionnés : vous pouvez donc modifier une autre propriété.

### Supprimer les items sélectionnés

1. Sélectionnez **Supprimer**. Omnia nomme les items qui seront supprimés.
2. Sélectionnez le bouton qui indique leur nombre, comme **Supprimer 3 livres**.

Les items sont retirés de votre collection, avec leurs images, et la sélection prend fin. C’est irréversible. Les autres
items [liés à ceux-ci](#lier-un-item-à-dautres) perdent leur lien : Omnia indique combien avant que vous confirmiez.

### Quand rien ne change

Tous les items changent, ou aucun. Quand une valeur est refusée, corrigez-la comme dans [le formulaire d’un
item](#corriger-une-valeur-refusée). Quand un des items, une fois changé, a [des champs qui ne vont pas
ensemble](#quand-des-champs-dépendent-les-uns-des-autres), même depuis avant, un message nomme la règle : modifiez cet
item dans son propre formulaire, ou retirez-le de la sélection. Quand un des items n’existe plus, il quitte la sélection
: réessayez avec les autres.
