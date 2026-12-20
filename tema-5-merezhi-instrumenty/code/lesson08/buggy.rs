// Урок 8. Програма з помилками (навмисно!): монітор батареї для наземної станції.
// Отримує напругу з телеметрії (SYS_STATUS.voltage_battery, мілівольти) і показує заряд LiPo.
// Твоя задача: запустити, помітити дивне, написати баг-репорт і виправлення (див. урок).
// Збірка: rustc --edition 2024 buggy.rs && ./buggy

// Заряд у відсотках: 3.30 В на банку = 0%, 4.20 В = 100%, між ними - лінійно.
fn battery_percent(millivolts: u16, cells: u8) -> i32 {
    let volts = (millivolts / 1000) as f32;
    let per_cell = volts / cells as f32;
    ((per_cell - 3.3) / (4.2 - 3.3) * 100.0) as i32
}

// Напруга для екрана: 12450 -> "12.45 V"
fn format_voltage(millivolts: u16) -> String {
    format!("{}.{} V", millivolts / 1000, millivolts % 1000 / 10)
}

fn is_low_battery(percent: i32) -> bool {
    percent < 20
}

fn main() {
    let cells = 3; // LiPo 3S
    let samples = [12600, 12450, 12050, 11700, 11100, 10500, 9900, 9600];
    println!("Батарея {cells}S");
    println!("напруга     заряд  стан");
    for mv in samples {
        let percent = battery_percent(mv, cells);
        let state = if is_low_battery(percent) { "LOW" } else { "ok" };
        println!("{}    {percent}%   {state}", format_voltage(mv));
    }
}
