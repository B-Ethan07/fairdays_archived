use crate::i18n::Lang;
use crate::names::Culture;

/// Les noms propres (peuples, lieux) sont identiques dans toutes les langues.
/// Seuls les titres génériques et les descriptions sont traduits.
fn tr(lang: Lang, fr: &'static str, en: &'static str) -> &'static str {
    match lang {
        Lang::Fr => fr,
        Lang::En => en,
    }
}

pub struct Place {
    pub name: &'static str,
    pub description: &'static str,
}

pub struct CultureLore {
    pub name: &'static str,
    pub homeland: &'static str,
    pub description: &'static str,
    /// Le premier lieu est la capitale.
    pub places: [Place; 2],
}

pub fn world_title(lang: Lang) -> &'static str {
    tr(lang, "Les Terres d'Orhelm", "The Lands of Orhelm")
}

pub fn world_paragraphs(lang: Lang) -> [&'static str; 3] {
    [
        tr(
            lang,
            "Voilà trois siècles que le Grand Silence a fermé le ciel : les dragons ont disparu, les mages se sont tus, et les hommes ont appris à vivre sans eux. Il reste des ruines, des légendes, et des paysans qui jurent avoir vu des lumières dans les marais.",
            "Three centuries ago the Great Silence closed the sky: the dragons vanished, the mages fell quiet, and people learned to live without them. What remains are ruins, legends, and farmers who swear they have seen lights in the marshes.",
        ),
        tr(
            lang,
            "Aujourd'hui, trois peuples se partagent les Terres d'Orhelm. Ils se méfient les uns des autres, commercent quand même, et se font la guerre quand l'hiver dure trop longtemps.",
            "Today, three peoples share the Lands of Orhelm. They distrust one another, trade anyway, and go to war when winter lasts too long.",
        ),
        tr(
            lang,
            "Tu vas naître dans l'un d'eux. Tu ne choisiras ni ton peuple, ni ta famille, ni ton rang. Le reste dépendra de la chance, et de ce que tu en feras.",
            "You are about to be born into one of them. You will not choose your people, your family, or your rank. The rest depends on luck, and on what you make of it.",
        ),
    ]
}

pub fn culture_lore(culture: Culture, lang: Lang) -> CultureLore {
    match culture {
        Culture::Aldrenn => CultureLore {
            name: "Aldrenn",
            homeland: tr(lang, "Royaume d'Aldrenn", "Kingdom of Aldrenn"),
            description: tr(
                lang,
                "Peuple des plaines fertiles et des vallées du centre. Une noblesse de chevaliers y règne sur des villages de paysans et de serfs, sous l'autorité lointaine du roi et la bénédiction de l'Ordre de l'Aube.",
                "People of the fertile plains and central valleys. A knightly nobility rules over villages of peasants and serfs, under the distant authority of the king and the blessing of the Order of the Dawn.",
            ),
            places: [
                Place {
                    name: "Castelvaire",
                    description: tr(
                        lang,
                        "capitale du royaume, ville de pierre blanche au bord de la rivière Vaire.",
                        "capital of the kingdom, a city of white stone on the banks of the river Vaire.",
                    ),
                },
                Place {
                    name: "Marcheval",
                    description: tr(
                        lang,
                        "bourg de foire où les paysans viennent vendre leurs récoltes et leurs bêtes.",
                        "market town where peasants come to sell their harvests and livestock.",
                    ),
                },
            ],
        },
        Culture::Korvash => CultureLore {
            name: "Korvash",
            homeland: tr(lang, "Hautes-terres de Karnmoor", "Karnmoor Highlands"),
            description: tr(
                lang,
                "Clans des montagnes et des fjords du nord. Pas de roi : chaque clan obéit à son chef, et les querelles se règlent à l'assemblée ou à la hache. Les terres cultivables sont rares : on pêche, on forge, et parfois on pille.",
                "Clans of the northern mountains and fjords. There is no king: each clan obeys its chief, and quarrels are settled at the assembly or with an axe. Farmland is scarce, so people fish, forge, and sometimes raid.",
            ),
            places: [
                Place {
                    name: "Dun Korval",
                    description: tr(
                        lang,
                        "forteresse où les chefs de clan se réunissent chaque automne.",
                        "fortress where the clan chiefs gather every autumn.",
                    ),
                },
                Place {
                    name: "Skarnfjord",
                    description: tr(
                        lang,
                        "village de pêcheurs et de forgerons accroché au flanc d'un fjord.",
                        "village of fishermen and smiths clinging to the side of a fjord.",
                    ),
                },
            ],
        },
        Culture::Selvane => CultureLore {
            name: "Selvane",
            homeland: tr(lang, "Ligue de Selvara", "League of Selvara"),
            description: tr(
                lang,
                "Cités marchandes de la côte sud et de ses îles. Ici, peu de seigneurs de naissance, mais des guildes, des banquiers et des navires qui partent vers l'inconnu. L'argent compte plus que le sang, ou presque.",
                "Merchant cities of the southern coast and its islands. There are few lords by birth here, but guilds, bankers, and ships setting out for the unknown. Money matters more than blood, or nearly.",
            ),
            places: [
                Place {
                    name: "Selvara",
                    description: tr(
                        lang,
                        "cité aux canaux et aux entrepôts, gouvernée par le Conseil des Maîtres.",
                        "city of canals and warehouses, governed by the Council of Masters.",
                    ),
                },
                Place {
                    name: "Ambrisle",
                    description: tr(
                        lang,
                        "île de pêcheurs et de verriers, réputée pour son verre ambré.",
                        "island of fishermen and glassmakers, famous for its amber glass.",
                    ),
                },
            ],
        },
    }
}

/// Texte d'introduction complet de la partie, ligne par ligne.
pub fn intro_lines(lang: Lang) -> Vec<String> {
    let mut lines = Vec::new();

    lines.push(format!("=== {} ===", world_title(lang)));
    lines.push(String::new());
    for p in world_paragraphs(lang) {
        lines.push(p.to_string());
        lines.push(String::new());
    }

    lines.push(tr(lang, "--- Les peuples ---", "--- The peoples ---").to_string());
    for culture in Culture::ALL {
        let c = culture_lore(culture, lang);
        lines.push(String::new());
        lines.push(format!("* {} ({})", c.name, c.homeland));
        lines.push(format!("  {}", c.description));
        for place in &c.places {
            lines.push(format!("    - {} : {}", place.name, place.description));
        }
    }
    lines
}

/// Ligne affichée à la naissance pour situer le personnage dans le monde.
pub fn birth_line(culture: Culture, lang: Lang) -> String {
    let c = culture_lore(culture, lang);
    match lang {
        Lang::Fr => format!("Tu naîs chez les {} ({}).", c.name, c.homeland),
        Lang::En => format!("You are born among the {} ({}).", c.name, c.homeland),
    }
}

pub fn continue_prompt(lang: Lang) -> &'static str {
    tr(
        lang,
        "[Entrée] pour commencer ta vie > ",
        "[Enter] to begin your life > ",
    )
}
