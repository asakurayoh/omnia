---
section: using
order: 3
public: true
---

# Comment fonctionne la connexion

Omnia n’a ni mot de passe ni formulaire d’inscription. Cette page explique pourquoi, et ce que cela implique pour vous.

## Pas de mot de passe

Un mot de passe est un secret de plus à choisir, à retenir et à protéger, et il est souvent réutilisé d’un site à
l’autre. Omnia s’appuie plutôt sur ce que vous protégez déjà : votre compte Google ou votre boîte courriel. Pour vous
connecter, vous prouvez que vous contrôlez l’un des deux, en choisissant votre compte Google ou en saisissant un code
envoyé à votre adresse.

La sécurité de votre compte Omnia est donc celle de vos comptes courriel et Google. Protégez-les bien, par exemple avec
la validation en deux étapes.

## Pas d’inscription

Omnia contient une collection privée : il n’a donc pas d’inscription. Son seul compte est celui de l’administrateur,
créé à la configuration d’Omnia. Au besoin, la personne qui a installé Omnia change son adresse depuis le serveur.
Seul ce compte peut se connecter.

Pour la même raison, la page de connexion ne dit jamais si une adresse a un compte : elle indique avoir envoyé un code
dans tous les cas. Quelqu’un qui essaie des adresses n’apprend rien.

## Codes par courriel

Un code est court à taper, fonctionne une seule fois et expire après 10 minutes. Omnia limite le nombre de codes qu’il
envoie et le nombre de codes erronés qu’il accepte, de sorte qu’on ne peut pas en deviner un. Les robots simples sont
aussi écartés du formulaire.

Les codes n’existent que si le serveur peut envoyer des courriels. Sinon, la page de connexion ne les propose pas.

## Google

Avec Google, Omnia associe le compte Google à votre compte Omnia par son adresse courriel vérifiée, puis retient ce
lien : changer votre adresse chez Google par la suite ne vous empêche pas d’entrer. Un administrateur peut réserver la
connexion Google aux comptes d’une organisation Google Workspace.

## Changer son adresse

Puisque votre adresse courriel sert à prouver qui vous êtes, la changer est doublement protégée : la nouvelle adresse
doit être confirmée par un lien, et l’ancienne reçoit un lien pour annuler le changement pendant 3 jours. Une fois
connecté, la page d’aide **Changer son nom, son courriel ou son thème** explique comment faire.

## Ce qu’Omnia consigne

Omnia consigne chaque connexion et déconnexion, avec l’adresse IP d’où elle vient, dans un journal d’activité que les
administrateurs peuvent consulter. Les changements de votre adresse courriel y sont aussi consignés. Une tentative
refusée va plutôt dans les journaux du serveur, avec l’adresse courriel essayée et l’adresse IP, jamais le code.
