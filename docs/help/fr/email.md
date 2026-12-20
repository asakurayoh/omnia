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

Ajoutez ces lignes au fichier `.env` du dossier d’Omnia, sur le serveur :

```ini
MAIL_MAILER=resend
RESEND_API_KEY=re_…
MAIL_FROM_ADDRESS=omnia@example.com   # une adresse du domaine vérifié
MAIL_FROM_NAME=Omnia                  # facultatif : APP_NAME, ou Omnia, par défaut
```

Redémarrez le serveur Web et le processus de file d’attente, qui envoie les courriels :
`sudo systemctl restart omnia omnia-worker` avec les unités
d’[Installer Omnia sur un serveur](install.md#5-le-faire-tourner-comme-service).

## 3. Vérifier

Déconnectez-vous, saisissez votre adresse sur la page de connexion et sélectionnez **M’envoyer un code**. Le code
devrait arriver en moins d’une minute. Si la page de connexion ne propose pas de code, voir
[La page de connexion ne propose pas de code](troubleshooting.md#la-page-de-connexion-ne-propose-pas-de-code). Si aucun
courriel n’arrive, voir le [Dépannage](troubleshooting.md#les-codes-ou-les-liens-de-confirmation-narrivent-jamais).
