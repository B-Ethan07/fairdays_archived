use engine::game::Game;
use engine::i18n::{self, Lang};
use engine::lore;
use std::io::{self, Write};

fn print_birth(game: &Game, lang: Lang) {
    // TODO : localiser aussi ces libellés (parentage, class.label, appearance...)
    let c = &game.player;
    println!("=== Une vie commence ===");
    println!("{}", lore::birth_line(c.culture, lang));
    println!("{}", c.parentage());
    println!("Statut : famille de {}", c.class.label());
    println!("Apparence : {}", c.person.appearance.describe());
    println!("\nPère : {}", c.family.father.summary());
    println!("Mère : {}", c.family.mother.summary());
    if c.family.siblings.is_empty() {
        println!("Tu es enfant unique.");
    } else {
        println!("Frères et sœurs :");
        for s in &c.family.siblings {
            println!("  - {}", s.summary());
        }
    }
}

fn print_intro(lang: Lang) {
    println!();
    for line in lore::intro_lines(lang) {
        println!("{line}");
    }
    print!("\n{}", lore::continue_prompt(lang));
    io::stdout().flush().unwrap();
    let mut wait = String::new();
    io::stdin().read_line(&mut wait).unwrap();
    println!();
}

/// Lit `--lang fr|en` dans les arguments. Défaut : français.
fn lang_from_args() -> Lang {
    let args: Vec<String> = std::env::args().collect();
    args.iter()
        .position(|a| a == "--lang")
        .and_then(|i| args.get(i + 1))
        .and_then(|code| Lang::parse(code))
        .unwrap_or_default()
}

fn has_flag(flag: &str) -> bool {
    std::env::args().any(|a| a == flag)
}

fn main() {
    let lang = lang_from_args();
    if !has_flag("--skip-intro") {
        print_intro(lang);
    }

    let mut rng = rand::rng();
    let mut game = Game::new(&mut rng);
    print_birth(&game, lang);

    loop {
        print!("\n{}", i18n::prompt(lang));
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        if input.trim() == "q" {
            break;
        }

        let log = game.next_year(&mut rng);
        println!(
            "\n{}",
            i18n::year_header(game.player.person.age, game.player.money, lang)
        );
        if log.is_empty() {
            println!("{}", i18n::no_event(lang));
        }
        for event in &log {
            println!("{}", i18n::render(event, lang));
        }
        if game.is_over() {
            println!("\n{}", i18n::game_over(lang));
            break;
        }
    }
}
