use engine::career::Apprenticeship;
use engine::game::Game;
use engine::i18n::{self, t, Lang};
use engine::lore;
use engine::social;
use engine::stats::Stat;
use std::io::{self, Write};

fn print_birth(game: &Game, lang: Lang) {
    let c = &game.player;
    println!("{}", t(lang, "birth.title", &[]));
    println!("{}", lore::birth_line(c.culture, lang));
    if let Some(line) = lore::subculture_line(c.culture, &c.subculture, lang) {
        println!("{line}");
    }
    println!("{}", lore::trait_line(c.culture, &c.subculture, lang));
    println!("{}", c.parentage(lang));
    println!(
        "{}",
        t(
            lang,
            "birth.status",
            &[
                ("class", social::label(lang, c.culture, &c.class)),
                ("rank", c.class_data().rank.to_string()),
            ]
        )
    );
    println!(
        "{}",
        t(
            lang,
            "birth.appearance",
            &[("text", c.person.appearance.describe(lang))]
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
        t(lang, "birth.father", &[("text", c.family.father.summary(lang))])
    );
    println!(
        "{}",
        t(lang, "birth.mother", &[("text", c.family.mother.summary(lang))])
    );
    if c.family.siblings.is_empty() {
        println!("{}", t(lang, "birth.only_child", &[]));
    } else {
        println!("{}", t(lang, "birth.siblings", &[]));
        for s in &c.family.siblings {
            println!(
                "{}",
                t(lang, "birth.sibling_line", &[("text", s.summary(lang))])
            );
        }
    }
}

fn yes_no(lang: Lang, value: bool) -> String {
    t(
        lang,
        if value {
            "character_sheet.yes"
        } else {
            "character_sheet.no"
        },
        &[],
    )
}

fn print_character_stats(game: &Game, lang: Lang) {
    let c = &game.player;

    // Métier et rang : « sans emploi » et un tiret quand le personnage ne travaille pas.
    let career_name = match c.career.career.as_deref() {
        Some(id) if c.career.is_employed() => i18n::career_name(lang, id),
        _ => t(lang, "careers.none", &[]),
    };
    let rank_name = match (c.career.career.as_deref(), c.career.rank_id()) {
        (Some(career), Some(rank)) => i18n::rank_name(lang, career, rank),
        _ => "-".to_string(),
    };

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
        ("class", social::label(lang, c.culture, &c.class)),
        ("profession", career_name),
        ("rank", rank_name),
        ("experience", c.career.experience.to_string()),
        ("performance", c.career.performance.to_string()),
        ("married", yes_no(lang, c.married)),
        (
            "apprenticed",
            yes_no(lang, c.career.apprenticeship != Apprenticeship::Never),
        ),
        (
            "graduated",
            yes_no(lang, c.career.apprenticeship == Apprenticeship::Graduated),
        ),
    ] {
        println!(
            "{}",
            t(lang, &format!("character_sheet.{key}"), &[("value", value)])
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

fn parse_action_input(input: &str, can_work_hard: bool) -> Option<(Option<Stat>, bool)> {
    let mut training = None;
    let mut work_hard = false;

    for key in input.to_lowercase().chars() {
        match key {
            '1'..='5' if training.is_none() => {
                training = Some(*Stat::ALL.get(key as usize - '1' as usize)?);
            }
            'h' if !work_hard && can_work_hard => work_hard = true,
            _ => return None,
        }
    }

    Some((training, work_hard))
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
        let prompt = if game.can_work_hard() {
            "ui.action_prompt"
        } else {
            "ui.train_prompt"
        };
        print!("{}", t(lang, prompt, &[]));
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

        let Some((training, work_hard)) = parse_action_input(&input, game.can_work_hard()) else {
            println!("{}", t(lang, "ui.invalid_choice", &[]));
            continue;
        };
        return Action::Age {
            training,
            work_hard,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn action_shortcuts_can_be_combined() {
        let (training, work_hard) = parse_action_input("2H", true).unwrap();
        assert_eq!(training, Some(Stat::ALL[1]));
        assert!(work_hard);
    }

    #[test]
    fn work_hard_shortcut_can_be_used_alone() {
        assert_eq!(parse_action_input("h", true), Some((None, true)));
    }

    #[test]
    fn invalid_or_unavailable_shortcuts_are_rejected() {
        assert_eq!(parse_action_input("hh", true), None);
        assert_eq!(parse_action_input("h", false), None);
    }
}

/// Pose la question de l'événement en attente et renvoie l'index du choix
/// (parmi `pending_choices()`), ou None si le joueur quitte.
fn ask_event_choice(game: &Game, lang: Lang) -> Option<usize> {
    let def = game.pending_event()?;
    let choices = game.pending_choices();

    println!("{}", i18n::life_event_prompt(&def.id, lang));
    for (i, choice) in choices.iter().enumerate() {
        println!(
            "  {}. {}",
            i + 1,
            i18n::life_event_choice(&def.id, &choice.id, lang)
        );
    }

    loop {
        print!("{}", t(lang, "ui.event_choice_prompt", &[]));
        io::stdout().flush().unwrap();
        let input = read_line();
        if input.eq_ignore_ascii_case("q") {
            return None;
        }
        match input.parse::<usize>() {
            Ok(n) if (1..=choices.len()).contains(&n) => return Some(n - 1),
            _ => println!("{}", t(lang, "ui.invalid_choice", &[])),
        }
    }
}

fn main() {
    let lang = lang_from_args();
    if has_flag("--intro") {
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
        // Les événements passifs sont déjà dans le journal.
        for event in &log {
            println!("{}", i18n::render(event, lang));
        }
        // Un événement à choix attend la décision du joueur.
        if game.pending_event().is_some() {
            let Some(index) = ask_event_choice(&game, lang) else {
                break;
            };
            match game.resolve_event_choice(&mut rng, index) {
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
