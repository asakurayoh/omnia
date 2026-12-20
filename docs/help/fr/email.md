---
section: installation
order: 2
permission: manage settings
---

# Configurer l’envoi de courriels

Omnia envoie des courriels pour les codes de connexion et les changements d’adresse courriel. Il les envoie par
[Resend](https://resend.com). Sans envoi de courriels, personne ne peut se connecter avec un code ni changer son
adresse courriel : la connexion Google est alors le seul moyen d’entrer.

## 1. Préparer Resend

1. Créez un compte Resend.
2. Ajoutez votre domaine dans Resend et ajoutez les enregistrements DNS demandés, jusqu’à ce que le domaine soit
   vérifié.
3. Créez une clé d’API autorisée à envoyer des courriels.

## 2. Configurer Omnia

Définissez ces variables d’environnement sur le serveur :

```ini
MAIL_MAILER=resend
RESEND_API_KEY=re_…
MAIL_FROM_ADDRESS=omnia@example.com   # une adresse du domaine vérifié
MAIL_FROM_NAME=Omnia
```

Redémarrez le serveur Web et le traitement de file d’attente. C’est lui qui envoie les courriels : il doit être en
marche.

## 3. Vérifier

Déconnectez-vous, saisissez votre adresse sur la page de connexion et sélectionnez **M’envoyer un code**. Le code
devrait arriver en moins d’une minute. Si la page de connexion ne propose pas de code, `MAIL_MAILER` n’est pas
`resend`. Si aucun courriel n’arrive, voir [Dépannage](troubleshooting.md).
