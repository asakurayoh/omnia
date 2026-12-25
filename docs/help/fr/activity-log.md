---
section: administration
order: 6
permission: view activity log
---

# Journal d’activité

Le journal d’activité montre qui a fait quoi dans Omnia : connexions, utilisateurs et leurs adresses courriel,
paramètres, types d’items, items, types d’entités et entités. Ouvrez-le depuis **Activité**, dans l’en-tête de
l’application (sur un téléphone ou une tablette, sous son bouton de menu, à droite).

Les entrées sont conservées un an. Celles qui portent sur un item ou une entité restent tant que cet item ou cette
entité existe, puis suivent la même règle après sa suppression.

## Le consulter

Les entrées sont regroupées par jour, de la plus récente à la plus ancienne, avec l’heure à droite, dans le fuseau
horaire de votre navigateur. Il y en a 50 par page; **Précédent** et **Suivant** passent d’une page à l’autre.

Chaque entrée est une phrase qui dit qui a fait quoi, comme « Demo User a ajouté **Dune** `Livre` » : le titre est en
gras, et l’étiquette qui le suit donne son type. Une entrée garde le titre du moment, même une fois l’item renommé ou
supprimé. Une entrée consignée avant qu’Omnia conserve les titres dit plutôt « un item » ou « une entité ».

La couleur de l’icône indique l’action : vert pour un ajout, bleu pour une modification, rouge pour une suppression,
gris pour le reste.

Sous la phrase, chaque valeur changée a sa ligne :

- l’ancienne valeur est barrée sur fond rouge, et la nouvelle suit une flèche, sur fond vert. Une valeur ajoutée ou
  retirée s’affiche seule;
- dans un texte, seuls les mots changés sont colorés, sauf s’il a été presque entièrement réécrit. Dans une liste, comme
  les auteurs d’un livre, seuls ceux qui ont changé le sont; « (nouvel ordre) » indique qu’ils ont seulement été
  déplacés;
- une image s’affiche comme **Ajoutée**, **Remplacée** ou **Retirée**, sans l’image elle-même;
- une galerie indique combien d’images elle a gagnées et perdues, comme « 2 images ajoutées, 1 retirée », mais pas un
  nouvel ordre seul;
- un lien vers un autre item s’affiche avec le titre de cet item. Quand il s’affiche sur les deux items, chacun a son
  entrée, même si un seul a été modifié. Quand un item est supprimé, chaque item qui perd son lien vers lui a aussi une
  entrée;
- un item ou une entité qui vient d’être ajouté montre toutes ses valeurs de départ. L’entrée d’une suppression n’en
  montre aucune;
- une modification faite par un [assistant IA](assistants.md) est celle de son utilisateur, avec le nom de l’assistant
  en dessous, comme « Par l’entremise de Claude ».

## Le filtrer

Les filtres sont dans une colonne à droite de la liste. Sur un téléphone ou une tablette, le bouton **Filtres** les ouvre,
et chaque filtre actif s’affiche à côté, avec une croix qui le retire. Ils s’appliquent aussitôt, et une entrée doit
correspondre à tous :

- **Journal** : **Sécurité**, **Utilisateurs**, **Paramètres**, **Types d’items**, **Items**, **Types
  d’entités** ou **Entités**.
- **Type** : un type d’items ou un type d’entités, pour voir ce qui est arrivé à ses items ou à ses entités, au type
  lui-même et à ses propriétés. Un item ne figure pas sous les types des entités auxquelles il est lié. Une modification
  d’une propriété partagée entre des types d’items ne figure sous aucun d’eux, mais l’ajout de la propriété à un type, son
  retrait, ou le fait de l’y rendre obligatoire figure sous ce type. Un type
  supprimé ne peut plus être choisi, mais ses entrées restent dans le journal.
- **Action**, selon la couleur de l’icône : **Ajout** (vert), **Modification** (bleu), **Suppression** (rouge) ou
  **Autre** (gris), comme un nouvel ordre, une fusion, une connexion ou une étape d’un changement de courriel.
- **Auteur** : un utilisateur, ou **[Console]**.
- **Date** : **Exactement** un jour, ou **Entre** deux, tous deux inclus. Laissez **De** ou **À** vide pour ne pas mettre de
  limite de ce côté. Les jours sont ceux du fuseau horaire de votre navigateur, comme dans la liste.

**Tout effacer** retire tous les filtres. L’adresse filtrée peut être mise en favori ou transmise à un autre
administrateur, qui voit alors les mêmes entrées, même dans un autre fuseau horaire.

## L’historique d’un item ou d’une entité

Les modifications d’une seule entité s’affichent aussi dans [son historique](entities.md#voir-lhistorique-dune-entité),
sur sa ligne dans la liste. Comme vous pouvez consulter le journal d’activité, vous y voyez qui a fait chacune, comme
« **Modification** par Camille Roy »; les autres ne le voient pas. L’[historique d’un
item](my-collection.md#voir-lhistorique-dun-item) ne s’ouvre que pour son propriétaire.

## Auteurs

| Auteur | Qui |
| --- | --- |
| Le nom d’un utilisateur | La personne connectée, ou celle à qui appartient la connexion ou le lien courriel |
| **[Console]** | Une commande lancée sur le serveur, comme `google:configure` ou `user:email`, ou la déconnexion d’un assistant IA **Inutilisé depuis 90 jours**, avec le **Compte** auquel il avait accès |

## Ce qui est consigné

| Journal | Entrées |
| --- | --- |
| **Sécurité** | Les connexions (par code ou Google), les déconnexions, un [assistant IA](assistants.md) connecté ou déconnecté, chaque étape d’un changement de courriel, et un courriel changé depuis le serveur. Les connexions et les déconnexions gardent l’adresse IP |
| **Utilisateurs** | Un utilisateur renommé, ou qui change de thème ou de photo (« Zone visible de l’image modifiée » quand seul son cadre a changé), ou son compte Google associé |
| **Paramètres** | La langue, la connexion Google ou les assistants modifiés |
| **Types d’items** | Un type ou une propriété créé, modifié, supprimé ou réordonné, et l’en-tête, le titre de tri, la disposition de la carte ou les règles de validation d’un type modifiés (« En-tête modifié », « Titre de tri modifié », « Disposition modifiée », « Règles de validation modifiées »); l’entrée d’un type supprimé donne le nombre d’items supprimés avec lui, comme « Items supprimés avec lui : 12 ». Une propriété **Entité** ajoutée ou supprimée donne aussi son **Type d’entité**, indique si elle accepte **Plusieurs valeurs** et donne la valeur de chaque entité, s’il y en a une. Quand un changement de cette valeur a supprimé celles d’items, l’entrée donne le nombre d’items, comme « Valeurs supprimées dans 12 items ». Le format, les longueurs, les limites ou la précision d’une propriété s’affichent comme ses règles, par exemple « Minimum : 1450, Maximum : 2100 ». Le filtre par défaut d’un **Nombre** ou d’une **Date** s’affiche quand il change, ou quand il vaut **Entre** dans une propriété ajoutée ou supprimée. **Filtrable** s’affiche quand il change, ou quand une propriété ajoutée ou supprimée a un autre choix que le choix habituel des propriétés du même **Type**. **Triable** s’affiche quand il change, ou quand il est coché dans une propriété ajoutée ou supprimée. Une propriété partagée entre des types d’items a une seule entrée quand elle est créée, modifiée ou supprimée, plutôt qu’une par type, sauf si le changement touche aussi l’en-tête, le titre de tri, la carte ou les règles de validation d’un type. L’ajouter à un type, ou l’en retirer, donne une entrée à part, et la fin du partage nomme les types qui ont gardé la propriété |
| **Items** | Un item ajouté, modifié ou supprimé par son propriétaire. Ses entités gardent le nom qu’elles avaient alors, même une fois renommées, avec leurs valeurs, comme « Keanu Reeves (Neo) ». Une adresse web s’affiche après son texte, sans être un lien, comme « Page de l’éditeur (https://example.com) ». Les items supprimés avec leur type n’ont pas chacun leur entrée |
| **Types d’entités** | Un type ou une propriété créé, modifié, supprimé ou réordonné, et l’en-tête, le titre de tri, la disposition ou les règles de validation d’un type modifiés (« En-tête modifié », « Titre de tri modifié », « Disposition modifiée », « Règles de validation modifiées »); l’entrée d’un type supprimé donne le nombre d’entités supprimées avec lui. Un type qui commence ou cesse de permettre une image l’indique, et, quand la désactivation a supprimé des images, leur nombre, comme « 4 images supprimées ». Les règles, le choix **Filtrable**, le filtre par défaut et le choix **Triable** d’une propriété, et ce à quoi mène une propriété **Entité**, s’affichent comme pour un type d’item, et un changement qui a supprimé les valeurs des entités liées donne le nombre d’entités qui en ont perdu, comme « Valeurs supprimées dans 3 entités » |
| **Entités** | Une entité ajoutée ou modifiée, par n’importe quel utilisateur, ou supprimée, par un administrateur. Les entités auxquelles une entité est liée gardent le nom qu’elles avaient alors. Une entité dont le nom dépend d’une autre n’a pas d’entrée quand cette autre change. Deux entités fusionnées par un administrateur ont une seule entrée, comme « Demo User a fusionné **J.R.R. Tolkien** avec **Tolkien, J. R. R.** », avec le nombre d’items et d’entités modifiés; ceux-ci n’ont pas chacun leur entrée. Les entités supprimées avec leur type n’ont pas chacune leur entrée |

Certaines choses ne sont jamais consignées :

- les secrets : le code secret du client Google n’apparaît jamais, seulement le fait qu’il a été enregistré;
- la configuration initiale d’Omnia, avec ses jetons de configuration et son premier administrateur;
- les connexions refusées, qui sont plutôt dans les journaux du serveur;
- les connexions mémorisées par le navigateur, et une connexion Google annulée par son utilisateur;
- l’ordre que chaque utilisateur choisit pour ses listes, et les vues qu’il enregistre, renomme ou supprime.
