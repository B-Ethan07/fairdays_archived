use engine::character::Character;

fn main() {
    let mut rng = rand::rng();
    let perso = Character::born(&mut rng);
    println!(
        "{}, né(e) de {} et {}",
        perso.name, perso.father.name, perso.mother.name
    );
    println!("{:?}", perso);
}
