// Урок 6. Розв'язки вправ: сітка, BFS, відновлення шляху.
// Збірка: rustc --edition 2024 lesson06_exercises.rs && ./lesson06_exercises

const MAX_ROWS: usize = 8;
const MAX_COLS: usize = 16;
const MAX_CELLS: usize = MAX_ROWS * MAX_COLS;

// Клітинка: row росте на південь, col - на схід; row = 0 - північ.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Cell {
    row: usize,
    col: usize,
}

// Карта довільного розміру (до MAX_ROWS x MAX_COLS): розмір зберігаємо в полях.
// Copy: копія карти - просто let copy = *g;
#[derive(Clone, Copy)]
struct Grid {
    rows: usize,
    cols: usize,
    cells: [[u8; MAX_COLS]; MAX_ROWS], // cells[row][col]
}

impl Grid {
    // Готова функція: заповнити Grid з рядків (усі однакової довжини, не більше за MAX_*).
    fn load(lines: &[&str]) -> Grid {
        let mut g = Grid {
            rows: lines.len(),
            cols: lines.first().map_or(0, |l| l.len()),
            cells: [[b' '; MAX_COLS]; MAX_ROWS],
        };
        for (r, line) in lines.iter().enumerate() {
            g.cells[r][..line.len()].copy_from_slice(line.as_bytes());
        }
        g
    }

    fn row_str(&self, r: usize) -> &[u8] {
        &self.cells[r][..self.cols]
    }
}

// Напрямки: північ, південь, захід, схід
const DR: [isize; 4] = [-1, 1, 0, 0];
const DC: [isize; 4] = [0, 0, -1, 1];

type Parents = [[Option<Cell>; MAX_COLS]; MAX_ROWS];

// Вправа 1 (★). Чи лежить клітинка (row, col) всередині карти?
// row і col знакові: сусід зліва від col = 0 має col = -1.
// Не забудь про від'ємні індекси і про порожню карту (rows == 0).
fn in_bounds(g: &Grid, row: isize, col: isize) -> bool {
    row >= 0 && col >= 0 && (row as usize) < g.rows && (col as usize) < g.cols
}

fn is_free(g: &Grid, row: isize, col: isize) -> bool {
    in_bounds(g, row, col) && g.cells[row as usize][col as usize] != b'#'
}

// Готова функція: сусід у напрямку d (0..4), якщо він вільний.
fn neighbor(g: &Grid, c: Cell, d: usize) -> Option<Cell> {
    let (r, col) = (c.row as isize + DR[d], c.col as isize + DC[d]);
    if is_free(g, r, col) {
        Some(Cell {
            row: r as usize,
            col: col as usize,
        })
    } else {
        None
    }
}

// Вправа 2 (★). Скільки вільних сусідів (N, S, W, E) у клітинки c?
// Сусід за межами карти або '#' - не рахується. Використай neighbor (або DR, DC та is_free).
fn count_free_neighbors(g: &Grid, c: Cell) -> usize {
    (0..4).filter(|&d| neighbor(g, c, d).is_some()).count()
}

// Вправа 3 (★★). Довжина найкоротшого шляху (у кроках) від start до goal.
// Якщо ціль недосяжна або start/goal стоять на '#' - None. Якщо start == goal - Some(0).
// Напиши BFS сам: let mut dist = [[None::<usize>; MAX_COLS]; MAX_ROWS];
// і черга let mut queue = [Cell::default(); MAX_CELLS]; з індексами head/tail.
fn bfs_distance(g: &Grid, start: Cell, goal: Cell) -> Option<usize> {
    if !is_free(g, start.row as isize, start.col as isize)
        || !is_free(g, goal.row as isize, goal.col as isize)
    {
        return None;
    }
    let mut dist = [[None::<usize>; MAX_COLS]; MAX_ROWS];
    let mut queue = [Cell::default(); MAX_CELLS];
    let (mut head, mut tail) = (0, 1);
    queue[0] = start;
    dist[start.row][start.col] = Some(0);
    while head < tail {
        let cur = queue[head];
        head += 1;
        let d_cur = dist[cur.row][cur.col]?;
        if cur == goal {
            return Some(d_cur);
        }
        for d in 0..4 {
            if let Some(n) = neighbor(g, cur, d)
                && dist[n.row][n.col].is_none()
            {
                dist[n.row][n.col] = Some(d_cur + 1);
                queue[tail] = n;
                tail += 1;
            }
        }
    }
    None
}

// Готова функція (нічого не змінюй): BFS, що заповнює таблицю "батьків".
// parent[r][c] - клітинка, з якої прийшли в (r, c). Для старту і недосяжних: None.
fn bfs_parents(g: &Grid, start: Cell) -> Parents {
    let mut parent = [[None; MAX_COLS]; MAX_ROWS];
    let mut visited = [[false; MAX_COLS]; MAX_ROWS];
    let mut queue = [Cell::default(); MAX_CELLS];
    let (mut head, mut tail) = (0, 1);
    queue[0] = start;
    visited[start.row][start.col] = true;
    while head < tail {
        let cur = queue[head];
        head += 1;
        for d in 0..4 {
            if let Some(n) = neighbor(g, cur, d)
                && !visited[n.row][n.col]
            {
                visited[n.row][n.col] = true;
                parent[n.row][n.col] = Some(cur);
                queue[tail] = n;
                tail += 1;
            }
        }
    }
    parent
}

// Вправа 4 (★★). Віднови шлях від start до goal (включно з обома) за таблицею parent.
// Іди від goal по parent до start, записуючи клітинки в path, потім розверни path[..n].
// Поверни кількість клітинок. Якщо goal != start і parent[goal] == None - ціль
// недосяжна, повертай 0. Якщо шлях не влазить у path.len() клітинок - теж 0.
fn restore_path(parent: &Parents, start: Cell, goal: Cell, path: &mut [Cell]) -> usize {
    let mut n = 0;
    let mut cur = goal;
    loop {
        if n == path.len() {
            return 0;
        }
        path[n] = cur;
        n += 1;
        if cur == start {
            break;
        }
        match parent[cur.row][cur.col] {
            Some(p) => cur = p,
            None => return 0,
        }
    }
    path[..n].reverse();
    n
}

// Вправа 5 (★). Намалюй шлях на КОПІЇ карти: let mut out = *g; потім усі клітинки шляху,
// КРІМ першої та останньої, заміни на b'*'. Поверни копію. Оригінал не змінюй
// (а він і не зміниться: g - це &Grid, змінювати його компілятор не дасть).
fn draw_path(g: &Grid, path: &[Cell]) -> Grid {
    let mut out = *g;
    if path.len() > 2 {
        for c in &path[1..path.len() - 1] {
            out.cells[c.row][c.col] = b'*';
        }
    }
    out
}

// Вправа 6 (★★★). Відстань (у кроках) до НАЙБЛИЖЧОЇ клітинки з символом target
// (наприклад, b'C' - зарядна станція). Якщо жодна не досяжна - None.
// Підказка: звичайний BFS від start; щойно дістали з черги клітинку з target - це відповідь.
fn nearest_target(g: &Grid, start: Cell, target: u8) -> Option<usize> {
    let mut dist = [[None::<usize>; MAX_COLS]; MAX_ROWS];
    let mut queue = [Cell::default(); MAX_CELLS];
    let (mut head, mut tail) = (0, 1);
    queue[0] = start;
    dist[start.row][start.col] = Some(0);
    while head < tail {
        let cur = queue[head];
        head += 1;
        let d_cur = dist[cur.row][cur.col]?;
        if g.cells[cur.row][cur.col] == target {
            return Some(d_cur);
        }
        for d in 0..4 {
            if let Some(n) = neighbor(g, cur, d)
                && dist[n.row][n.col].is_none()
            {
                dist[n.row][n.col] = Some(d_cur + 1);
                queue[tail] = n;
                tail += 1;
            }
        }
    }
    None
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
    let cell = |row, col| Cell { row, col };

    let map = Grid::load(&["S..#....", ".#.#.##.", ".#...#..", ".####.#.", "......#G"]);
    let empty = Grid::load(&[]);

    check(
        in_bounds(&map, 0, 0) && in_bounds(&map, 4, 7),
        "1: кути всередині",
    );
    check(
        !in_bounds(&map, -1, 0) && !in_bounds(&map, 0, -1),
        "1: від'ємні індекси - зовні",
    );
    check(
        !in_bounds(&map, 5, 0) && !in_bounds(&map, 0, 8),
        "1: за правим і нижнім краєм - зовні",
    );
    check(!in_bounds(&empty, 0, 0), "1: порожня карта");

    check(
        count_free_neighbors(&map, cell(0, 0)) == 2,
        "2: кут (0,0) - 2 вільні сусіди",
    );
    check(
        count_free_neighbors(&map, cell(2, 7)) == 3,
        "2: (2,7) біля краю - 3 вільні сусіди",
    );
    check(
        count_free_neighbors(&map, cell(4, 7)) == 1,
        "2: ціль у куті з перешкодою - 1",
    );

    check(
        bfs_distance(&map, cell(0, 0), cell(4, 7)) == Some(15),
        "3: S -> G = 15 кроків",
    );
    check(
        bfs_distance(&map, cell(0, 0), cell(0, 0)) == Some(0),
        "3: старт = ціль -> 0",
    );
    check(
        bfs_distance(&map, cell(0, 0), cell(0, 3)).is_none(),
        "3: ціль на '#' -> None",
    );
    let walled = Grid::load(&["S.#.", "..#G"]);
    check(
        bfs_distance(&walled, cell(0, 0), cell(1, 3)).is_none(),
        "3: стіна - недосяжно",
    );

    let parent = bfs_parents(&map, cell(0, 0));
    let mut path = [Cell::default(); MAX_CELLS];
    let n = restore_path(&parent, cell(0, 0), cell(4, 7), &mut path);
    let p = &path[..n];
    let steps_ok = p
        .windows(2)
        .all(|w| w[0].row.abs_diff(w[1].row) + w[0].col.abs_diff(w[1].col) == 1);
    let walls_ok = p.iter().all(|c| map.cells[c.row][c.col] != b'#');
    check(
        n == 16 && p[0] == cell(0, 0) && p[15] == cell(4, 7) && steps_ok && walls_ok,
        "4: шлях з 16 клітинок, від S до G, крок 1, без '#'",
    );
    check(
        restore_path(&parent, cell(0, 0), cell(4, 7), &mut path[..10]) == 0,
        "4: не влазить у path.len() -> 0",
    );
    check(
        restore_path(&parent, cell(0, 0), cell(0, 0), &mut path) == 1 && path[0] == cell(0, 0),
        "4: start = goal -> одна клітинка",
    );
    let parent_w = bfs_parents(&walled, cell(0, 0));
    check(
        restore_path(&parent_w, cell(0, 0), cell(1, 3), &mut path) == 0,
        "4: недосяжна ціль -> 0",
    );

    let small = Grid::load(&["S..", "#.G"]);
    let drawn = draw_path(&small, &[cell(0, 0), cell(0, 1), cell(1, 1), cell(1, 2)]);
    check(
        drawn.rows == 2 && drawn.row_str(0) == b"S*." && drawn.row_str(1) == b"#*G",
        "5: '*' лише між стартом і ціллю",
    );
    check(
        small.row_str(0) == b"S.." && small.row_str(1) == b"#.G",
        "5: оригінал не змінено",
    );

    let chargers = Grid::load(&["S.#C", "..#.", "....", "C..."]);
    check(
        nearest_target(&chargers, cell(0, 0), b'C') == Some(3),
        "6: найближча станція за 3 кроки (зліва знизу)",
    );
    check(
        nearest_target(&chargers, cell(0, 3), b'C') == Some(0),
        "6: стоїмо на станції -> 0",
    );
    check(
        nearest_target(&walled, cell(0, 0), b'G').is_none(),
        "6: станція за стіною -> None",
    );

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}
