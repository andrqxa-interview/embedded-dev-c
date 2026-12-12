/* Урок 3. Вправи: перші функції і читання помилок компілятора.
   Заміни заглушки (return 0; return ""; return ' ';) на правильні значення.
   Збірка: gcc -std=c11 -Wall -Wextra exercises.c -o exercises && ./exercises */
#include <stdbool.h>
#include <stdio.h>
#include <string.h>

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

/* Вправа 1 (★): поверни рядок "Система готова" (точно так, без крапки). */
const char *ready_message(void)
{
    /* TODO */
    return "Система готова";
}

/* Вправа 2 (★): перевести хвилини в секунди. */
int minutes_to_seconds(int minutes)
{
    /* TODO */
    // (void)minutes;
    return minutes * 60;
}

/* Вправа 3 (★): скільки відсотків заряду залишилось, якщо витрачено used відсотків. */
int battery_left(int used)
{
    /* TODO */
    // (void)used;
    return 100 - used;
}

/* Компілятор видав таке повідомлення:

   e1.c: In function 'main':
   e1.c:5:29: error: expected ';' before 'return'
       5 |     printf("Дрон готовий\n")
         |                             ^
         |                             ;
*/

/* Вправа 4 (★★): у якому рядку помилка? Поверни номер рядка. */
int error_line(void)
{
    /* TODO */
    return 5;
}

/* Вправа 5 (★★): у якій позиції (колонці) рядка помилка? Поверни номер колонки. */
int error_column(void)
{
    /* TODO */
    return 29;
}

/* Вправа 6 (★★): який символ забули поставити? Поверни його в одинарних лапках,
   наприклад return 'x'; */
char missing_symbol(void)
{
    /* TODO */
    return ';';
}

/* А тепер таке попередження:

   e7.c:6:21: warning: format '%s' expects argument of type 'char *',
              but argument 2 has type 'int' [-Wformat=]
       6 |     printf("Заряд: %s\n", battery);
*/

/* Вправа 7 (★★★): який формат printf треба написати замість %s, щоб надрукувати
   ціле число battery? Поверни його як рядок, наприклад return "%x"; */
const char *format_for_int(void)
{
    /* TODO */
    return "%d";
}

int main(void)
{
    check(strcmp(ready_message(), "Система готова") == 0, "ready_message() == \"Система готова\"");
    check(minutes_to_seconds(25) == 1500, "minutes_to_seconds(25) == 1500");
    check(minutes_to_seconds(0) == 0, "minutes_to_seconds(0) == 0");
    check(battery_left(72) == 28, "battery_left(72) == 28");
    check(battery_left(0) == 100, "battery_left(0) == 100");
    check(error_line() == 5, "рядок помилки");
    check(error_column() == 29, "колонка помилки");
    check(missing_symbol() == ';', "пропущений символ");
    check(strcmp(format_for_int(), "%d") == 0 || strcmp(format_for_int(), "%i") == 0, "формат для int");

    if (g_failed == 0) {
        printf("\nУсе зроблено!\n");
    } else {
        printf("\nЩе є над чим попрацювати: %d\n", g_failed);
    }
    return g_failed == 0 ? 0 : 1;
}
