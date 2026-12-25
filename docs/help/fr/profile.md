---
section: using
order: 4
---

# Modifier son profil ou son thème

Votre profil contient votre nom, l’adresse courriel avec laquelle vous vous connectez et votre photo. Sélectionnez le
bouton du compte, en haut à droite : il montre une icône d’utilisateur, ou la photo que vous avez choisie. Dans son
menu, **Profil** ouvre votre profil, et la ligne **Thème** règle le thème dans lequel vous voyez Omnia.

## Choisir un thème clair ou sombre

Sélectionnez le bouton du compte, en haut à droite. La ligne **Thème** montre trois icônes. Sélectionnez-en une :

- **Système** (un écran) suit votre appareil : Omnia passe au sombre quand votre ordinateur ou votre téléphone le fait.
  C’est le thème de départ de chaque compte.
- **Clair** (un soleil) reste clair, même quand votre appareil est en mode sombre.
- **Sombre** (une lune) reste sombre, même quand votre appareil est en mode clair.

La page change aussitôt et le menu ou le panneau reste ouvert, pour que vous puissiez en essayer un autre. Au clavier,
dans une fenêtre large, les flèches vers le bas et vers le haut atteignent les icônes, les flèches gauche et droite
passent de l’une à l’autre, et Entrée en sélectionne une. Dans une fenêtre étroite, la touche Tab atteint les icônes, et
les flèches gauche et droite en sélectionnent une.

Le thème appartient à votre compte, pas à votre navigateur : connecté sur un autre ordinateur ou un autre téléphone,
Omnia affiche le thème que vous avez choisi. Les pages que vous voyez avant de vous connecter, comme la page de
connexion, suivent votre appareil : elles peuvent donc être claires après votre déconnexion.

## Changer son nom

Tapez le nouveau nom et sélectionnez **Enregistrer**. Il change aussitôt.

## Choisir sa photo

Le bouton du compte, en haut à droite, montre votre photo. Vous seul la voyez. Dans votre profil, sous **Photo**,
sélectionnez un de ces choix, puis **Enregistrer** :

- **Icône** : l’icône d’utilisateur, la même pour tout le monde. C’est le choix de départ de chaque compte.
- **Gravatar** : la photo que [gravatar.com](https://gravatar.com) associe à votre adresse courriel.
- **Mon image** : une image que vous téléversez.

Le grand aperçu montre ce que vous avez sélectionné. Le bouton en haut à droite change une fois le choix enregistré.

### Utiliser son Gravatar

Sans photo sur gravatar.com, ou quand Omnia ne peut pas joindre ce site, votre profil indique qu’aucune n’a été trouvée
et l’icône s’affiche. Une fois que vous y ajoutez ou changez une photo, Omnia peut prendre 5 minutes à en trouver une
nouvelle, et une journée à montrer celle qui a changé. Après un [changement d’adresse
courriel](#changer-son-adresse-courriel), Omnia cherche la photo de la nouvelle adresse.

**Ce que Gravatar reçoit :** un code calculé à partir de votre adresse courriel (son empreinte SHA-256), dès que vous
sélectionnez **Gravatar**, avant même d’enregistrer. Une personne qui connaît déjà votre adresse peut la reconnaître à
ce code. C’est le serveur d’Omnia qui demande la photo, pas votre navigateur : Gravatar ne reçoit donc ni votre adresse
réseau, ni rien sur votre appareil. Si vous ne sélectionnez jamais **Gravatar**, il ne reçoit rien.

### Utiliser sa propre image

1. Sélectionnez **Mon image**, puis choisissez une image. Sur un ordinateur, vous pouvez aussi la déposer sur le
   carré en pointillés, ou sur l’image déjà là pour la remplacer. Ce peut être un JPEG, un PNG, un WebP ou un AVIF, de
   10 Mo au maximum.
2. Déplacez le cadre sur la partie de l’image à montrer, et redimensionnez-le par ses coins, jusqu’au tiers du plus
   petit côté de l’image. Au clavier, la touche Tab atteint le cadre, puis chaque coin, et les flèches les déplacent,
   plus vite avec Maj.
3. Sélectionnez **Enregistrer**.

Vous pouvez déplacer le cadre plus tard, sans téléverser l’image de nouveau. Sous l’image, le premier bouton la remplace
et la corbeille la retire, une fois le changement enregistré. Si vous revenez à **Icône** ou à **Gravatar**, Omnia garde
votre image et son cadre, pour que vous puissiez y revenir. Pour supprimer l’image, sélectionnez la corbeille, puis une
autre photo, puis **Enregistrer**.

## Changer son adresse courriel

Vous ne pouvez changer votre adresse que si le serveur envoie des courriels. Sinon, le champ du courriel ne peut pas
être modifié : adressez-vous à la personne qui a installé Omnia, qui peut donner une autre adresse à votre compte
depuis le serveur.

Omnia ne change votre adresse qu’une fois que vous avez prouvé que vous pouvez lire la nouvelle.

1. Dans votre profil, tapez la nouvelle adresse et sélectionnez **Enregistrer**. Un lien de confirmation est envoyé à
   la nouvelle adresse, et votre profil indique que le changement attend sa confirmation.
2. Ouvrez le courriel reçu à la nouvelle adresse et sélectionnez son lien, dans l’heure qui suit.
3. Sur la page qui s’ouvre, vérifiez le nom du compte et la nouvelle adresse, puis sélectionnez **Confirmer**.

Vous êtes alors déconnecté partout, et vos [assistants IA](assistants.md) sont déconnectés d’Omnia. Reconnectez-vous
avec la nouvelle adresse. Si vous vous connectez avec Google, utilisez le compte Google de la nouvelle adresse.

Pour renoncer avant de confirmer, sélectionnez **Annuler le changement** dans votre profil. Demander une autre adresse
remplace le changement en attente de confirmation. Vous pouvez demander 5 changements par heure; au-delà, Omnia
affiche « Trop de tentatives ».

## Si vous n’avez pas demandé le changement

Quand quelqu’un demande à changer votre adresse, Omnia prévient aussi votre adresse actuelle. Si ce n’était pas vous :

1. Dans ce courriel d’avertissement, sélectionnez **Ce n’était pas moi**. Le lien fonctionne pendant 3 jours, même
   après la confirmation du changement.
2. Sur la page qui s’ouvre, sélectionnez **Rétablir mon courriel**.

Votre ancienne adresse est rétablie, tout changement en attente de confirmation est annulé et toutes les sessions de
votre compte sont fermées, y compris celle qui a demandé le changement. Tous les assistants IA sont déconnectés.
Reconnectez-vous.
