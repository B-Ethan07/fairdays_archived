use engine::game::Game;
use engine::i18n::{self, t, Lang};
use engine::lore;
use engine::social;
use engine::stats::Stat;
use std::io::{self, Write};

fn print_birth(game: &Game, lang: Lang) {
    // TODO : appearance.describe(), summary() et parentage()
    // renvoient encore du français : à passer dans les fichiers de langue.
    let c = &game.player;
    println!("{}", t(lang, "birth.title", &[]));
    println!("{}", lore::birth_line(c.culture, lang));
    if let Some(line) = lore::subculture_line(c.culture, &c.subculture, lang) {
        println!("{line}");
    }
    println!("{}", lore::trait_line(c.culture, &c.subculture, lang));
    println!("{}", c.parentage());
    println!(
        "{}",
        t(
            lang,
            "birth.status",
            &[("class", social::label(lang, c.culture, &c.class))]
        )
    );
    println!(
        "{}",
        t(
            lang,
            "birth.appearance",
            &[("text", c.person.appearance.describe())]
        )
    );

    println!("\n{}", t(lang, "birth.stats", &[]));
    for (stat, value) in c.stats.iter() {
        println!(
            "{}",
            t(
                lang,
                "birth.stat_line",
                &[("name", stat.label(lang)), ("value", value.to_string())]
            )
        );
    }

    println!(
        "\n{}",
        t(lang, "birth.father", &[("text", c.family.father.summary())])
    );
    println!(
        "{}",
        t(lang, "birth.mother", &[("text", c.family.mother.summary())])
    );
    if c.family.siblings.is_empty() {
        println!("{}", t(lang, "birth.only_child", &[]));
    } else {
        println!("{}", t(lang, "birth.siblings", &[]));
        for s in &c.family.siblings {
            println!(
                "{}",
                t(lang, "birth.sibling_line", &[("text", s.summary())])
            );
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
    read_line();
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

/// Lit une ligne. Si l'entrée est fermée (Ctrl+Z / Ctrl+D), renvoie "q" pour quitter.
fn read_line() -> String {
    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(0) | Err(_) => "q".to_string(),
        Ok(_) => input.trim().to_string(),
    }
}

enum Action {
    Quit,
    /// Vieillir d'un an, en entraînant éventuellement un stat.
    Age(Option<Stat>),
}

/// Demande au joueur ce qu'il fait cette année.
fn ask_action(game: &Game, lang: Lang) -> Action {
    if !game.can_train() {
        print!("\n{}", i18n::prompt(lang));
        io::stdout().flush().unwrap();
        return if read_line() == "q" {
            Action::Quit
        } else {
            Action::Age(None)
        };
    }

    let all = Stat::ALL;
    println!("\n{}", t(lang, "ui.train_header", &[]));
    for (i, stat) in all.iter().enumerate() {
        println!(
            "{}",
            t(
                lang,
                "ui.train_option",
                &[
                    ("n", (i + 1).to_string()),
                    ("name", stat.label(lang)),
                    ("value", game.player.stats.get(*stat).to_string()),
                ]
            )
        );
    }

    loop {
        print!("{}", t(lang, "ui.train_prompt", &[]));
        io::stdout().flush().unwrap();
        let input = read_line();
        if input == "q" {
            return Action::Quit;
        }
        if input.is_empty() {
            return Action::Age(None);
        }
        let choice = input
            .parse::<usize>()
            .ok()
            .and_then(|n| n.checked_sub(1))
            .and_then(|i| all.get(i))
            .copied();
        match choice {
            Some(stat) => return Action::Age(Some(stat)),
            None => println!("{}", t(lang, "ui.invalid_choice", &[])),
        }
    }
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
        let training = match ask_action(&game, lang) {
            Action::Quit => break,
            Action::Age(training) => training,
        };

        let log = game.next_year(&mut rng, training);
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
