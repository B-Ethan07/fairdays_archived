use engine::career::Apprenticeship;
use engine::game::{Game, TRAINING_MIN_AGE};
use engine::i18n::{self, t, Lang};
use engine::social;
use engine::stats::Stat;
use engine::{activities, lore};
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
        t(
            lang,
            "birth.father",
            &[("text", c.family.father.summary(lang))]
        )
    );
    println!(
        "{}",
        t(
            lang,
            "birth.mother",
            &[("text", c.family.mother.summary(lang))]
        )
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

fn print_lore(lang: Lang) {
    for line in lore::intro_lines(lang) {
        println!("{line}");
    }
}

fn print_intro(lang: Lang) {
    println!();
    print_lore(lang);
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
        activity: Option<String>,
    },
}

fn parse_action_input(
    input: &str,
    can_train: bool,
    can_work_hard: bool,
) -> Option<(Option<Stat>, bool)> {
    let mut training = None;
    let mut work_hard = false;

    for key in input.to_lowercase().chars() {
        match key {
            '1'..='5' if can_train && training.is_none() => {
                training = Some(*Stat::ALL.get(key as usize - '1' as usize)?);
            }
            'w' if !work_hard && can_work_hard => work_hard = true,
            _ => return None,
        }
    }

    Some((training, work_hard))
}

fn print_help(lang: Lang) {
    println!("\n{}", t(lang, "ui.help_header", &[]));
    println!("{}", t(lang, "ui.help_advance", &[]));
    println!("{}", t(lang, "ui.help_train", &[]));
    println!("{}", t(lang, "ui.help_training_menu", &[]));
    println!("{}", t(lang, "ui.help_lore", &[]));
    println!("{}", t(lang, "ui.help_activity", &[]));
    println!("{}", t(lang, "ui.help_stats", &[]));
    println!("{}", t(lang, "ui.help_work", &[]));
    println!("{}", t(lang, "ui.help_quit", &[]));
}

fn can_train_at_age(age: u32) -> bool {
    age >= TRAINING_MIN_AGE
}

fn can_train_now(game: &Game) -> bool {
    !game.is_over() && can_train_at_age(game.player.person.age)
}

fn print_training_options(game: &Game, lang: Lang) {
    if !can_train_now(game) {
        println!("{}", t(lang, "ui.training_unavailable", &[]));
        return;
    }

    println!("\n{}", t(lang, "ui.train_header", &[]));
    for (i, stat) in Stat::ALL.iter().enumerate() {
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
}

/// Demande au joueur ce qu'il fait cette année.
fn ask_action(game: &Game, lang: Lang) -> Action {
    let can_train = can_train_now(game);
    let can_work_hard = game.can_work_hard();

    loop {
        let prompt = if can_train && can_work_hard {
            "ui.action_prompt"
        } else if can_train {
            "ui.train_prompt"
        } else {
            "ui.prompt"
        };
        print!("\n{}", t(lang, prompt, &[]));
        io::stdout().flush().unwrap();
        let input = read_line().to_lowercase();
        match input.as_str() {
            "q" => return Action::Quit,
            "h" => {
                print_help(lang);
                continue;
            }
            "l" => {
                print_lore(lang);
                continue;
            }
            "t" => {
                print_training_options(game, lang);
                continue;
            }
            "a" => {
                if let Some(id) = ask_activity(game, lang) {
                    return Action::Age {
                        training: None,
                        work_hard: false,
                        activity: Some(id),
                    };
                }
                continue;
            }
            "s" | "stats" => {
                print_character_stats(game, lang);
                continue;
            }
            "w" if !can_work_hard => {
                println!("{}", t(lang, "ui.work_unavailable", &[]));
                continue;
            }
            _ => {}
        }

        let Some((training, work_hard)) = parse_action_input(&input, can_train, can_work_hard)
        else {
            println!("{}", t(lang, "ui.invalid_choice", &[]));
            continue;
        };
        return Action::Age {
            training,
            work_hard,
            activity: None,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn action_shortcuts_can_be_combined() {
        let (training, work_hard) = parse_action_input("2W", true, true).unwrap();
        assert_eq!(training, Some(Stat::ALL[1]));
        assert!(work_hard);
    }

    #[test]
    fn work_hard_shortcut_can_be_used_alone() {
        assert_eq!(parse_action_input("w", true, true), Some((None, true)));
    }

    #[test]
    fn invalid_or_unavailable_shortcuts_are_rejected() {
        assert_eq!(parse_action_input("ww", true, true), None);
        assert_eq!(parse_action_input("w", true, false), None);
        assert_eq!(parse_action_input("2", false, false), None);
    }

    #[test]
    fn empty_input_advances_without_optional_actions() {
        assert_eq!(parse_action_input("", false, false), Some((None, false)));
    }

    #[test]
    fn training_is_not_available_until_age_six() {
        assert!(!can_train_at_age(5));
        assert!(can_train_at_age(6));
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
        if input.eq_ignore_ascii_case("h") {
            print_help(lang);
            continue;
        }
        if input.eq_ignore_ascii_case("l") {
            print_lore(lang);
            continue;
        }
        if input.eq_ignore_ascii_case("t") {
            print_training_options(game, lang);
            continue;
        }
        if input.eq_ignore_ascii_case("q") {
            return None;
        }
        match input.parse::<usize>() {
            Ok(n) if (1..=choices.len()).contains(&n) => return Some(n - 1),
            _ => println!("{}", t(lang, "ui.invalid_choice", &[])),
        }
    }
}

fn ask_activity(game: &Game, lang: Lang) -> Option<String> {
    let list = activities::available(game);
    if list.is_empty() {
        println!("{}", t(lang, "ui.activity_unavailable", &[]));
        return None;
    }
    println!("\n{}", t(lang, "ui.activity_header", &[]));
    for (i, d) in list.iter().enumerate() {
        println!("  {}. {}", i + 1, i18n::activity_label(&d.id, lang));
    }
    print!("{}", t(lang, "ui.activity_prompt", &[]));
    io::stdout().flush().unwrap();
    match read_line().parse::<usize>() {
        Ok(n) if (1..=list.len()).contains(&n) => Some(list[n - 1].id.clone()),
        _ => None, // vide ou invalide : retour au prompt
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
        let (training, work_hard, activity) = match ask_action(&game, lang) {
            Action::Quit => break,
            Action::Age {
                training,
                work_hard,
                activity,
            } => (training, work_hard, activity),
        };

        let log = game.next_year_with_effort(&mut rng, training, activity.as_deref(), work_hard);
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
