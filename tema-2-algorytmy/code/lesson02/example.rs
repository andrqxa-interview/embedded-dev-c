// Урок 2. Масиви: пошук, сума, мінімум і максимум.
// Збірка: rustc --edition 2024 example.rs && ./example

// Лінійний пошук: індекс першого показу, вищого за threshold, або None
fn find_first_above(data: &[i32], threshold: i32) -> Option<usize> {
    for i in 0..data.len() {
        if data[i] > threshold {
            return Some(i); // знайшли - одразу виходимо
        }
    }
    None // не знайшли
}

// Лінійний пошук точного значення - тим самим шаблоном, але через ітератор
fn find_value(data: &[i32], value: i32) -> Option<usize> {
    data.iter().position(|&x| x == value)
}

// Сума всіх елементів (i64 - щоб довгий лог не переповнив суму)
fn sum(data: &[i32]) -> i64 {
    let mut total = 0;
    for &x in data {
        total += x as i64;
    }
    total
}

// Середнє; для порожнього зрізу - 0 (ділити на нуль не можна!)
fn average(data: &[i32]) -> f64 {
    if data.is_empty() {
        return 0.0;
    }
    sum(data) as f64 / data.len() as f64
}

// Індекс максимуму; для порожнього зрізу - None
fn index_of_max(data: &[i32]) -> Option<usize> {
    if data.is_empty() {
        return None;
    }
    let mut best = 0; // припускаємо, що максимум - перший елемент
    for i in 1..data.len() {
        if data[i] > data[best] {
            best = i;
        }
    }
    Some(best)
}

// Індекс мінімуму; для порожнього зрізу - None
fn index_of_min(data: &[i32]) -> Option<usize> {
    let mut best = None;
    for (i, &x) in data.iter().enumerate() {
        match best {
            Some(b) if data[b] <= x => {} // старий чемпіон не гірший - лишаємо
            _ => best = Some(i),
        }
    }
    best
}

// Скільки показів нижче порогу
fn count_below(data: &[i32], threshold: i32) -> usize {
    data.iter().filter(|&&x| x < threshold).count()
}

// Зріз у функції пам'ятає свою довжину
fn show_slice(data: &[i32]) {
    println!(
        "у функції: data.len() = {}, саме посилання &[i32] займає {} байтів (адреса + довжина)",
        data.len(),
        size_of::<&[i32]>()
    );
}

fn main() {
    // Лог висоти, м (запис раз на секунду)
    let altitude = [0, 12, 35, 61, 88, 104, 120, 118, 121, 95, 60, 22, 0];
    // Лог заряду батареї, %
    let battery = [100, 98, 95, 91, 87, 84, 80, 77, 73, 70, 66, 63, 61];

    println!("Записів у лозі: {}", altitude.len());
    println!(
        "size_of_val(&altitude): {} байтів = {} елементів по {} байти",
        size_of_val(&altitude),
        altitude.len(),
        size_of::<i32>()
    );
    show_slice(&altitude);

    println!("\n--- Пошук ---");
    if let Some(i) = find_first_above(&altitude, 100) {
        println!("Вперше вище 100 м: секунда {i} (висота {} м)", altitude[i]);
    }
    println!("Вперше вище 500 м: {:?}", find_first_above(&altitude, 500));
    println!("Висота 118 м: {:?}", find_value(&altitude, 118));

    println!("\n--- Сума і середнє ---");
    println!("Сума висот: {}", sum(&altitude));
    println!("Середня висота: {:.4} м", average(&altitude));
    println!("Середнє порожнього логу: {:.1}", average(&[]));

    println!("\n--- Мінімум і максимум ---");
    if let Some(i) = index_of_max(&altitude) {
        println!("Макс. висота: {} м на секунді {i}", altitude[i]);
    }
    if let Some(i) = index_of_min(&battery) {
        println!("Мін. заряд: {}% на секунді {i}", battery[i]);
    }
    let (first, last) = (battery[0], battery[battery.len() - 1]);
    println!("Заряд на початку: {first}%, в кінці: {last}%");
    println!("Витрачено: {}%", first - last);
    println!("Секунд із зарядом < 75%: {}", count_below(&battery, 75));

    println!("\n--- Те саме готовими методами ---");
    println!(
        "max = {:?}, min = {:?}",
        altitude.iter().max(),
        battery.iter().min()
    );
    let total: i32 = altitude.iter().sum();
    println!("сума = {total}");
}
