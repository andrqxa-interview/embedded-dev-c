/* Урок 7. Вправи: функції, параметри, вказівники.
   Збірка: gcc -std=c11 -Wall -Wextra exercises.c -o exercises -lm && ./exercises */
#include <math.h>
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

/* Вправа 1 (★): обмежити value діапазоном [low, high] (для дробових). */
double clamp_double(double value, double low, double high)
{
    if (value >= low && value <= high ) {
        return value;
    } else if (value < low ) {
        return low;
    }
    return high;
}

/* Вправа 2 (★): помножити значення НА МІСЦІ (через вказівник) на коефіцієнт k.
   Функція нічого не повертає, вона змінює змінну, адресу якої їй передали. */
void scale_in_place(double *value, double k)
{
    if (value == NULL) {
        return;
    }
    *value *= k;
}

/* Вправа 3 (★): поміняти місцями значення двох змінних. */
void swap_int(int *a, int *b)
{
    if (a == NULL || b == NULL) {
        return;
    }
    int tmp = *a;
    *a = *b;
    *b = tmp;
}

/* Вправа 4 (★★): безпечне ділення. Якщо b == 0 — поверни false і НЕ змінюй *result.
   Інакше запиши a / b (цілочисельно) у *result і поверни true. */
bool safe_divide(int a, int b, int *result)
{
    if (b == 0) {
        return false;
    }
    *result = a / b;

    return true;
}

/* Вправа 5 (★★): перерахувати значення x з діапазону [in_low, in_high] у [out_low, out_high]
   лінійно. Приклад: стік пульта видає 1000..2000 мкс, а нам треба -1.0..1.0:
   map_range(1500, 1000, 2000, -1, 1) == 0.0.
   Формула: out_low + (x - in_low) * (out_high - out_low) / (in_high - in_low).
   Якщо in_high == in_low — поверни out_low. */
double map_range(double x, double in_low, double in_high, double out_low, double out_high)
{
    if (in_high == in_low) {
        return out_low;
    }
    return out_low + (x - in_low) * (out_high - out_low) / (in_high - in_low);
}

/* Вправа 6 (★★★): знайти мінімум і максимум з трьох чисел і записати в *min_out, *max_out. */
void min_max3(int a, int b, int c, int *min_out, int *max_out)
{
    if (min_out == NULL || max_out == NULL) {
        return;
    }
    int min = a;
    int max = a;

    if (b < min) { min = b; }
    if (c < min) { min = c; }

    if (b > max) { max = b; }
    if (c > max) { max = c; }

    *min_out = min;
    *max_out = max;
}

/* Вправа 7 (★★): лічильник помилок зв'язку зі static-змінною всередині.
   Кожен виклик count_link_error() збільшує лічильник на 1 і повертає нове значення.
   Перший виклик поверне 1, другий — 2 і т.д. */
int count_link_error(void) 
{
    static int counter = 0;
    return ++counter;
}

int main(void)
{
    check(fabs(clamp_double(5.0, 0.0, 10.0) - 5.0) < 1e-9, "clamp_double(5, 0..10) == 5");
    check(fabs(clamp_double(-3.0, 0.0, 10.0) - 0.0) < 1e-9, "clamp_double(-3, 0..10) == 0");
    check(fabs(clamp_double(12.5, 0.0, 10.0) - 10.0) < 1e-9, "clamp_double(12.5, 0..10) == 10");

    double throttle = 0.5;
    scale_in_place(&throttle, 1.5);
    check(fabs(throttle - 0.75) < 1e-9, "scale_in_place(0.5, 1.5) -> 0.75");

    int x = 3;
    int y = 7;
    swap_int(&x, &y);
    check(x == 7 && y == 3, "swap_int(3, 7) -> 7, 3");

    int result = 111;
    check(safe_divide(17, 5, &result) && result == 3, "safe_divide(17, 5) -> true, 3");
    result = 111;
    check(!safe_divide(17, 0, &result) && result == 111, "safe_divide(17, 0) -> false, result не змінено");

    check(fabs(map_range(1500, 1000, 2000, -1, 1) - 0.0) < 1e-9, "map_range(1500) == 0.0");
    check(fabs(map_range(1000, 1000, 2000, -1, 1) + 1.0) < 1e-9, "map_range(1000) == -1.0");
    check(fabs(map_range(1750, 1000, 2000, 0, 100) - 75.0) < 1e-9, "map_range(1750, 0..100) == 75");
    check(fabs(map_range(5, 3, 3, 10, 20) - 10.0) < 1e-9, "map_range(in_low == in_high) == out_low");

    int mn = 0;
    int mx = 0;
    min_max3(4, -2, 9, &mn, &mx);
    check(mn == -2 && mx == 9, "min_max3(4, -2, 9) -> -2, 9");
    min_max3(5, 5, 5, &mn, &mx);
    check(mn == 5 && mx == 5, "min_max3(5, 5, 5) -> 5, 5");

    int first = count_link_error();
    int second = count_link_error();
    int third = count_link_error();
    check(first == 1 && second == 2 && third == 3, "count_link_error() -> 1, 2, 3");

    if (g_failed == 0) {
        printf("\nУсе зроблено!\n");
    } else {
        printf("\nЩе є над чим попрацювати: %d\n", g_failed);
    }
    return g_failed == 0 ? 0 : 1;
}
