---
section: administration
order: 1
permission: manage item types
---

# Gérer les types d’items

Les types d’items se gèrent depuis **Types d’items**, dans l’en-tête. Chaque type s’affiche sous forme de carte, avec
son nom et son nombre de propriétés. Pour savoir à quoi servent les types et les propriétés, voir
[Types d’items, propriétés et items](concepts.md).

## Créer un type d’item

1. Sélectionnez **Nouveau type d’item**, ou **Créer un type d’item** s’il n’y en a encore aucun.
2. Remplissez la définition :
   - **Nom au singulier** et **Nom au pluriel**, comme `Figurine` et `Figurines`. Omnia propose le pluriel; quand les
     règles du français et de l’anglais diffèrent, il propose les deux.
   - **Genre en français**, pour accorder les textes avec le nom, comme « Nouvelle figurine ».
   - **Slug**, qui suit le pluriel tant que vous ne le changez pas. Il doit être unique parmi les types d’items.
3. Sélectionnez **Propriétés →**. Si le slug est déjà utilisé, Omnia le signale à cette étape.
4. Ajoutez au moins une propriété : sélectionnez **Ajouter une propriété**, remplissez son libellé, sa sorte et si elle
   est obligatoire, puis sélectionnez **Ajouter**. Glissez les propriétés par leur poignée pour les ordonner.
5. Sélectionnez **Créer**.

## Modifier un type d’item

Sur la carte du type :

- **Modifier** ouvre sa définition : noms, genre et slug. Renommer un type garde son slug : changez le slug vous-même au
  besoin.
- **Propriétés** ouvre ses propriétés : ajoutez-en, modifiez-les, supprimez-les ou réordonnez-les, puis sélectionnez
  **Enregistrer**. Rien ne change tant que vous n’enregistrez pas.

## Réordonner les types d’items

Glissez une carte par sa poignée pour la déplacer. Le nouvel ordre est enregistré aussitôt.

## Supprimer un type d’item

Sélectionnez le bouton de suppression de la carte (la corbeille), puis **Supprimer**. Ses propriétés sont aussi
supprimées, et c’est irréversible.

## Règles

- Un slug se compose de lettres minuscules et de chiffres, en mots reliés par un seul trait d’union, comme
  `bandes-dessinees`.
- Le slug d’une propriété est unique dans son type; deux types peuvent tous deux avoir une propriété `auteur`.
- Pour les sortes de propriétés, voir [Sortes de propriétés](property-kinds.md).
