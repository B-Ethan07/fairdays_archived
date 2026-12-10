# Fairdays

Fairdays is a life simulation set in a medieval-fantasy world.
Each game creates a character and advances year by year, including their
family, education, career, abilities, and the events that shape their life.

The application is built with Vue 3 and TypeScript. The game engine is
serializable and stores its state as TypeScript/JSON-compatible data.

## Features

- Five cultures: Atheria, the Iron Khanate, the Verridian Imperium,
  the Azure Archipelago, and Eldhor
- Subcultures, social classes, ancestry, and family inheritance
- Generated appearance, names, gender, stats, wealth, and family relationships
- Family aging, mortality, siblings, and the birth of new brothers or sisters
- Education, stat training, activities, hard work, and intensive study
- Apprenticeships, careers, promotions, income, and health effects
- Random events, consequential choices, and a chronological life log
- Automatic playback at 1×, 2×, or 4× speed
- Responsive interfaces for desktop and mobile screens
- French and English interface support
- A visual theme adapted to the character's culture

## Installation

Install the dependencies:

```bash
npm install
```

Start the development application:

```bash
npm run dev
```

## Commands

```bash
npm run dev    # Vite development server
npm run build  # TypeScript check and production build
npm test       # Vitest test suite
```

## Usage

1. From the home screen, choose "Be born".
2. Review the character's birth certificate.
3. Begin life to open the game screen.
4. Advance one year or start automatic playback.
5. Plan training, an activity, hard work, or intensive study.
6. Resolve choice-based events when they appear.

On mobile, character, work, family, and activity information is available
through the bottom panels.

## Project structure

```text
src/
  components/  Vue screens and components
  composables/ Vue composables
  engine/      Game engine, data, and tests
  i18n/        English and French translations
  stores/      Pinia game state
  styles/      Themes, variables, and global styles
```

World and event data is primarily stored in `src/engine/data/`. Translation
files are grouped under `src/i18n/locales/`.
