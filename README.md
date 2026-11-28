# Fairdays

A medieval-fantasy life simulation game written in Rust. Create a character,
live year by year, and experience family, work, health, inheritance, and
random life events.

## Features

- Five cultures with unique subcultures and social classes
- Character appearance, family, stats, and inheritance
- Annual aging and mortality
- Training, careers, promotions, and income
- Apprenticeships, marriage, illness, and magical encounters
- French and English interfaces
- Serde-based serializable game state

## Run

French interface:

```bash
cargo run -p cli
```

English interface:

```bash
cargo run -p cli -- --lang en
```

Show the opening introduction:

```bash
cargo run -p cli -- --intro
```

## Tests

```bash
cargo test --workspace
```

## Controls

- Press `Enter` to advance one year
- Choose a stat from `1` to `5` to train it
- Enter `h` to show all commands
- Add `w` to work hard (for example, `2w` to train stat 2 and work hard)
- Enter `a` for activities (coming soon)
- Enter `s` or `stats` to view the character sheet
- Enter `q` to quit

## Project structure

```text
engine/   Game engine and data
cli/      Console interface
```

World data is stored in `engine/data/world.json`. French and English translations
are in `engine/locales/fr.json` and `engine/locales/en.json`.
