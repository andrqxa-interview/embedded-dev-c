/* Урок 2. Вправи: тест на знання команд терміналу.
   Впиши в лапки правильну команду або шлях. Спершу спробуй кожну команду в терміналі!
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

/* Вправа 1 (★): команда, яка показує, в якій папці ти зараз знаходишся. */
static const char *CMD_WHERE_AM_I = "pwd";  /* TODO */

/* Вправа 2 (★): команда (з ключем), яка показує ВСІ файли, включно з прихованими (що
   починаються з крапки), у детальному форматі (права, розмір, дата). */
static const char *CMD_LIST_ALL_DETAILED = "ls -la";  /* TODO */

/* Вправа 3 (★): шлях до диска C: Windows зсередини WSL. */
static const char *WSL_PATH_TO_DISK_C = "/mnt/c";  /* TODO */

/* Вправа 4 (★★): команда, яка одним махом створює вкладені папки logs/2026/flight1
   (навіть якщо logs ще не існує). */
static const char *CMD_MAKE_NESTED = "mkdir -p logs/2026/flight1";  /* TODO */

/* Вправа 5 (★★): команда, яка знаходить у файлі flight.log усі рядки зі словом ERROR. */
static const char *CMD_FIND_ERRORS = "grep ERROR flight.log";  /* TODO */

/* Вправа 6 (★★): команда, яка встановлює компілятор C, make та інші базові інструменти
   в Ubuntu/WSL (одним пакетом, з ключем -y). Починається з sudo. */
static const char *CMD_INSTALL_BUILD_TOOLS = "sudo apt install -y build-essential";  /* TODO */

/* Вправа 7 (★★★): одна команда, яка перейде в батьківську папку (на рівень вище). */
static const char *CMD_GO_UP = "cd ..";  /* TODO */

/* Вправа 8 (★★★): для команди  ./drone_log flight.csv --gps  чому дорівнюють argc
   і argv[2]? Впиши число і рядок. */
static const int ARGC_VALUE = 3;           /* TODO */
static const char *ARGV2_VALUE = "--gps";       /* TODO */

/* Допоміжна функція: чи збігається відповідь з одним із дозволених варіантів.
   strcmp(a, b) повертає 0, коли рядки однакові. */
static bool one_of(const char *answer, const char *a, const char *b, const char *c)
{
    return strcmp(answer, a) == 0 || strcmp(answer, b) == 0 || strcmp(answer, c) == 0;
}

int main(void)
{
    check(strcmp(CMD_WHERE_AM_I, "pwd") == 0, "команда 'де я?'");
    check(one_of(CMD_LIST_ALL_DETAILED, "ls -la", "ls -al", "ls -l -a"), "детальний список з прихованими");
    check(one_of(WSL_PATH_TO_DISK_C, "/mnt/c", "/mnt/c/", "/mnt/c/."), "шлях до диска C: у WSL");
    check(strcmp(CMD_MAKE_NESTED, "mkdir -p logs/2026/flight1") == 0, "створення вкладених папок");
    check(one_of(CMD_FIND_ERRORS, "grep ERROR flight.log", "grep \"ERROR\" flight.log", "grep 'ERROR' flight.log"),
          "пошук рядків з ERROR");
    check(one_of(CMD_INSTALL_BUILD_TOOLS, "sudo apt install -y build-essential",
                 "sudo apt install build-essential -y", "sudo apt-get install -y build-essential"),
          "встановлення build-essential");
    check(one_of(CMD_GO_UP, "cd ..", "cd ../", "cd ./.."), "перехід на рівень вище");
    check(ARGC_VALUE == 3 && strcmp(ARGV2_VALUE, "--gps") == 0, "argc і argv[2]");

    if (g_failed == 0) {
        printf("\nУсе зроблено!\n");
    } else {
        printf("\nЩе є над чим попрацювати: %d\n", g_failed);
    }
    return g_failed == 0 ? 0 : 1;
}
