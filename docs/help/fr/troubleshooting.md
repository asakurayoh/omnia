---
section: installation
order: 6
permission: manage settings
---

# Dépannage

Les solutions aux problèmes qu’un administrateur peut rencontrer sur un serveur Omnia. Pour les problèmes de connexion
d’un utilisateur, voir [Se connecter](sign-in.md#quand-ça-ne-fonctionne-pas).

## La page de connexion ne propose pas de code

Omnia propose des codes seulement s’il peut envoyer des courriels : `MAIL_MAILER` doit valoir `resend`. Voir
[Configurer l’envoi de courriels](email.md).

## Les codes ou les liens de confirmation n’arrivent jamais

1. Vérifiez que le traitement de file d’attente est en marche (`./omnia queue:work`) : c’est lui qui envoie tous les
   courriels.
2. Vérifiez l’expéditeur : `MAIL_FROM_ADDRESS` doit appartenir à un domaine vérifié chez Resend, et `RESEND_API_KEY`
   être valide.
3. Cherchez des erreurs de Resend dans la sortie du traitement de file d’attente.
4. Vérifiez que l’adresse de la personne est bien celle de son compte Omnia : Omnia n’envoie pas de code aux adresses
   inconnues, et ne le dit pas.

## Google affiche « redirect_uri_mismatch »

Le client OAuth chez Google n’a pas l’URI de redirection d’Omnia. Copiez-le depuis **Paramètres** >
**Connexion Google** > **Configurer**, et ajoutez-le sous **URI de redirection autorisés** dans la console Google
Cloud. Vérifiez qu’`APP_URL` est bien l’adresse publique d’Omnia : l’URI en découle.

## « Aucun compte n’utilise cette adresse Google »

Omnia ne connecte que des comptes existants. Le compte Google de la personne doit avoir l’adresse courriel de son
compte Omnia.

## Tout le monde voit « Trop de tentatives »

Omnia limite les tentatives de connexion par adresse réseau de visiteur. Derrière un proxy inverse sans
`TRUSTED_PROXIES`, tous les visiteurs semblent venir du proxy et partagent une seule limite. Inscrivez l’adresse du
proxy dans `TRUSTED_PROXIES`. Voir la [Référence du serveur](server-reference.md#variables-denvironnement).

## Les liens des courriels pointent vers la mauvaise adresse

Les liens sont construits à partir d’`APP_URL` : donnez-lui l’adresse publique d’Omnia, avec `https://`, et
redémarrez Omnia.

## Toutes les pages affichent une erreur du serveur

Si le journal d’erreurs nomme une colonne, comme « error occurred while decoding column google_client_secret »,
`APP_KEY` a changé. Voir [Reprendre l’accès à Omnia](recover-access.md#la-clé-de-chiffrement-a-été-perdue-ou-changée).

## Accès bloqué

Voir [Reprendre l’accès à Omnia](recover-access.md).
