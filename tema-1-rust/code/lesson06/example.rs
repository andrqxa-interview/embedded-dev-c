// Урок 6. Цикли: зворотний відлік, розряд батареї, пошук, сітка карти.
// Збірка: rustc --edition 2024 example.rs && ./example

fn main() {
    println!("=== for: зворотний відлік ===");
    for i in (1..=3).rev() {
        print!("{i} ");
    }
    println!("СТАРТ");

    println!("=== while: розряд батареї ===");
    let mut battery = 100;
    let mut minute = 0;
    while battery > 20 {
        battery -= 15; // те саме, що battery = battery - 15
        minute += 1;
        println!("хв {minute}: заряд {battery}%");
    }
    println!("Повернення на базу після {minute} хв");

    println!("=== loop: спроби зв'язку ===");
    let mut attempt = 0;
    let connected = loop {
        attempt += 1;
        let signal = attempt >= 3; // імітація: зв'язок з'являється на 3-й спробі
        println!("спроба {attempt}: {}", if signal { "є зв'язок" } else { "немає" });
        if signal {
            break true; // loop повертає значення через break
        }
        if attempt >= 5 {
            break false;
        }
    };
    println!("з'єднано: {connected}");

    println!("=== break і continue ===");
    let readings = [12, -1, 15, 999, 14, 13]; // -1 = збій датчика, 999 = кінець даних
    let mut sum = 0;
    let mut count = 0;
    for r in readings {
        if r == -1 {
            continue; // пропустити збій, перейти до наступного
        }
        if r == 999 {
            break; // кінець даних - вийти з циклу
        }
        sum += r;
        count += 1;
    }
    println!("врахованих показань: {count}, сума: {sum}");

    println!("=== вкладені цикли: сітка 3x4 ===");
    for y in 0..3 {
        for x in 0..4 {
            print!("({x},{y}) ");
        }
        println!();
    }

    println!("=== мітки: вихід з обох циклів ===");
    let obstacle = (2, 1);
    'search: for y in 0..3 {
        for x in 0..4 {
            if (x, y) == obstacle {
                println!("перешкода в ({x},{y}) - зупиняю пошук");
                break 'search; // вийти з ЗОВНІШНЬОГО циклу
            }
        }
    }
}
