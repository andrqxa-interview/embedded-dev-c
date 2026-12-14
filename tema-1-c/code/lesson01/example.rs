// Урок 1. Порівняння ПК і мікроконтролера STM32F446RE.
// Поки що не намагайся зрозуміти кожен рядок — просто збери й запусти.
// Збірка: rustc --edition 2024 example.rs && ./example

fn main() {
    // Тактова частота: скільки мільйонів "тиків" за секунду робить процесор
    let pc_freq_mhz: u64 = 3000; // типовий ноутбук: 3 ГГц = 3000 МГц
    let mcu_freq_mhz: u64 = 180; // STM32F446RE: 180 МГц

    // Оперативна пам'ять (RAM) у кілобайтах
    let pc_ram_kb: u64 = 16 * 1024 * 1024; // 16 ГБ
    let mcu_ram_kb: u64 = 128; // 128 КБ

    // Флеш-пам'ять / диск у кілобайтах
    let pc_disk_kb: u64 = 512 * 1024 * 1024; // 512 ГБ SSD
    let mcu_flash_kb: u64 = 512; // 512 КБ флешу

    println!("=== ПК проти STM32F446RE ===");
    println!("Частота ПК:      {pc_freq_mhz} МГц");
    println!("Частота STM32:   {mcu_freq_mhz} МГц");
    println!("ПК швидший у ~{} разів (за частотою)\n", pc_freq_mhz / mcu_freq_mhz);

    println!("RAM ПК:          {pc_ram_kb} КБ");
    println!("RAM STM32:       {mcu_ram_kb} КБ");
    println!("У ПК пам'яті більше в {} разів\n", pc_ram_kb / mcu_ram_kb);

    println!("Диск ПК:         {pc_disk_kb} КБ");
    println!("Флеш STM32:      {mcu_flash_kb} КБ\n");

    // Скільки записів телеметрії по 32 байти влізе в RAM мікроконтролера?
    let record_bytes: u64 = 32;
    let mcu_ram_bytes = mcu_ram_kb * 1024;
    println!(
        "Записів телеметрії по {record_bytes} байти в RAM STM32: {}",
        mcu_ram_bytes / record_bytes
    );

    // Скільки тактів має STM32 на одну мікросекунду?
    println!("Тактів STM32 за 1 мікросекунду: {mcu_freq_mhz}");
}
