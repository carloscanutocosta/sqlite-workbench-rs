# SQLite Workbench

> **[Português](README.pt-PT.md)** · **[English](../../README.md)** · **Français**

Application de bureau pour explorer et éditer des bases de données SQLite, développée en Rust avec [egui](https://github.com/emilk/egui).

## Fonctionnalités

- **Ouvrir des bases de données** — fichiers `.db`, `.sqlite`, `.sqlite3`
- **Onglet Données** — parcourir, filtrer, trier et paginer les enregistrements ; édition, insertion et suppression en ligne
- **Onglet Schéma** — afficher l'instruction SQL CREATE de chaque table
- **Onglet Statistiques** — statistiques par colonne (nombre de lignes, valeurs nulles, valeurs uniques, min/max/moyenne, valeurs les plus fréquentes) ; export en JSON
- **Éditeur SQL** — exécuter des requêtes libres, autocomplétion des mots-clés et des noms de tables/colonnes, raccourci Ctrl+Entrée, historique et requêtes favorites
- **Import CSV** — charger un fichier CSV dans une nouvelle table (séparateur `;`, UTF-8)
- **Export CSV / JSON** — exporter la vue courante ou les résultats d'une requête SQL
- **Créer une table** — fenêtre de dialogue visuelle avec définition des colonnes et prise en charge des clés étrangères
- **Renommer / supprimer des tables** — via le menu contextuel (clic droit)
- **Vue MRD** — diagramme entité-association affichant les tables et les clés étrangères
- **Compacter** — optimiser et réduire la taille du fichier de base de données (VACUUM), après confirmation
- **Vérifier l'intégrité** — détecter la corruption et les clés étrangères rompues, sans modifier le fichier
- **Thème sombre / clair** — basculable en cours d'exécution
- **Interface multilingue** — Portugais et Anglais

## Installation

Téléchargez la dernière version depuis [Releases](https://github.com/carloscanutocosta/sqlite-workbench-rs/releases) : l'exécutable ou un ZIP pour Windows, ou un TAR.GZ pour Linux, avec un `SHA256SUMS.txt` pour les vérifier. L'application est portable : extrayez l'archive et lancez `sqlite-workbench-rs`. Pas à pas, en portugais : [guide d'installation](../installation-guide.md).

L'exécutable Windows n'a pas de signature numérique : SmartScreen peut afficher un avertissement la première fois.

## Utilisation

L'interface est disponible en portugais et en anglais. Ouvrez une base de données via **File → Load .DB**. Les tâches sont décrites dans le [manuel d'utilisation](../manuals/user/) (en portugais).

| Raccourci | Action |
|-----------|--------|
| `Ctrl+Entrée` | Exécuter la requête SQL |
| `Ctrl` + `+` / `Ctrl` + `-` | Agrandir / réduire (non enregistré) |

Les paramètres (langue, thème, lignes par page) sont sauvegardés dans `settings.json`, l'historique des requêtes dans `history.json` et les favoris dans `favorites.json`, dans le dossier courant : à côté de l'exécutable lorsqu'il est lancé par double-clic.

## Développement

Nécessite [Rust](https://rustup.rs/) 1.95 ou supérieur.

```bash
cargo run --release        # compiler et lancer
./scripts/verificar.sh     # ce que vérifie la CI : fmt, Clippy, tests, cargo deny, secrets
```

Voir [CONTRIBUTING.md](../../CONTRIBUTING.md) et le [guide de développement](../manuals/development/) (en portugais).

## Documentation et décisions

La documentation du projet se trouve dans [docs/](../README.md), en portugais. Les décisions sont dans [docs/adr](../adr) ; les travaux prévus dans le [ROADMAP](../../ROADMAP.md) et les changements dans le [CHANGELOG](../../CHANGELOG.md).

## Licence

Distribué sous la [Licence Publique de l'Union Européenne v1.2](https://interoperable-europe.ec.europa.eu/collection/eupl/eupl-text-eupl-12) (EUPL-1.2).
