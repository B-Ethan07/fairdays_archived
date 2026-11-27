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
            &[
                ("class", social::label(lang, c.culture, &c.class)),
                ("rank", c.career_rank().to_string()),
            ]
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

fn print_character_stats(game: &Game, lang: Lang) {
    let c = &game.player;
    println!("\n{}", t(lang, "character_sheet.title", &[]));
    for (key, value) in [
        ("age", c.person.age.to_string()),
        ("health", c.health.to_string()),
        ("money", c.money.to_string()),
        ("reputation", c.reputation.to_string()),
        ("family_estate", c.family.estate.to_string()),
        (
            "culture",
            t(lang, &format!("cultures.{}.name", c.culture.id()), &[]),
        ),
        (
            "subculture",
            t(
                lang,
                &format!(
                    "cultures.{}.subcultures.{}.name",
                    c.culture.id(),
                    c.subculture
                ),
                &[],
            ),
        ),
        ("profession", social::label(lang, c.culture, &c.class)),
        ("rank", c.career_rank().to_string()),
        ("experience", c.career_experience.to_string()),
        (
            "married",
            t(
                lang,
                if c.married {
                    "character_sheet.yes"
                } else {
                    "character_sheet.no"
                },
                &[],
            ),
        ),
        (
            "apprenticed",
            t(
                lang,
                if c.apprenticed {
                    "character_sheet.yes"
                } else {
                    "character_sheet.no"
                },
                &[],
            ),
        ),
        (
            "graduated",
            t(
                lang,
                if c.graduated {
                    "character_sheet.yes"
                } else {
                    "character_sheet.no"
                },
                &[],
            ),
        ),
    ] {
        println!(
            "{}",
            t(
                lang,
                &format!("character_sheet.{key}"),
                &[("value", value)]
            )
        );
    }

    println!("\n{}", t(lang, "character_sheet.stats", &[]));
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
    Age {
        training: Option<Stat>,
        work_hard: bool,
    },
}

fn ask_work_hard(lang: Lang) -> Option<bool> {
    loop {
        print!("{}", t(lang, "ui.work_hard_prompt", &[]));
        io::stdout().flush().unwrap();
        match read_line().to_lowercase().as_str() {
            "o" | "oui" | "y" | "yes" => return Some(true),
            "" | "n" | "non" | "no" => return Some(false),
            "q" => return None,
            _ => println!("{}", t(lang, "ui.invalid_choice", &[])),
        }
    }
}

/// Demande au joueur ce qu'il fait cette année.
fn ask_action(game: &Game, lang: Lang) -> Action {
    if !game.can_train() {
        loop {
            print!("\n{}", i18n::prompt(lang));
            io::stdout().flush().unwrap();
            match read_line().to_lowercase().as_str() {
                "q" => return Action::Quit,
                "stats" | "s" => print_character_stats(game, lang),
                _ => {
                    return Action::Age {
                        training: None,
                        work_hard: false,
                    };
                }
            }
        }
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
        match input.to_lowercase().as_str() {
            "q" => return Action::Quit,
            "stats" | "s" => {
                print_character_stats(game, lang);
                continue;
            }
            _ => {}
        }
        let training = if input.is_empty() {
            None
        } else {
            let choice = input
                .parse::<usize>()
                .ok()
                .and_then(|n| n.checked_sub(1))
                .and_then(|i| all.get(i))
                .copied();
            match choice {
                Some(stat) => Some(stat),
                None => {
                    println!("{}", t(lang, "ui.invalid_choice", &[]));
                    continue;
                }
            }
        };
        let work_hard = if game.can_work_hard() {
            match ask_work_hard(lang) {
                Some(work_hard) => work_hard,
                None => return Action::Quit,
            }
        } else {
            false
        };
        return Action::Age {
            training,
            work_hard,
        };
    }
}

fn ask_event_choice(event: engine::event::LifeEvent, lang: Lang) -> u8 {
    println!("{}", i18n::life_event_prompt(event, lang));
    for choice in 0..2 {
        println!(
            "  {}. {}",
            choice + 1,
            i18n::life_event_choice(event, choice, lang)
        );
    }

    loop {
        print!("{}", t(lang, "ui.event_choice_prompt", &[]));
        io::stdout().flush().unwrap();
        match read_line().parse::<u8>() {
            Ok(1) => return 0,
            Ok(2) => return 1,
            _ => println!("{}", t(lang, "ui.invalid_choice", &[])),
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
        let (training, work_hard) = match ask_action(&game, lang) {
            Action::Quit => break,
            Action::Age {
                training,
                work_hard,
            } => (training, work_hard),
        };

        let log = game.next_year_with_effort(&mut rng, training, work_hard);
        println!(
            "\n{}",
            i18n::year_header(game.player.person.age, game.player.money, lang)
        );
        if log.is_empty() && game.pending_event().is_none() {
            println!("{}", i18n::no_event(lang));
        }
        for event in &log {
            println!("{}", i18n::render(event, lang));
        }
        if let Some(event) = game.pending_event() {
            let choice = ask_event_choice(event, lang);
            match game.resolve_event_choice(choice) {
                Ok(result) => println!("{}", i18n::render(&result, lang)),
                Err(_) => unreachable!("the CLI only submits valid event choices"),
            }
        }
        if game.is_over() {
            println!("\n{}", i18n::game_over(lang));
            break;
        }
    }
}
