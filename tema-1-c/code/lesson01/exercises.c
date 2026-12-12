/* Урок 1. Вправи: рахуємо ресурси комп'ютера і мікроконтролера.
   Твоє завдання — замінити "return 0;" у кожній функції на правильну формулу.
   Нічого іншого поки змінювати не треба. Знак множення — *, ділення — /.
   Збірка: gcc -std=c11 -Wall -Wextra exercises.c -o exercises && ./exercises */
#include <stdbool.h>
#include <stdio.h>

static int g_failed = 0;
static void check(bool ok, const char *name)
{
    if (ok) {
        printf("[OK]   %s\n", name);
    } else {
        printf("[FAIL] %s\n", name);
        g_failed++;
    }
}

/* Вправа 1 (★): перевести кілобайти в байти. 1 КБ = 1024 байти. */
long kb_to_bytes(long kb)
{
    /* TODO: поверни kb, помножене на 1024 */
    return 1024 * kb;
}

/* Вправа 2 (★): перевести гігагерци в мегагерци. 1 ГГц = 1000 МГц. */
long ghz_to_mhz(long ghz)
{
    /* TODO */
    return 1000 * ghz;
}

/* Вправа 3 (★★): скільки записів по record_bytes байтів влізе в ram_bytes байтів.
   Ділення цілих чисел у C відкидає остачу: 10 / 3 = 3 — це саме те, що треба.
   Якщо record_bytes дорівнює 0 — поверни 0 (на нуль ділити не можна!). */
long records_that_fit(long ram_bytes, long record_bytes)
{
    /* TODO: спершу перевір record_bytes == 0, потім поділи */
    (void)ram_bytes;
    (void)record_bytes;
    if (record_bytes == 0) {
        return 0;
    }
    
    return ram_bytes / record_bytes;
}

/* Вправа 4 (★★): скільки мікросекунд займуть cycles тактів на частоті freq_mhz.
   На частоті 180 МГц процесор робить 180 тактів за 1 мікросекунду.
   Отже: мікросекунди = такти / частота_в_МГц. */
long cycles_to_microseconds(long cycles, long freq_mhz)
{
    /* TODO */
    return cycles / freq_mhz;
}

/* Вправа 5 (★★★): скільки секунд можна писати лог у флеш розміром flash_kb,
   якщо щосекунди пишемо bytes_per_second байтів. Не забудь перевести КБ у байти
   (можеш викликати свою функцію kb_to_bytes). Якщо bytes_per_second == 0 — поверни 0. */
long logging_seconds(long flash_kb, long bytes_per_second)
{
    /* TODO */
    if (bytes_per_second == 0) return 0;
    return flash_kb * 1024 / bytes_per_second;
}

int main(void)
{
    check(kb_to_bytes(1) == 1024, "kb_to_bytes(1) == 1024");
    check(kb_to_bytes(128) == 131072, "kb_to_bytes(128) == 131072 (RAM STM32F446)");
    check(kb_to_bytes(0) == 0, "kb_to_bytes(0) == 0");

    check(ghz_to_mhz(3) == 3000, "ghz_to_mhz(3) == 3000");

    check(records_that_fit(1024, 32) == 32, "records_that_fit(1024, 32) == 32");
    check(records_that_fit(100, 32) == 3, "records_that_fit(100, 32) == 3 (остача відкидається)");
    check(records_that_fit(100, 0) == 0, "records_that_fit(100, 0) == 0 (захист від ділення на 0)");

    check(cycles_to_microseconds(180, 180) == 1, "cycles_to_microseconds(180, 180) == 1");
    check(cycles_to_microseconds(18000, 180) == 100, "cycles_to_microseconds(18000, 180) == 100");

    check(logging_seconds(512, 64) == 8192, "logging_seconds(512, 64) == 8192");
    check(logging_seconds(512, 0) == 0, "logging_seconds(512, 0) == 0");

    if (g_failed == 0) {
        printf("\nУсе зроблено!\n");
    } else {
        printf("\nЩе є над чим попрацювати: %d\n", g_failed);
    }
    return g_failed == 0 ? 0 : 1;
}
