---
section: administration
order: 6
permission: view activity log
---

# Journal d’activité

Le journal d’activité montre qui a fait quoi dans Omnia : connexions, utilisateurs et leurs adresses courriel,
paramètres, types d’items, items, types d’entités et entités. Ouvrez-le depuis **Activité**, dans l’en-tête de
l’application (sur un téléphone ou une tablette, sous son bouton de menu, à gauche). Les entrées sont conservées un an.

## Le consulter

Le tableau liste les entrées de la plus récente à la plus ancienne, 50 par page; **Précédent** et **Suivant**
passent d’une page à l’autre. Chaque ligne indique :

| Colonne | Description |
| --- | --- |
| **Quand** | La date et l’heure |
| **Qui** | L’utilisateur qui l’a fait, ou un des auteurs ci-dessous |
| **Quoi** | Une phrase qui décrit ce qui s’est passé, avec dessous les valeurs changées et d’autres détails |

Deux filtres au-dessus du tableau le restreignent aussitôt :

- **Journal** : **Sécurité**, **Utilisateurs**, **Paramètres**, **Types d’items**, **Items**, **Types
  d’entités** ou **Entités**.
- **Auteur** : un utilisateur, ou un des auteurs entre crochets.

L’adresse filtrée peut être mise en favori ou transmise à un autre administrateur.

## Auteurs

| Auteur | Qui |
| --- | --- |
| Le nom d’un utilisateur | La personne connectée, ou celle à qui appartient la connexion ou le lien courriel |
| **[Configuration initiale]** | La page de configuration, qui a créé le premier administrateur |
| **[Console]** | Une commande lancée sur le serveur, comme `setup:token`, `google:configure` ou `user:email` |
| **[Visiteur]** | Une personne non connectée, pour une connexion refusée |
| **[Dev toolbar]** | La barre de développement, des raccourcis pour les développeurs; jamais sur un serveur de production |

## Ce qui est consigné

| Journal | Entrées |
| --- | --- |
| **Sécurité** | Les connexions (par code ou Google), les connexions refusées avec l’adresse essayée et la raison, les déconnexions, la configuration initiale et les jetons de configuration, chaque étape d’un changement de courriel, et un courriel changé depuis le serveur. Les connexions, les refus et les déconnexions gardent l’adresse IP |
| **Utilisateurs** | Un utilisateur créé, renommé ou qui change de thème, comme « Thème : Système → Sombre », ou son compte Google associé |
| **Paramètres** | La langue ou la connexion Google modifiée |
| **Types d’items** | Un type ou une propriété créé, modifié, supprimé ou réordonné, et l’en-tête ou la disposition de la carte d’un type modifiés (« En-tête modifié », « Disposition modifiée »); l’entrée d’un type supprimé donne le nombre d’items supprimés avec lui, comme « Items supprimés avec lui : 12 ». Une propriété **Entité** ajoutée ou supprimée donne aussi son **Type d’entité**, indique si elle accepte **Plusieurs valeurs** et donne la valeur de chaque entité, s’il y en a une. Quand un changement de cette valeur a supprimé celles d’items, l’entrée donne le nombre d’items, comme « Valeurs supprimées dans 12 items ». Le format, les longueurs ou les limites d’une propriété s’affichent comme ses règles, par exemple « Règles : — → Minimum : 1450, Maximum : 2100 ». Le filtre par défaut d’un **Nombre** s’affiche quand il change, ou quand il vaut **Entre** dans une propriété ajoutée ou supprimée, comme « Filtre par défaut : Exactement → Entre ». Une propriété partagée entre des types d’items a une seule entrée quand elle est créée, modifiée ou supprimée, plutôt qu’une par type, sauf si le changement touche aussi l’en-tête ou la carte d’un type. L’ajouter à un type, ou l’en retirer, donne une entrée à part, et la fin du partage nomme les types qui ont gardé la propriété |
| **Items** | Un item ajouté, modifié ou supprimé par son propriétaire, comme « A ajouté un livre », avec les valeurs changées, et « Image : ajoutée », « Image : remplacée » ou « Image : retirée », sans montrer l’image. Ses entités gardent le nom qu’elles avaient alors, comme « Auteur : — → Frank Herbert », même une fois renommées, avec leurs valeurs, comme « Acteurs : Keanu Reeves → Keanu Reeves (Neo) ». Une adresse web s’affiche après son texte, sans être un lien, comme « Site web : — → Page de l’éditeur (https://example.com) ». Les items supprimés avec leur type n’ont pas chacun leur entrée |
| **Types d’entités** | Un type ou une propriété créé, modifié, supprimé ou réordonné, et l’en-tête ou la disposition d’un type modifiés (« En-tête modifié », « Disposition modifiée »); l’entrée d’un type supprimé donne le nombre d’entités supprimées avec lui. Un type qui commence ou cesse de permettre une image l’indique, comme « Permettre une image : Oui → Non », et, quand la désactivation a supprimé des images, leur nombre, comme « 4 images supprimées ». Les règles et le filtre par défaut d’une propriété, et ce à quoi mène une propriété **Entité**, s’affichent comme pour un type d’item, et un changement qui a supprimé les valeurs des entités liées donne le nombre d’entités qui en ont perdu, comme « Valeurs supprimées dans 3 entités » |
| **Entités** | Une entité ajoutée ou modifiée, par n’importe quel utilisateur, ou supprimée, par un administrateur, comme « A ajouté un auteur », avec les valeurs changées, et « Image : ajoutée », « Image : remplacée » ou « Image : retirée », sans montrer l’image. Les entités auxquelles une entité est liée gardent le nom qu’elles avaient alors. Une entité dont le nom dépend d’une autre n’a pas d’entrée quand cette autre change. Les entités supprimées avec leur type n’ont pas chacune leur entrée |

Certaines choses ne sont jamais consignées :

- les secrets : le code secret du client Google et le jeton de configuration n’apparaissent jamais, seulement le fait
  qu’ils ont été enregistrés ou générés;
- les connexions refusées au-delà d’une limite, pour que personne ne puisse remplir le journal : après 5 codes erronés
  en une heure pour une adresse, et au-delà de 20 refus par heure depuis une même adresse IP;
- les connexions mémorisées par le navigateur, et une connexion Google annulée par son utilisateur.
