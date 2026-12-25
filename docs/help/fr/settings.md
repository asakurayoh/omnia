---
section: administration
order: 4
permission: manage settings
---

# Paramètres

**Paramètres**, dans l’en-tête de l’application (sur un téléphone ou une tablette, sous son bouton de menu, à droite),
regroupe les paramètres qui valent pour tout Omnia. Seuls les administrateurs y ont accès. Ils sont enregistrés dans la
base de données d’Omnia : ils survivent donc aux mises à jour.

| Paramètre | Ce qu’il fait |
| --- | --- |
| **Langue** | La langue de toute l’application, **English** ou **Français**, pour tout le monde. Elle est enregistrée dès que vous la choisissez. |
| **Connexion Google** | Permet de se connecter avec un compte Google. **Activée** ou **Non configurée**. Voir [Activer la connexion Google](google.md). |

## Connexion Google

**Configurer** ouvre une boîte de dialogue avec :

| Champ | Description |
| --- | --- |
| **ID client** | L’ID du client OAuth fourni par Google, qui se termine par `.apps.googleusercontent.com` |
| **Code secret du client** | Son code secret, enregistré chiffré. Une fois enregistré, laissez-le vide pour le conserver |
| **Domaine Google Workspace** | Facultatif. Seuls les comptes de ce domaine, comme `example.com`, peuvent se connecter avec Google |

L’**ID client** et le **Code secret du client** ont un `*` dès qu’un des trois champs est rempli : la connexion Google
exige les deux. Un code secret déjà enregistré n’en a pas.

Sous **Identifiants du client**, **Comment obtenir ces identifiants?** ouvre, par-dessus le formulaire, les étapes pour
créer le client OAuth dans la console Google Cloud. L’étape 5 affiche l’URI de redirection à inscrire chez Google, avec
un bouton **Copier**; il vient de l’adresse d’Omnia sur le serveur.

Omnia vérifie les identifiants auprès de Google avant de les enregistrer. **Désactiver** efface l’ID client, le code
secret et le domaine; une confirmation est demandée avant.

L’envoi de courriels n’est pas un paramètre : il se configure sur le serveur. Voir
[Configurer l’envoi de courriels](email.md).
