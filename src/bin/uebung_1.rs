

fn aufgabe_1() -> f64 {
    let basis: i32 = 42;
    let mut basis = basis + 8;
    basis += 5;
    (basis as f64) / 2.0
}

fn aufgabe_2 () -> [i32; 6] {
    const MAX_PUNKTE: u32 = 100; // sollte außerhalb der funktion deklariert werden
    let mut messwerte: [i32; 6] = [-1; 6];
    messwerte[2] = MAX_PUNKTE as i32;
    return messwerte;
}

fn min_max(a: i32, b: i32) -> (i32, i32) {
    if a < b {
        (a, b)
    }else {
        (b, a)
    }
}

fn log_status(status_code: i32) -> () {
    println!("The status is {status_code}");
}

fn aufgabe_3 (a: i32, b: i32) {
    let (klein, gross) = min_max(a, b);
    log_status(klein);
    log_status(gross);
}

fn aufgabe_4(punkte: u32) {
    let kategorie = if punkte < 50 {
        "niedrig"
    } else if punkte < 80 {
        "mittel"
    } else {
        "hoch"
    };

    
    let bonus = {
        match kategorie {
            "niedrig" => 10,
            "mittel" => 25,
            "hoch" => 50,
            _ => 0,
        }
    };

    println!("Kategorie: {} Bonus: {}", kategorie, bonus);
}


fn aufgabe_5() {
    let mut n = 10;
    let treffer = loop {
        if n % 7 == 0 {
            break n;
        }
        n += 1;
    };
    println!("Erster Treffer: {treffer}");
}

fn aufgabe_6 () {
for i in 1..=15 {
    match i {
        n if n % 3 == 0 && n % 5 == 0 => println!("FizzBuzz"),
        n if n % 3 == 0 => println!("Fizz"),
        n if n % 5 == 0 => println!("Buzz"),
        _ => println!("{i}"),
    }
}
    let mut i = 3;
    while i > 0 {
        println!("Countdown {i}");
        i -= 1;
    }
}

fn main() {
    println!("{}", aufgabe_1());
    println!("{:?}", aufgabe_2());
    aufgabe_3(19, -4);
    aufgabe_3(1, 2);
    aufgabe_4(120);
    aufgabe_5();
    aufgabe_6();
}
