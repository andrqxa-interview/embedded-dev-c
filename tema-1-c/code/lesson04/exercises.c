/* Урок 4. Вправи: типи даних, ділення, переповнення.
   Збірка: gcc -std=c11 -Wall -Wextra exercises.c -o exercises -lm && ./exercises */
#include <math.h>
#include <stdbool.h>
#include <stdint.h>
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

/* Вправа 1 (★): наступне значення лічильника пакетів типу uint8_t.
   Після 255 має бути 0 (це і є переповнення, тут воно нам підходить). */
uint8_t next_packet_counter(uint8_t current)
{
    /* TODO */
    // if (current == 255) return 0;
    // return ++current;
    return (uint8_t) ++current;
}

/* Вправа 2 (★): середнє двох цілих чисел як ДРОБОВЕ число.
   average_of_two(3, 4) == 3.5, а не 3. */
double average_of_two(int a, int b)
{
    /* TODO */
    return ((double)a + b) / 2;
}

/* Вправа 3 (★★): чи переповниться uint8_t, якщо скласти a і b (тобто сума більша за 255)?
   Підказка: рахуй суму в типі, де вона точно влізе (int), і порівнюй з UINT8_MAX. */
bool will_overflow_u8(uint8_t a, uint8_t b)
{
    /* TODO */
    return (int)a + b > UINT8_MAX;
    // return a > UINT8_MAX - b;
}

/* Вправа 4 (★★): перетворити сире значення 12-бітного АЦП (0..4095) у вольти (0..3.3 В).
   Формула: volts = raw * 3.3 / 4095. Обережно: raw * 3 / 4095 у цілих числах дасть 0! */
double adc_to_volts(uint16_t raw)
{
    /* TODO */
    return raw * 3.3 / 4095;
}

/* Вправа 5 (★★★): перевести висоту в метрах (double) у сантиметри (int32_t) з ОКРУГЛЕННЯМ.
   1.234 м -> 123 см, 0.29 м -> 29 см. Просте (int32_t)(m * 100) для 0.29 дасть 28,
   бо 0.29 * 100 у double = 28.999999... Використай lround з <math.h>. */
int32_t meters_to_cm(double meters)
{
    /* TODO */
    return (int32_t)lround(meters * 100.0);
}

/* Вправа 6 (★★★): скільки байтів займе масив з count значень типу uint16_t?
   Використай sizeof, а не "магічне" число 2. */
size_t u16_array_bytes(size_t count)
{
    /* TODO */
    return count * sizeof(uint16_t);
}

/* Вправа 7 (★★): температура в десятих частках градуса (int16_t, як віддає датчик)
   переводиться в градуси: -125 -> -12.5. */
float tenths_to_celsius(int16_t tenths)
{
    /* TODO */
    return (float)tenths / 10.0f;
}

int main(void)
{
    check(next_packet_counter(0) == 1, "next_packet_counter(0) == 1");
    check(next_packet_counter(254) == 255, "next_packet_counter(254) == 255");
    check(next_packet_counter(255) == 0, "next_packet_counter(255) == 0 (переповнення)");

    check(fabs(average_of_two(3, 4) - 3.5) < 1e-9, "average_of_two(3, 4) == 3.5");
    check(fabs(average_of_two(-1, -2) + 1.5) < 1e-9, "average_of_two(-1, -2) == -1.5");

    check(!will_overflow_u8(100, 155), "will_overflow_u8(100, 155) == false (рівно 255)");
    check(will_overflow_u8(200, 56), "will_overflow_u8(200, 56) == true");
    check(will_overflow_u8(255, 255), "will_overflow_u8(255, 255) == true");

    check(fabs(adc_to_volts(4095) - 3.3) < 1e-6, "adc_to_volts(4095) == 3.3");
    check(fabs(adc_to_volts(2048) - 1.65040) < 1e-4, "adc_to_volts(2048) ~ 1.6504");

    check(meters_to_cm(1.234) == 123, "meters_to_cm(1.234) == 123");
    check(meters_to_cm(0.29) == 29, "meters_to_cm(0.29) == 29 (округлення)");
    check(meters_to_cm(-0.5) == -50, "meters_to_cm(-0.5) == -50");

    check(u16_array_bytes(10) == 20, "u16_array_bytes(10) == 20");
    check(u16_array_bytes(0) == 0, "u16_array_bytes(0) == 0");

    check(fabsf(tenths_to_celsius(-125) + 12.5f) < 1e-4f, "tenths_to_celsius(-125) == -12.5");
    check(fabsf(tenths_to_celsius(253) - 25.3f) < 1e-4f, "tenths_to_celsius(253) == 25.3");

    if (g_failed == 0) {
        printf("\nУсе зроблено!\n");
    } else {
        printf("\nЩе є над чим попрацювати: %d\n", g_failed);
    }
    return g_failed == 0 ? 0 : 1;
}
