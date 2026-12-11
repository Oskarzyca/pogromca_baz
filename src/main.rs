use std::error::Error;
use std::io;
use rand::seq::IndexedRandom;

fn main() -> Result<(), Box<dyn Error>> {
    let mut rng = rand::rng();
    let mut rdr = csv::ReaderBuilder::new()
        .delimiter(b';')        // Separator jako bajt (u8)
        .from_path("bases/quiz.csv")?;

    //let naglowki = rdr.headers()?.clone();
    //println!("Nagłówki: {:?}", naglowki);

    // for wynik in rdr.records() {
    //     let rekord = wynik?;
    //     // Bezpieczny dostęp po indeksie (zwraca Option<&str>)
    //     let pytanie = rekord.get(0).unwrap_or("");
    //     let odpowiedzi = [rekord.get(1).unwrap_or(""),
    //     rekord.get(2).unwrap_or(""),
    //     rekord.get(3).unwrap_or(""),
    //     rekord.get(4).unwrap_or(""),
    //     rekord.get(5).unwrap_or(""),
    //     rekord.get(6).unwrap_or(""),];
    //     println!("{} | {:?}", pytanie, odpowiedzi);
    // }
    println!("Podaj ilość pytań: ");
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    let ile = input.trim().parse::<usize>()?;

    let mut wszystkie_pytania: Vec<_> = Vec::new();
    for wynik in rdr.records(){
        let p = wynik?;
        let pytanie = p.get(0).unwrap_or("");
        let odpowiedzi = [p.get(1).unwrap_or(""),
        p.get(2).unwrap_or(""),
        p.get(3).unwrap_or(""),
        p.get(4).unwrap_or(""),
        p.get(5).unwrap_or(""),
        p.get(6).unwrap_or(""),];
        let poprawna = p.get(7).unwrap_or("");
        wszystkie_pytania.push((pytanie.to_string(), odpowiedzi.map(|s| s.to_string()), poprawna.to_string()));
    }

    let wybrane_pytania = wszystkie_pytania
    .sample(&mut rng, ile)
    .cloned()
    .collect::<Vec<_>>();

    //println!("{:?}", wybrane_pytania);
    for (pytanie, odpowiedzi, poprawna) in wybrane_pytania {
        println!("Pytanie: {}", pytanie);
        for (i, odp) in odpowiedzi.iter().enumerate() {
            match i {
                0 => println!("a. {}", odp),
                1 => println!("b. {}", odp),
                2 => println!("c. {}", odp),
                3 => println!("d. {}", odp),
                4 => println!("e. {}", odp),
                5 => println!("f. {}", odp),
                _ => (),
            }
        }
        println!("Podaj poprawną odpowiedź: ");
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        input = input.trim().to_string();
        match input.as_str() {
            "a" | "b" | "c" | "d" | "e" | "f" => {
                let index = match input.as_str() {
                    "a" => "1",
                    "b" => "2",
                    "c" => "3",
                    "d" => "4",
                    "e" => "5",
                    "f" => "6",
                    _ => unreachable!(),
                };
                if index == poprawna {
                    print!("\x1B[2J");
                    println!("Poprawna odpowiedź!");
                } else {
                    print!("\x1B[2J");
                    println!("Niepoprawna odpowiedź. Poprawna odpowiedź to: {}", odpowiedzi[poprawna.parse::<usize>().unwrap_or(0) - 1]);
                }
            },
            _ => println!("Niepoprawny wybór. Wybierz a, b, c, d, e lub f."),
        }
    }

    Ok(())
}