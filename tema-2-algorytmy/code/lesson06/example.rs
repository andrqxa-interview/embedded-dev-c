// Урок 6. Карта як граф, пошук шляху в обхід перешкод (BFS).
// Збірка: rustc --edition 2024 example.rs && ./example

const ROWS: usize = 6;
const COLS: usize = 10;
const MAX_CELLS: usize = ROWS * COLS;

// Клітинка карти. row росте ВНИЗ (на південь), col росте ВПРАВО (на схід).
// Верхній рядок карти (row = 0) - це північ.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Cell {
    row: usize,
    col: usize,
}

// Чотири напрямки руху: північ, південь, захід, схід
const DR: [isize; 4] = [-1, 1, 0, 0];
const DC: [isize; 4] = [0, 0, -1, 1];
const DIR_NAME: [char; 4] = ['N', 'S', 'W', 'E'];

// Карта: ROWS рядків по COLS байтів
type Map = [[u8; COLS]; ROWS];

// Знакові row/col: сусід зліва від col = 0 має col = -1, і це треба вміти перевірити
fn in_bounds(row: isize, col: isize) -> bool {
    row >= 0 && row < ROWS as isize && col >= 0 && col < COLS as isize
}

fn is_free(map: &Map, row: isize, col: isize) -> bool {
    in_bounds(row, col) && map[row as usize][col as usize] != b'#'
}

// Сусід у напрямку d, якщо туди можна летіти
fn neighbor(map: &Map, c: Cell, d: usize) -> Option<Cell> {
    let (r, col) = (c.row as isize + DR[d], c.col as isize + DC[d]);
    if is_free(map, r, col) {
        Some(Cell {
            row: r as usize,
            col: col as usize,
        })
    } else {
        None
    }
}

// Результат BFS: відстані (None = не досягнуто) і "батьки" (звідки прийшли)
struct Bfs {
    dist: [[Option<u32>; COLS]; ROWS],
    parent: [[Option<Cell>; COLS]; ROWS],
}

// Пошук у ширину від start: хвиля розходиться на 1 клітинку за крок
fn bfs(map: &Map, start: Cell) -> Bfs {
    let mut res = Bfs {
        dist: [[None; COLS]; ROWS],
        parent: [[None; COLS]; ROWS],
    };
    let mut queue = [Cell::default(); MAX_CELLS]; // кожна клітинка потрапляє сюди не більше разу
    let (mut head, mut tail) = (0, 0); // звідки беремо, куди кладемо
    res.dist[start.row][start.col] = Some(0);
    queue[tail] = start;
    tail += 1;

    while head < tail {
        let cur = queue[head];
        head += 1;
        let d_cur = res.dist[cur.row][cur.col].unwrap_or(0);
        for d in 0..4 {
            if let Some(n) = neighbor(map, cur, d)
                && res.dist[n.row][n.col].is_none()
            {
                // вільна і ще не відвідана
                res.dist[n.row][n.col] = Some(d_cur + 1);
                res.parent[n.row][n.col] = Some(cur);
                queue[tail] = n;
                tail += 1;
            }
        }
    }
    res
}

// Відновлюємо шлях від goal до start по "батьках", потім розвертаємо.
// Повертає кількість клітинок у path; 0 - ціль недосяжна.
fn restore_path(b: &Bfs, start: Cell, goal: Cell, path: &mut [Cell]) -> usize {
    if b.dist[goal.row][goal.col].is_none() {
        return 0;
    }
    let mut n = 0;
    let mut cur = goal;
    while cur != start {
        path[n] = cur;
        n += 1;
        cur = b.parent[cur.row][cur.col].unwrap_or(start);
    }
    path[n] = start;
    n += 1;
    path[..n].reverse(); // зараз шлях задом наперед: goal ... start - розвертаємо на місці
    n
}

// Перетворює шлях на рядок напрямків N, S, W, E
fn directions(path: &[Cell]) -> String {
    let mut out = String::new();
    for w in path.windows(2) {
        let dr = w[1].row as isize - w[0].row as isize;
        let dc = w[1].col as isize - w[0].col as isize;
        for d in 0..4 {
            if DR[d] == dr && DC[d] == dc {
                out.push(DIR_NAME[d]);
            }
        }
    }
    out
}

fn print_map(map: &Map) {
    for row in map {
        println!("  {}", String::from_utf8_lossy(row));
    }
}

fn main() {
    let map: Map = [
        *b"S...#.....",
        *b".##.#.###.",
        *b"..#...#...",
        *b"..####.#..",
        *b"......#.#.",
        *b".####....G",
    ];
    let start = Cell { row: 0, col: 0 };
    let goal = Cell { row: 5, col: 9 };

    println!("Карта (верх = північ, # = заборонено):");
    print_map(&map);

    let b = bfs(&map, start);

    println!("\nХвиля BFS (кроків від S, -- = не досягнуто):");
    for r in 0..ROWS {
        print!(" ");
        for c in 0..COLS {
            match (map[r][c], b.dist[r][c]) {
                (b'#', _) => print!("  #"),
                (_, Some(d)) => print!("{d:>3}"),
                (_, None) => print!(" --"),
            }
        }
        println!();
    }

    let mut path = [Cell::default(); MAX_CELLS];
    let n = restore_path(&b, start, goal, &mut path);
    println!(
        "\nДовжина шляху: {} кроків, клітинок у шляху: {n}",
        b.dist[goal.row][goal.col].unwrap_or(0)
    );
    print!("Перші клітинки (row,col):");
    for c in path.iter().take(n.min(5)) {
        print!(" ({},{})", c.row, c.col);
    }
    println!(" ...");
    println!("Напрямки: {}", directions(&path[..n]));

    let mut drawn = map; // масив копіюється простим присвоєнням: оригінал не чіпаємо
    for c in &path[1..n - 1] {
        drawn[c.row][c.col] = b'*';
    }
    println!("\nМаршрут:");
    print_map(&drawn);

    let mut closed = map;
    closed[4][9] = b'#'; // оточуємо ціль стінами
    closed[5][8] = b'#';
    let b2 = bfs(&closed, start);
    let n2 = restore_path(&b2, start, goal, &mut path);
    println!(
        "\nЗакрита ціль: dist = {:?}, клітинок у шляху: {n2}",
        b2.dist[goal.row][goal.col]
    );
    println!(
        "size_of: Map = {} байтів, dist = {}, parent = {}, queue = {}",
        size_of::<Map>(),
        size_of::<[[Option<u32>; COLS]; ROWS]>(),
        size_of::<[[Option<Cell>; COLS]; ROWS]>(),
        size_of::<[Cell; MAX_CELLS]>()
    );
}
