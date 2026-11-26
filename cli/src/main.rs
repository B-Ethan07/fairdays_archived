use engine::game::Game;
use std::io::{self, Write};

fn print_birth(game: &Game) {
    let c = &game.player;
    println!("=== Une vie commence ===");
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

fn main() {
    let mut rng = rand::rng();
    let mut game = Game::new(&mut rng);
    print_birth(&game);

    loop {
        print!("\n[Entrée] pour vieillir d'un an, q pour quitter > ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        if input.trim() == "q" {
            break;
        }

        let log = game.next_year(&mut rng);
        println!(
            "\n--- {} ans (argent : {} deniers) ---",
            game.player.person.age, game.player.money
        );
        if log.is_empty() {
            println!("Une année passe sans événement notable.");
        }
        for line in log {
            println!("{line}");
        }
        if game.is_over() {
            println!("\nFin de la partie.");
            break;
        }
    }
}
