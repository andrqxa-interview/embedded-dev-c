// Тема 3, урок 8. Розв'язки вправ: поля регістрів MODER, BSRR, IDR, AFR - бітові маски.
// Збірка: rustc --edition 2024 lesson08_exercises.rs && ./lesson08_exercises

// Режими піна в полі MODER (2 біти на пін)
const MODE_INPUT: u32 = 0b00;
const MODE_OUTPUT: u32 = 0b01;
const MODE_ALTERNATE: u32 = 0b10;
const MODE_ANALOG: u32 = 0b11;

// Вправа 1 (★★): записати режим mode для піна pin (0..15) у значення регістра MODER.
// Поле піна - біти [2*pin+1 : 2*pin]. Спершу скинь поле маскою !(0b11 << 2*pin), потім встанови.
// Інші піни НЕ чіпай. Поверни нове значення регістра.
fn set_moder(moder: u32, pin: u32, mode: u32) -> u32 {
    (moder & !(0b11 << (2 * pin))) | (mode << (2 * pin))
}

// Вправа 2 (★): прочитати режим піна з MODER (0..3).
fn get_moder(moder: u32, pin: u32) -> u32 {
    (moder >> (2 * pin)) & 0b11
}

// Вправа 3 (★): значення, яке треба ЗАПИСАТИ в BSRR, щоб встановити пін (HIGH) і щоб скинути (LOW).
// Молодші 16 бітів - "встановити", старші - "скинути".
fn bsrr_set(pin: u32) -> u32 {
    1 << pin
}

fn bsrr_reset(pin: u32) -> u32 {
    1 << (pin + 16)
}

// Вправа 4 (★★★): змоделювати, що зробить "залізо" з ODR після запису значення bsrr у BSRR.
// Біти reset (старші) скидають відповідні піни, біти set (молодші) - встановлюють;
// якщо для одного піна задано обидва - перемагає set (так у Reference Manual). Нулі нічого не змінюють.
fn apply_bsrr(odr: u16, bsrr: u32) -> u16 {
    let set = bsrr as u16;
    let reset = (bsrr >> 16) as u16;
    (odr & !reset) | set
}

// Вправа 5 (★★): прочитати пін з IDR: true, якщо біт pin = 1.
// І кнопка B1 (PC13, активна LOW): натиснута, якщо біт 13 у GPIOC.IDR = 0 (використай read_pin).
fn read_pin(idr: u32, pin: u32) -> bool {
    idr & (1 << pin) != 0
}

fn user_button_pressed(gpioc_idr: u32) -> bool {
    !read_pin(gpioc_idr, 13)
}

// Вправа 6 (★★★): номер альтернативної функції (AF0..AF15, 4 біти на пін) пишеться в AFRL
// для пінів 0..7 і в AFRH для пінів 8..15 (тут це afr[0] і afr[1]).
// Запиши af для pin у масив, не зачепивши інших пінів. Саме це робить embassy, коли ти передаєш
// p.PA2 у Uart::new: компілятор знає, що PA2 = USART2_TX = AF7.
// Підказка: індекс pin / 8, зсув (pin % 8) * 4.
fn set_afr(afr: &mut [u32; 2], pin: u32, af: u32) {
    let i = (pin / 8) as usize;
    let shift = (pin % 8) * 4;
    afr[i] = (afr[i] & !(0xF << shift)) | (af << shift);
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

    let reset_a = 0xA800_0000; // скидання GPIOA: PA13/PA14 (SWD) і PA15 - альтернативні
    let m = set_moder(reset_a, 5, MODE_OUTPUT);
    check(m == 0xA800_0400, "1: PA5 -> вихід, решта не змінилась");
    check(set_moder(m, 5, MODE_INPUT) == reset_a, "1: PA5 назад у вхід");
    check(
        set_moder(0xFFFF_FFFF, 0, MODE_INPUT) == 0xFFFF_FFFC,
        "1: пін 0 -> вхід, решта лишились 11",
    );
    check(
        set_moder(0, 15, MODE_ANALOG) == 0xC000_0000,
        "1: пін 15 -> аналог (крайні біти)",
    );
    check(
        set_moder(0x0000_0C00, 5, MODE_ALTERNATE) == 0x0000_0800,
        "1: 11 -> 10, старе поле скинуто",
    );

    check(get_moder(0xA800_0400, 5) == MODE_OUTPUT, "2: PA5 вихід");
    check(
        get_moder(0xA800_0400, 14) == MODE_ALTERNATE,
        "2: PA14 - альтернативна функція (SWD)",
    );
    check(get_moder(0xA800_0400, 0) == MODE_INPUT, "2: PA0 вхід");

    check(bsrr_set(5) == 0x0000_0020, "3: set PA5 = 0x20");
    check(bsrr_reset(5) == 0x0020_0000, "3: reset PA5 = 0x200000");
    check(bsrr_reset(15) == 0x8000_0000, "3: reset пін 15 - найстарший біт");

    check(apply_bsrr(0x0000, bsrr_set(5)) == 0x0020, "4: увімкнули PA5");
    check(
        apply_bsrr(0x0021, bsrr_reset(5)) == 0x0001,
        "4: вимкнули PA5, PA0 не зачепили",
    );
    check(apply_bsrr(0x0021, 0) == 0x0021, "4: нулі нічого не змінюють");
    check(
        apply_bsrr(0x0000, bsrr_set(3) | bsrr_reset(3)) == 0x0008,
        "4: set і reset разом - перемагає set",
    );
    check(
        apply_bsrr(0x00FF, bsrr_reset(0) | bsrr_reset(7) | bsrr_set(8)) == 0x017E,
        "4: кілька пінів одним записом",
    );

    check(read_pin(0x2000, 13), "5: біт 13 = 1");
    check(!read_pin(0xDFFF, 13), "5: біт 13 = 0");
    check(!user_button_pressed(0x2000), "5: PC13 = 1 -> кнопка відпущена");
    check(user_button_pressed(0x0000), "5: PC13 = 0 -> натиснута");

    let mut afr = [0, 0];
    set_afr(&mut afr, 2, 7);
    set_afr(&mut afr, 3, 7);
    check(afr == [0x0000_7700, 0], "6: PA2, PA3 -> AF7 (USART2)");
    set_afr(&mut afr, 9, 7);
    set_afr(&mut afr, 10, 7);
    check(afr[1] == 0x0000_0770, "6: PA9, PA10 -> AF7 (USART1) - у AFRH");
    let mut full = [0xFFFF_FFFF, 0xFFFF_FFFF];
    set_afr(&mut full, 5, 1);
    check(
        full == [0xFF1F_FFFF, 0xFFFF_FFFF],
        "6: PA5 -> AF1 (TIM2_CH1), сусіди цілі",
    );

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}
