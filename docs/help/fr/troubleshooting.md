---
section: installation
order: 5
permission: manage settings
---

# Dépannage

Les solutions aux problèmes qu’un administrateur peut rencontrer sur un serveur Omnia. Pour les problèmes de connexion
d’un utilisateur, voir [Se connecter](sign-in.md#quand-cela-ne-fonctionne-pas).

## Journaux du serveur

La plupart des réponses commencent dans les journaux d’Omnia. Omnia les écrit sur sa sortie d’erreur standard
(`LOG_CHANNEL=stderr`, la valeur par défaut), à partir du niveau `info` (`LOG_LEVEL=info`). Lisez-les là où votre
gestionnaire de services recueille cette sortie :

- avec les unités systemd d’[Installer Omnia sur un serveur](install.md#5-le-faire-tourner-comme-service) :
  `sudo journalctl -u omnia -u omnia-worker -u omnia-scheduler --since today`, ou avec `-f` pour les suivre;
- dans un conteneur : `docker logs <conteneur>`.

Pour en voir plus, mettez `LOG_LEVEL=debug` dans le fichier `.env` et redémarrez Omnia. Remettez ensuite `info` : le
niveau `debug` écrit beaucoup.

Chaque connexion refusée y est une ligne, au niveau `warn`, qui indique « Sign-in refused ». Elle donne l’adresse
courriel essayée, la méthode (`Code` ou `Google`), l’adresse IP et la raison : `CodeInvalid` pour un code erroné ou
expiré, `GoogleUnknown` pour un compte Google qu’aucun utilisateur n’a, ou `GoogleDomain` pour un compte hors du domaine
Workspace. Pour que personne ne puisse remplir les journaux, il y en a au plus 20 par heure pour une adresse IP (un
réseau `/64` en IPv6), et plus aucune après 5 codes erronés en une heure pour une adresse courriel.

## Omnia n’est pas encore prêt

La page **Diagnostic** indique ce qui empêche Omnia de fonctionner. Elle remplace la configuration jusqu’à ce que tout
soit corrigé, et s’affiche dès qu’Omnia n’arrive pas à joindre sa base de données, même après la configuration.

1. Pour chaque X rouge, faites ce que la page indique. Un tiret gris est une vérification qui attend la correction d’un
   autre problème.
2. Si vous avez modifié le fichier `.env`, redémarrez Omnia : `sudo systemctl restart omnia omnia-worker`, ou,
   si vous l’avez lancé à la main, arrêtez-le avec Ctrl+C et relancez-le.
3. Sélectionnez **Vérifier de nouveau**. Une fois que tout est correct, Omnia s’ouvre.

La page vérifie :

| Vérification | Ce qui doit être vrai |
| --- | --- |
| **Clé de chiffrement** | `APP_KEY` contient une clé complète, et chacune de `APP_PREVIOUS_KEYS` aussi |
| **Base de données** | PostgreSQL 18 ou plus récent répond à l’adresse de `DATABASE_URL` et accepte l’utilisateur d’Omnia |
| **Tables de la base de données** | Toutes les migrations ont été exécutées |
| **Secrets enregistrés** | La clé de chiffrement peut lire le jeton de configuration et le code secret du client Google |
| **Fichiers de l’interface** | `public/build/` contient l’interface construite |
| **Stockage des images** | Omnia peut écrire dans son dossier `storage/` |
| **Sessions et cache** | `SESSION_DRIVER` et `CACHE_STORE` valent `database` |
| **Adresse publique** | Vous avez ouvert la page à l’adresse de `APP_URL` |
| **Un moyen de se connecter** | Omnia peut envoyer des courriels, ou la connexion Google est configurée |

Elle ne vérifie pas que le processus de file d’attente et le planificateur tournent. La page n’affiche jamais les valeurs de
vos réglages : la cause d’une erreur est dans les [journaux du serveur](#journaux-du-serveur).

Pour vérifier un Omnia qui fonctionne, ouvrez `/setup/diagnostics` à la suite de son adresse. Après la configuration, seul
un administrateur le peut.

## La page de connexion ne propose pas de code

Omnia propose des codes seulement s’il peut envoyer des courriels : `MAIL_MAILER` doit valoir `resend`. Voir
[Configurer l’envoi de courriels](email.md).

## Les codes ou les liens de confirmation n’arrivent jamais

1. Vérifiez que le processus de file d’attente est en marche (`./omnia queue:work`) : c’est lui qui envoie tous les
   courriels.
2. Vérifiez l’expéditeur : `MAIL_FROM_ADDRESS` doit appartenir à un domaine vérifié chez Resend, et `RESEND_API_KEY`
   être valide.
3. Cherchez des erreurs de Resend dans les journaux du processus de file d’attente : `sudo journalctl -u omnia-worker`
   (voir [Journaux du serveur](#journaux-du-serveur)).
4. Vérifiez que l’adresse de la personne est bien celle de son compte Omnia : Omnia n’envoie pas de code aux adresses
   inconnues, et ne le dit pas.

## Google affiche « redirect_uri_mismatch »

Le client OAuth chez Google n’a pas l’URI de redirection d’Omnia. Copiez-le depuis **Paramètres** >
**Connexion Google** > **Configurer** > **Comment obtenir ces identifiants?**, et ajoutez-le sous **URI de redirection
autorisés** dans la console Google Cloud. Vérifiez qu’`APP_URL` est bien l’adresse publique d’Omnia : l’URI en
découle.

## « Aucun compte n’utilise cette adresse Google »

Omnia ne connecte que des comptes existants. Le compte Google de la personne doit avoir l’adresse courriel de son
compte Omnia.

## Tout le monde voit « Trop de tentatives »

Omnia limite les tentatives de connexion par adresse IP de visiteur, ou par réseau `/64` en IPv6. Derrière un proxy
inverse sans `TRUSTED_PROXIES`, tous les visiteurs semblent venir du proxy et partagent une seule limite. Inscrivez
l’adresse du proxy dans `TRUSTED_PROXIES`. Voir la [Référence du serveur](server-reference.md#variables-denvironnement).

## Les liens des courriels pointent vers la mauvaise adresse

Les liens sont construits à partir d’`APP_URL` : donnez-lui l’adresse publique d’Omnia, avec `https://`, et
redémarrez Omnia.

## Toutes les pages affichent une erreur du serveur

Si les [journaux du serveur](#journaux-du-serveur) nomment une colonne, comme « error occurred while decoding column
google_client_secret », `APP_KEY` a changé. Voir
[Reprendre l’accès à Omnia](recover-access.md#la-clé-de-chiffrement-a-été-perdue-ou-changée).

## Accès bloqué

Voir [Reprendre l’accès à Omnia](recover-access.md).
