/* Урок 6. Вправи: цикли.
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

/* Вправа 1 (★): сума чисел від 1 до n включно. Якщо n <= 0 — поверни 0. */
int sum_to(int n)
{
    /* TODO */
    if (n <= 0) {
        return 0;
    }
    /*
    int sum = 0;
    for (int i = 1; i <= n; i++) {
        sum += i;
    }
    return sum;
    */
    return n % 2 == 0 ? (n / 2) * (n + 1) : n * ((n +1) / 2); // protect from overhead
    // return (n + 1) * n / 2; //simple formula
}

/* Вправа 2 (★★): перше число в діапазоні [from, to], яке ділиться на k без остачі.
   Якщо такого немає або k <= 0 — поверни -1. Використай break або return у циклі.
   first_divisible(10, 20, 7) == 14. */
int first_divisible(int from, int to, int k)
{
    /* TODO */
    if (k <= 0) {
        return -1;
    }
    // int result = -1;
    for(int i = from; i <= to; i++) {
        if (i % k == 0) {
            // result = i;
            // break;
            return i;
        }
    }
    // return result;
    return -1;
}

/* Вправа 3 (★★): за скільки секунд батарея розрядиться до 0, якщо щосекунди
   втрачає drain_per_sec одиниць. Неповна остання секунда рахується як повна:
   seconds_to_empty(10, 3) == 4 (10 -> 7 -> 4 -> 1 -> 0).
   Якщо drain_per_sec <= 0 — поверни -1 (інакше цикл буде нескінченним!).
   Якщо charge <= 0 — поверни 0. */
int seconds_to_empty(int charge, int drain_per_sec)
{
    /* TODO */
    if (drain_per_sec <= 0) {
        return -1;
    } 
    if (charge <= 0) {
        return 0;
    }
    return charge % drain_per_sec == 0 ? charge / drain_per_sec : (charge / drain_per_sec) + 1;
}

/* Вправа 4 (★★): кількість цифр у цілому невід'ємному числі (do-while + ділення на 10).
   digit_count(0) == 1, digit_count(4095) == 4. */
int digit_count(int n)
{
    /* TODO */
    int digits = 0;
    do {
        n /= 10;
        digits++;
    } while (n > 0);
    return digits;
}

/* Вправа 5 (★★): найменший степінь двійки, який >= n (розмір буфера).
   next_pow2(5) == 8, next_pow2(8) == 8. Для n <= 1 поверни 1. */
int next_pow2(int n)
{
    /* TODO */
    if (n <= 1) {
        return 1;
    }
    int pow = 1;
    while (pow < n) {
        pow *= 2;
    }
    return pow;
}

/* Вправа 6 (★★): скільки чисел від 1 до n НЕ діляться ні на 3, ні на 5.
   Використай continue для чисел, які треба пропустити. */
int count_not_div_3_5(int n)
{
    int count = 0;
    for (int i = 1; i <= n; i++) {
        if (i % 3 == 0 || i % 5 == 0) {
            continue;
        }
        count++;
    }
    return count;
}

/* Вправа 7 (★★★): скільки клітинок карти (x, y) з цілими координатами від -r до r
   лежать у радіусі r від центру (0, 0), тобто x*x + y*y <= r*r. Вкладені цикли!
   cells_in_radius(0) == 1, cells_in_radius(1) == 5. */
int cells_in_radius(int r)
{
    /* TODO */
    int count = 0;
    int r2 = r * r;
    for (int x = -r; x <= r; x++) {
        for (int y = -r; y <= r; y++) {
            if (x * x + y * y <= r2) {
                count++;
            }
        }
    }
    return count;
}

int main(void)
{
    check(sum_to(10) == 55, "sum_to(10) == 55");
    check(sum_to(11) == 66, "sum_to(11) == 66");
    check(sum_to(1) == 1, "sum_to(1) == 1");
    check(sum_to(0) == 0 && sum_to(-5) == 0, "sum_to(0) і sum_to(-5) == 0");

    check(first_divisible(10, 20, 7) == 14, "first_divisible(10, 20, 7) == 14");
    check(first_divisible(10, 13, 7) == -1, "first_divisible(10, 13, 7) == -1");
    check(first_divisible(1, 5, 0) == -1, "first_divisible(k = 0) == -1");

    check(seconds_to_empty(10, 3) == 4, "seconds_to_empty(10, 3) == 4");
    check(seconds_to_empty(9, 3) == 3, "seconds_to_empty(9, 3) == 3");
    check(seconds_to_empty(0, 3) == 0, "seconds_to_empty(0, 3) == 0");
    check(seconds_to_empty(10, 0) == -1, "seconds_to_empty(10, 0) == -1");

    check(digit_count(0) == 1, "digit_count(0) == 1");
    check(digit_count(7) == 1, "digit_count(7) == 1");
    check(digit_count(4095) == 4, "digit_count(4095) == 4");
    check(digit_count(100000) == 6, "digit_count(100000) == 6");

    check(next_pow2(5) == 8, "next_pow2(5) == 8");
    check(next_pow2(8) == 8, "next_pow2(8) == 8");
    check(next_pow2(1) == 1 && next_pow2(0) == 1, "next_pow2(1) і next_pow2(0) == 1");
    check(next_pow2(1000) == 1024, "next_pow2(1000) == 1024");

    check(count_not_div_3_5(15) == 8, "count_not_div_3_5(15) == 8");
    check(count_not_div_3_5(0) == 0, "count_not_div_3_5(0) == 0");

    check(cells_in_radius(0) == 1, "cells_in_radius(0) == 1");
    check(cells_in_radius(1) == 5, "cells_in_radius(1) == 5");
    check(cells_in_radius(2) == 13, "cells_in_radius(2) == 13");
    check(cells_in_radius(10) == 317, "cells_in_radius(10) == 317");

    if (g_failed == 0) {
        printf("\nУсе зроблено!\n");
    } else {
        printf("\nЩе є над чим попрацювати: %d\n", g_failed);
    }
    return g_failed == 0 ? 0 : 1;
}
