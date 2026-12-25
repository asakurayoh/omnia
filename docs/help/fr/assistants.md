---
section: using
order: 7
---

# Connecter un assistant IA

Un assistant IA, comme Claude, peut chercher dans votre collection et répondre à vos questions : « Quels livres ai-je
ajoutés cette année? » Si vous le lui permettez, il peut aussi ajouter et modifier des items.

**Assistants** se trouve dans le menu de l’icône d’utilisateur, en haut à droite. Si vous ne le voyez pas, c’est
qu’aucun administrateur n’a activé les assistants.

## Connecter un assistant

1. Ouvrez **Assistants** et copiez l’adresse.
2. Dans votre assistant, ajoutez un connecteur, parfois appelé serveur MCP, et collez l’adresse.
3. L’assistant ouvre Omnia dans votre navigateur. Connectez-vous si Omnia vous le demande.
4. Vérifiez le nom de l’assistant, votre compte et le site où vous retournez. Si vous n’avez pas lancé cette connexion
   vous-même, sélectionnez **Annuler**.
5. Pour lui permettre d’écrire, cochez **Ajouter et modifier des items**.
6. Sélectionnez **Connecter**.

Un assistant sur Internet, comme claude.ai, peut seulement joindre un Omnia qui est lui aussi sur Internet, en HTTPS. Un
assistant qui s’exécute sur votre ordinateur, comme Claude Code, peut aussi utiliser celui de votre propre réseau.

Si Omnia affiche **Cet assistant ne peut pas se connecter**, suivez la raison donnée. Omnia accepte seulement les
assistants qui s’identifient par un document public sur Internet, comme le fait Claude; les autres ne peuvent pas se
connecter.

## Ce qu’il peut faire

| | **Lecture seule** | **Lecture et écriture** |
| --- | --- | --- |
| Chercher et ouvrir vos items, et les entités que tout le monde partage | Oui | Oui |
| Ajouter des items, avec une image | Non | Oui, avec votre approbation |
| Modifier vos items, et ajouter ou remplacer leur image | Non | Oui, avec votre approbation |
| Ajouter une entité, comme un auteur manquant | Non | Oui, avec votre approbation |
| Supprimer quoi que ce soit, modifier une entité ou retirer une image | Non | Non |
| Voir ou modifier les items de quelqu’un d’autre | Non | Non |

Il suit les mêmes règles que vous, mais il ne peut pas [enregistrer un ISBN ou un code-barres malgré
l’erreur](my-collection.md#remplir-les-champs) : vous seul pouvez le faire, dans le formulaire. Une image a les [mêmes
formats](my-collection.md#ajouter-une-image), jusqu’à 10 Mo depuis une adresse web, ou 8 Mo sous forme de fichier.

## Approuver ce qu’il écrit

Un assistant écrit en deux étapes. Il prépare d’abord ses modifications, ce qui n’enregistre rien, et reçoit un résumé
comme celui-ci. Ses phrases sont en anglais, mais vos types et vos propriétés gardent leur nom :

> **Add 1 author**
>
> - Dan Simmons
>
> **Add 2 books**
>
> - Dune, author Frank Herbert, year 1965, with an image
> - Hyperion, author Dan Simmons, year 1989 (new author: Dan Simmons)
>
> **Edit 1 book**
>
> - Neuromancer: year 1983 → 1984

Il doit vous le montrer en entier, au besoin traduit, et attendre votre réponse. Lisez chaque ligne, puis dites oui, ou
dites quoi corriger : il prépare alors un autre résumé. Une fois le résumé confirmé, Omnia enregistre exactement ce
qu’il dit.

Un résumé contient au plus 50 modifications, sert une seule fois et dure une heure. Si quelque chose qu’il contient
change entre-temps, comme un de ses items, un type d’items ou le nom d’un auteur, l’assistant doit le préparer de
nouveau.

**Omnia ne peut pas vérifier que l’assistant vous a montré le résumé.** Il le lui demande, mais seul l’assistant sait
s’il l’a fait. Plusieurs assistants posent aussi une question avant d’utiliser un outil qui écrit : gardez cette
question activée pour Omnia, et cochez **Ajouter et modifier des items** seulement pour un assistant en qui vous avez
confiance.

Ce qu’il a modifié s’affiche dans [l’historique de chaque item](my-collection.md#voir-lhistorique-dun-item), avec **Par
l’entremise de Claude** sous la modification.

## Déconnecter un assistant

Dans **Assistants**, sélectionnez **Déconnecter**, puis confirmez. L’assistant perd aussitôt son accès. Ce qu’il a
ajouté reste.

Pour changer ce qu’un assistant peut faire, déconnectez-le, puis connectez-le de nouveau.

Un assistant est aussi déconnecté quand :

- vous ne l’utilisez pas pendant 90 jours;
- l’adresse courriel de votre compte change;
- Omnia constate que son accès a peut-être été copié.

Quand un administrateur désactive les assistants, ils perdent tous leur accès, et le retrouvent si les assistants sont
réactivés.
