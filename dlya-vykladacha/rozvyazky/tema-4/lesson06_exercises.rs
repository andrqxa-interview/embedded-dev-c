// Тема 4, урок 6. Вправи: геозони, генерація маршрутів, батарея на маршрут.
// РОЗВ'ЯЗОК для викладача — усі перевірки мають бути [OK].
// Збірка: rustc --edition 2024 lesson06_exercises.rs && ./lesson06_exercises

/// Точка в метрах від дому
#[derive(Debug, Clone, Copy, PartialEq)]
struct PointM {
    north_m: f64,
    east_m: f64,
}

const fn p(north_m: f64, east_m: f64) -> PointM {
    PointM { north_m, east_m }
}

// Вправа 1 (★): точка всередині кола (межа — «всередині»)? Порівнюй квадрати відстаней.
fn in_circle(p: PointM, center: PointM, radius_m: f64) -> bool {
    let (dn, de) = (p.north_m - center.north_m, p.east_m - center.east_m);
    dn * dn + de * de <= radius_m * radius_m
}

// Вправа 2 (★★): точка всередині полігона? Метод променя (ray casting), див. теорію уроку.
// Менше 3 вершин — не полігон, false.
fn in_polygon(p: PointM, poly: &[PointM]) -> bool {
    if poly.len() < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = poly.len() - 1;
    for (i, a) in poly.iter().enumerate() {
        let b = poly[j];
        if (a.north_m > p.north_m) != (b.north_m > p.north_m) {
            let x = a.east_m + (p.north_m - a.north_m) * (b.east_m - a.east_m) / (b.north_m - a.north_m);
            if p.east_m < x {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}

// Вправа 3 (★★): квадрат зі стороною side_m з центром у домі: 4 вершини в порядку
// північний захід, північний схід, південний схід, південний захід. side_m <= 0 — порожньо.
fn square_route(side_m: f64) -> Vec<PointM> {
    if side_m <= 0.0 {
        return Vec::new();
    }
    let h = side_m / 2.0;
    vec![p(h, -h), p(h, h), p(-h, h), p(-h, -h)]
}

// Вправа 4 (★★): довжина маршруту: від дому (0,0) через усі точки по черзі і, якщо
// return_home, назад додому. Порожній маршрут — 0. Підказка: dn.hypot(de).
fn route_length(route: &[PointM], return_home: bool) -> f64 {
    let mut total = 0.0;
    let mut prev = p(0.0, 0.0);
    for r in route {
        total += (r.north_m - prev.north_m).hypot(r.east_m - prev.east_m);
        prev = *r;
    }
    if return_home {
        total += prev.north_m.hypot(prev.east_m);
    }
    total
}

// Вправа 5 (★★★): «змійка» (як косарка: обстеження поля) у прямокутнику width_m x height_m
// з центром у домі. Колонки — із заходу на схід з кроком step_m, від east = -width/2,
// поки east <= width/2 + 0.001. Для кожної колонки — 2 точки:
//   парна колонка (0, 2, ...):   спершу південь (-height/2), потім північ (+height/2);
//   непарна (1, 3, ...):         спершу північ, потім південь.
// Не більше max точок. step_m <= 0 або розміри <= 0 — порожньо (і жодного нескінченного циклу!).
fn snake_route(width_m: f64, height_m: f64, step_m: f64, max: usize) -> Vec<PointM> {
    let mut out = Vec::new();
    if step_m <= 0.0 || width_m <= 0.0 || height_m <= 0.0 {
        return out;
    }
    let (south, north) = (-height_m / 2.0, height_m / 2.0);
    let mut east = -width_m / 2.0;
    let mut column = 0;
    while east <= width_m / 2.0 + 0.001 && out.len() + 2 <= max {
        if column % 2 == 0 {
            out.extend([p(south, east), p(north, east)]);
        } else {
            out.extend([p(north, east), p(south, east)]);
        }
        east += step_m;
        column += 1;
    }
    out
}

// Вправа 6 (★★★): чи вистачить батареї облетіти маршрут?
//   час, год = route_m / speed_m_s / 3600;   потрібно, мА*год = current_a * час * 1000
//   доступно, мА*год = capacity_mah - used_mah - capacity_mah * reserve_percent / 100
// Вистачає, якщо потрібно <= доступно. speed_m_s <= 0 — false.
fn enough_battery(route_m: f64, speed_m_s: f64, current_a: f64, capacity_mah: f64, used_mah: f64, reserve_percent: f64) -> bool {
    if speed_m_s <= 0.0 {
        return false;
    }
    let needed = current_a * route_m / speed_m_s / 3600.0 * 1000.0;
    needed <= capacity_mah - used_mah - capacity_mah * reserve_percent / 100.0
}

fn near(a: f64, b: f64, eps: f64) -> bool {
    (a - b).abs() <= eps
}

fn main() {
    let mut failed = 0;
    let mut check = |ok: bool, name: &str| {
        if ok {
            println!("[OK]   {name}");
        } else {
            println!("[FAIL] {name}");
            failed += 1;
        }
    };

    let home = p(0.0, 0.0);
    check(in_circle(p(30.0, 40.0), home, 60.0), "1: (30,40) у колі 60 м (відстань 50)");
    check(in_circle(p(30.0, 40.0), home, 50.0), "1: рівно на межі (50 м) — всередині");
    check(!in_circle(p(30.0, 40.0), home, 49.9), "1: коло 49.9 м — зовні");
    check(in_circle(p(105.0, 5.0), p(100.0, 0.0), 10.0), "1: коло не в домі: центр (100,0)");

    let zone = [p(30.0, 10.0), p(50.0, 10.0), p(50.0, 40.0), p(30.0, 40.0)];
    check(in_polygon(p(40.0, 25.0), &zone), "2: (40,25) у прямокутній зоні");
    check(!in_polygon(p(40.0, 50.0), &zone), "2: (40,50) — праворуч від зони");
    check(!in_polygon(p(10.0, 25.0), &zone), "2: (10,25) — південніше зони");
    // Г-подібна зона (увігнута): «виріз» у правому верхньому куті
    let l_zone = [p(0.0, 0.0), p(0.0, 30.0), p(10.0, 30.0), p(10.0, 10.0), p(30.0, 10.0), p(30.0, 0.0)];
    check(in_polygon(p(5.0, 20.0), &l_zone), "2: Г-зона: (5,20) у нижній «ніжці»");
    check(in_polygon(p(20.0, 5.0), &l_zone), "2: Г-зона: (20,5) у лівій «ніжці»");
    check(!in_polygon(p(20.0, 20.0), &l_zone), "2: Г-зона: (20,20) у вирізі — зовні");
    check(!in_polygon(p(1.0, 1.0), &zone[..2]), "2: 2 вершини — не полігон");

    let sq = square_route(40.0);
    check(
        sq == [p(20.0, -20.0), p(20.0, 20.0), p(-20.0, 20.0), p(-20.0, -20.0)],
        "3: квадрат 40 м: (20,-20), (20,20), (-20,20), (-20,-20)",
    );
    check(square_route(0.0).is_empty(), "3: сторона 0 — порожньо");
    check(near(route_length(&sq, true), 176.57, 0.01), "4: квадрат з поверненням — 176.57 м");
    check(near(route_length(&sq, false), 148.28, 0.01), "4: без повернення — 148.28 м");
    check(near(route_length(&[], true), 0.0, 1e-9), "4: порожній маршрут — 0");

    let snake = snake_route(40.0, 60.0, 20.0, 32);
    check(snake.len() == 6, "5: поле 40 x 60, крок 20 -> 3 колонки, 6 точок");
    check(
        snake.len() == 6 && snake[0] == p(-30.0, -20.0) && snake[2] == p(30.0, 0.0) && snake[5] == p(30.0, 20.0),
        "5: змійка: пд-пн, пн-пд, пд-пн",
    );
    check(snake_route(40.0, 60.0, 0.0, 32).is_empty(), "5: крок 0 -> 0 точок (без зависання)");
    check(snake_route(40.0, 60.0, 5.0, 4).len() == 4, "5: не більше max точок");

    check(enough_battery(1000.0, 10.0, 15.0, 5000.0, 0.0, 20.0), "6: 1 км — вистачає");
    check(!enough_battery(20000.0, 10.0, 15.0, 5000.0, 1000.0, 20.0), "6: 20 км після 1000 мА*год — ні");
    check(!enough_battery(1000.0, 0.0, 15.0, 5000.0, 0.0, 20.0), "6: швидкість 0 — false");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}
