# Fairdays

Jeu de simulation de vie **médiéval** dans le style de BitLife, écrit en Rust.
On naît dans une famille (serf, artisan, noble...), on vieillit année par année, on voit sa famille vivre et mourir, on hérite.

Le projet sépare strictement la **logique de jeu** (moteur) de l'**affichage** (CLI), pour pouvoir brancher plus tard d'autres interfaces (TUI, web, mobile).

---

## Structure du workspace

```
fairdays/
├── Cargo.toml              # workspace (engine + cli)
├── engine/                 # bibliothèque : toute la logique du jeu
│   └── src/
│       ├── lib.rs          # déclare les modules
│       ├── game.rs         # état global + boucle annuelle (next_year)
│       ├── character.rs    # Character, Family, génération de la naissance
│       ├── person.rs       # Person (nom, âge, genre, apparence, mortalité)
│       ├── appearance.rs   # cheveux / yeux / peau + hérédité
│       ├── names.rs        # Culture, Gender, listes de prénoms
│       ├── social.rs       # SocialClass + patrimoine de départ
│       └── event.rs        # événements aléatoires (à compléter)
└── cli/
    └── src/main.rs         # interface console (affichage + saisie)
```

## Principes d'architecture

1. **Le moteur n'affiche rien.** Il renvoie des `Vec<String>` (le journal de l'année) que l'interface affiche comme elle veut.
2. **Le moteur ne crée jamais son propre RNG.** Toutes les fonctions aléatoires reçoivent `rng: &mut impl Rng`. Cela permet des parties reproductibles (seed) et des tests déterministes. Seul `cli` appelle `rand::rng()`.
3. **Tout l'état est sérialisable** (`Serialize`/`Deserialize` via serde) : prêt pour les sauvegardes.
4. **Les textes visibles par le joueur sont en français**, directement dans le moteur pour l'instant (`label()`, `sibling_label()`, `child_label()`, messages du log). Voir « Pistes » pour l'i18n.
5. **Les données de jeu sont des tables simples** (`match` sur des plages, `POOL` avec doublons pour pondérer) : facile à équilibrer sans toucher à la logique.

## Modèle de données

```
Game
└── player: Character
    ├── person: Person          // le joueur lui-même
    ├── culture: Culture        // French | English
    ├── class: SocialClass      // Serf, Peasant, Artisan, Merchant, Gentry, Noble
    ├── family: Family
    │   ├── father: Person
    │   ├── mother: Person
    │   ├── siblings: Vec<Person>
    │   └── estate: i32         // patrimoine en deniers, transmis à la mort des 2 parents
    ├── health: i32             // 100 à la naissance (pas encore utilisé)
    ├── money: i32              // 0 à la naissance
    └── reputation: i32         // 0 à la naissance (pas encore utilisé)

Person { name, gender, age, alive, appearance }
Appearance { hair: HairColor, eyes: EyeColor, skin: SkinTone }
```

## Modules en détail

### `game.rs`
- `Game::new(rng)` : crée une partie (`Character::born`).
- `Game::is_over()` : vrai si le joueur est mort.
- `Game::next_year(rng) -> Vec<String>` : avance d'un an. Ordre des étapes :
  1. Le joueur vieillit et peut mourir (si oui, on retourne immédiatement).
  2. Les parents vieillissent / peuvent mourir.
  3. Les frères et sœurs vieillissent / peuvent mourir.
  4. Naissance possible d'un nouveau frère/sœur (20 % par an si père et mère vivants et mère entre 16 et 40 ans).
  5. Héritage quand **les deux parents sont morts** : le patrimoine est divisé entre le joueur et ses frères/sœurs vivants, la part du joueur est ajoutée à `money`, `estate` passe à 0.
- `tick(person, rng) -> bool` : vieillit une personne d'un an, renvoie `true` si elle meurt cette année.

### `character.rs`
- `Character::born(rng)` génère toute la situation de départ :
  culture, genre, classe sociale, parents (mère 17–35 ans, père 0–10 ans de plus), 0 à 4 aînés (la mère avait au moins 16 ans à leur naissance), apparence héritée, patrimoine.
- `Character::parentage()` : « Mirel, fille de Jean et de Marie » (gère `de` / `d'` devant une voyelle).

### `person.rs`
- `Person::new(rng, culture, gender, age, appearance)`.
- `death_chance()` : probabilité annuelle de mort par tranche d'âge :

  | Âge | Probabilité |
  |---|---|
  | 0–4 | 6 % |
  | 5–14 | 1,2 % |
  | 15–39 | 0,8 % |
  | 40–54 | 2 % |
  | 55–64 | 5 % |
  | 65–74 | 12 % |
  | 75+ | 25 % |

- `child_label()` (fils/fille), `sibling_label()` (Ton frère / Ta sœur), `summary()` (ligne descriptive pour l'affichage).

### `appearance.rs`
- Trois enums (`HairColor`, `EyeColor`, `SkinTone`) avec un `POOL` pondéré (valeur répétée = plus fréquente) et un `label()` français.
- `Appearance::random` pour les parents, `Appearance::inherit` pour les enfants : pour chaque trait, 45 % père / 45 % mère / 10 % aléatoire (`pick`).

### `names.rs`
- `Culture` (French, English) et `Gender` (Male, Female) avec `random()`.
- `random_name(rng, culture, gender)` : tirage dans 4 listes de 10 prénoms.

### `social.rs`
- `SocialClass::random` : Serf 40 %, Paysan libre 30 %, Artisan 12 %, Marchand 8 %, Petite noblesse 8 %, Noble 2 %.
- `starting_estate(rng)` : patrimoine de départ en deniers (Serf 5–20 ... Noble 2000–8000).

### `event.rs`
Déclaré dans `lib.rs` mais **son contenu n'était pas fourni lors de la rédaction de ce README**. À documenter ici une fois relu.

### `cli/src/main.rs`
- Affiche la naissance (`print_birth`) : filiation, classe, apparence, parents, fratrie.
- Boucle : `Entrée` = un an de plus, `q` = quitter. Affiche l'âge, l'argent et le journal de l'année. S'arrête à la mort du joueur.

## Dépendances et pièges

- **`rand` récent (0.10)** : les imports utilisent `rand::RngExt` (pour `random_range`, `random_bool`) et `rand::seq::IndexedRandom` (pour `choose`). Ne pas « corriger » vers l'ancienne API (`gen_range`, `SliceRandom`).
- `serde` avec `derive` sur tous les types d'état.
- Unité monétaire : le **denier** (`i32`).

## Lancer le jeu

```bash
cargo run -p cli
```

## Dette technique / points à surveiller

- `game.rs` : variables `father_was_alive` / `mother_was_alive` calculées puis ignorées (`let _ = ...`) : à supprimer ou à utiliser (ex. message « orphelin de père »).
- `Character.health` et `reputation` existent mais ne sont modifiés nulle part.
- `Culture` n'implémente pas `PartialEq`/`Eq` (contrairement à `Gender`).
- L'âge du joueur est 0 à la naissance, les aînés ont un âge positif (années d'écart) : cohérent, mais le joueur ne peut pas avoir de cadets autrement que par le tirage annuel de naissance.
- `Appearance::inherit` tire toujours 3 valeurs aléatoires même quand elles ne sont pas utilisées (sans conséquence, mais change le flux du RNG si on fait des seeds reproductibles : ne pas modifier à la légère).
- Les héritiers ne comptent que les frères/sœurs **vivants** au moment où les deux parents sont morts ; les morts ne laissent pas de descendance.

## Pistes pour la suite

- Système d'événements (`event.rs`) : choix du joueur, conséquences sur `health`, `money`, `reputation`.
- Métiers / activités selon la classe sociale et l'âge ; mariage, enfants du joueur.
- Épidémies, guerres, famines, impôts seigneuriaux (la peste, par exemple, modifie `death_chance`).
- Faire dépendre `death_chance` de la classe sociale et de `health`.
- Sauvegarde / chargement (serde est déjà en place).
- i18n : sortir les textes français du moteur (clés + fichier de traduction) si d'autres langues sont envisagées.
- Tests unitaires avec RNG seedé (`StdRng::seed_from_u64`).

## Conventions pour les prochaines sessions

- Toute nouvelle fonction aléatoire prend `rng: &mut impl Rng`.
- Toute nouvelle structure d'état dérive `Debug, Clone, Serialize, Deserialize`.
- Le moteur renvoie du texte/des données ; **seul `cli` fait `println!`**.
- Ajouter un module = le déclarer dans `engine/src/lib.rs` et le documenter ici.
