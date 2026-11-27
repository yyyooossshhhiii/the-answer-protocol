# GIT cheat sheet

## Conventional Commits TL;DR
 
Afin de garder un espace de travail partagé propre et facile à débugger, je propose que nous suivions la convention des [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/). C'est une façon simple d'écrire nos messages de commit, selon cette structure :
 
```bash
<type>[scope optionnel]: <description>
# ex: feat(login): add login command         (avec scope)
# ex: fix: prevent crash on empty input      (sans scope)
```
 
- **type** : la nature du changement (`feat`, `fix`, `docs`... voir [Types de commits](#types-de-commits)).
- **scope** : la partie du projet concernée, entre parenthèses. Les `[ ]` signifient "optionnel" et ne s'écrivent pas.
- **description** : ce que fait le commit, en une ligne courte, avec un verbe à l'impératif (add, remove, create, fix...).
Ça permet de lire l'historique d'un coup d'œil et de retrouver plus vite le commit qui a introduit un bug.
 
Pour les noms de branches, nous reprenons les mêmes types, sans scope : le deux-points `:` est remplacé par un slash `/` et les espaces par des tirets `-`. (# ex: feat/user-login)

## /!\ Important

- **Jamais** de commit ni de push direct sur `main`.
- 1 feature ou 1 gros fix = **1 branche**.
- Tout passe par une **pull request** (PR), commentée et review par les mates.
- Une branche contient uniquement des commits **en rapport avec son sujet**.

## Workflow

### 1. Partir d'un `main` à jour

```bash
git switch main
git pull
```

### 2. Créer sa branche

```bash
git switch -c feat/nom-de-la-feature 
# ex: git switch -c feat/user-login
```

### 3. Travailler et commit

```bash
git status
git diff
git add <fichiers>
# ex: git add src/main.rs src/login.rs
# ex: git add src/				# (tout un dossier)
git commit -m "feat: add login command"
```

### 4. Push

```bash
git push -u origin feat/nom-de-la-feature	# la première fois
# ex: git push -u origin feat/user-login
git push					# ensuite

```

### 5. Ouvrir la PR

Sur GitHub : **Compare & pull request**, base `main`, puis ajouter les reviewers.

### 6. Après le merge

```bash
git switch main
git pull
git branch -d feat/nom-de-la-feature		# efface la branche locale
```

Si la PR a été mergée en *squash* ou *rebase*, `-d` peut refuser : vérifier que la PR est bien mergée, puis utiliser `-D`.

## Noms de branches

Format : `type/description-courte`

- `feat/user-login`
- `fix/server-crash-on-disconnect`
- `docs/readme`
- `refactor/command-parser`

## Conventional Commits

Format :

```
type(scope): description
```

Le `scope` est optionnel.

| Type | Usage |
|---|---|
| `feat` | nouvelle fonctionnalité |
| `fix` | correction de bug |
| `docs` | documentation |
| `style` | formatage, sans changement de logique |
| `refactor` | réécriture sans nouvelle feature ni fix |
| `perf` | amélioration des performances |
| `test` | ajout ou modification de tests |
| `build` | dépendances, système de build |
| `ci` | intégration continue |
| `chore` | maintenance diverse |
| `revert` | annulation d'un commit |

- Description courte, à l'impératif : `add`, pas `added`.
- 1 commit = 1 changement logique.
- *Breaking change* : ajouter `!`, par exemple `feat!: change message format`.

Exemple de branche `feat/chat` :

```
feat(chat): add private messages
test(chat): cover empty message
fix(chat): reject unknown recipient
docs(chat): document msg command
```

## Pull requests

### Auteur

- Titre au format conventional commit : `feat(chat): add private messages`.
- Description : **quoi**, **pourquoi**, **comment tester**.
- PR petite et centrée sur un seul sujet.
- Le code compile et les tests passent avant de demander la review.
- Répondre à **chaque** commentaire.
- Ne pas merger sans l'approbation d'un mate.

### Reviewer

- Lire le code et le tester en local.
- Laisser au moins un commentaire utile.
- Critiquer le code, pas la personne (sauf si c'est Léo, on le critique lui directement).
- Préciser si un point est **bloquant** ou une simple **suggestion**.
- Terminer par **Approve** ou **Request changes**.

Tester la branche d'un mate :

```bash
git fetch
git switch nom-de-sa-branche
git pull
```

## Mettre sa branche à jour et gérer les conflits

Depuis sa branche, avec tout son travail commit :

```bash
git fetch origin
git merge origin/main
```

En cas de conflit :

1. `git status` pour voir les fichiers concernés.
2. Corriger les blocs `<<<<<<<`, `=======`, `>>>>>>>`.
3. `git add <fichiers>`
4. `git commit`
5. `git push`

Pour abandonner le merge : `git merge --abort`.

## En cas d'erreur

| Problème | Solution |
|---|---|
| Retirer un fichier du `add` | `git restore --staged <fichier>` |
| Corriger le dernier message (non pushé) | `git commit --amend -m "fix: ..."` |
| Annuler le dernier commit (non pushé), garder le code | `git reset --soft HEAD~1` |
| Annuler un commit déjà pushé sur sa branche | `git revert <hash>` |
| Mettre de côté du travail en cours | `git stash`, puis `git stash pop` |
| Modifs non commit sur `main` | `git switch -c feat/ma-branche` |

Commits faits sur `main` par erreur (non pushés) :

```bash
git switch -c feat/ma-branche   # la branche garde les commits
git branch -f main origin/main  # main revient à l'état distant
```

## À ne jamais faire

- `git push --force` sur une branche partagée.
- Commit des secrets (mots de passe, tokens, `.env`).
- Commit des fichiers générés (`target/` en Rust).
- Des messages comme `update`, `wip` ou `fix stuff`.

## Protéger `main` sur GitHub (à faire une fois)

**Settings → Branches** (ou **Rules → Rulesets**), sur `main` :

- exiger une pull request avant de merger ;
- exiger au moins 1 approbation ;
- exiger la résolution des conversations ;
- bloquer les force push.

---

N'hésitez a compléter cette cheat sheet au fur et a mesure si vous avez des résolu des choses qui ne sont pas dans ce guide.
