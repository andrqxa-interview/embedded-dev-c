# Урок 1. Linux поглиблено: права, процеси, сервіси, логи, ssh, bash-скрипти

> Тема 5 · аудиторія 4 год · самостійно 6 год

## Що вивчимо

- користувачі, групи і права доступу: `rwx`, вісімковий запис, `chmod`, `chown`, `sudo`;
- процеси і сигнали: `ps`, `top`/`htop`, `kill`; сервіси systemd: `systemctl`, `journalctl`;
- пакети `apt`, змінні середовища і `PATH`, перенаправлення і конвеєри;
- аналіз логу телеметрії: `grep`, `find`, `sed`, `awk`, `sort`, `uniq`, `wc`;
- віддалена робота: `ssh`, `scp`, ключі, `tmux`; bash-скрипти з `if`, `for`, кодами виходу і `set -e`.

## Навіщо це дрону / embedded-розробнику

Companion-комп'ютер на дроні (Raspberry Pi) працює без монітора: ти заходиш на нього по `ssh`,
копіюєш прошивку `scp`, програма телеметрії живе як сервіс systemd і сама перезапускається після
збою, а її логи читаєш `journalctl`. Support Engineer щодня робить саме це: «у клієнта не стартує
сервіс — подивись лог, знайди причину». На співбесіді на будь-яку з трьох ролей спитають про права,
процеси і `grep` по логах.

Базові команди (`ls`, `cd`, `mkdir`, `cp`, `grep`, `man`) — в [темі 1, уроці 2](../tema-1-rust/02_linux_i_terminal.md).
Тут ідемо глибше.

## Теорія

### Користувачі, групи, sudo

Linux — багатокористувацька система. У кожного файла є **власник** (user) і **група** (group).
Головний адміністратор — **root** (може все). Звичайний користувач тимчасово отримує права root
через `sudo` («зроби від імені суперкористувача»).

```bash
whoami                        # oleh
id                            # uid=1000(oleh) gid=1000(oleh) groups=1000(oleh),27(sudo),20(dialout)
groups                        # список груп
sudo apt update               # sudo попросить ТВІЙ пароль (не пароль root)
sudo usermod -aG dialout $USER   # додати себе в групу dialout (доступ до /dev/ttyUSB0)
```

Після `usermod` треба вийти із системи і зайти знову — групи читаються при вході. Саме тому в
[темі 3](../tema-3-embedded/09_protokoly_uart_i2c_spi.md) без групи `dialout` монітор порту
писав `Permission denied`.

Аналогія: будинок (комп'ютер), квартири (домашні папки), ключі (права). `sudo` — ключ від
технічного поверху: користуйся рідко і свідомо.

### Права доступу rwx

```
$ ls -l log_report.sh
-rwxr-xr-x 1 oleh oleh 1766 Dec  2 19:12 log_report.sh
│└┬┘└┬┘└┬┘   └┬─┘ └┬─┘
│ │  │  │     │    └── група
│ │  │  │     └─────── власник
│ │  │  └── інші (others): r-x
│ │  └───── група:         r-x
│ └──────── власник:       rwx
└────────── тип: - файл, d папка, l посилання
```

| Літера | Для файла | Для папки | Вага |
|---|---|---|---|
| `r` | читати вміст | бачити список файлів | 4 |
| `w` | змінювати | створювати/видаляти файли в ній | 2 |
| `x` | запускати як програму | заходити (`cd`) | 1 |

**Вісімковий запис** — сума ваг для кожної трійки: `rwx` = 4+2+1 = 7, `r-x` = 5, `r--` = 4.
Тобто `rwxr-xr-x` = **755**, `rw-r--r--` = **644**, `rw-------` = **600**.

```bash
chmod +x log_report.sh        # додати x усім
chmod 755 log_report.sh       # те саме числом
chmod 600 ~/.ssh/id_ed25519   # приватний ключ: тільки власник читає і пише
chmod -R u+rwX logs/          # рекурсивно: власнику r і w, X — тільки для папок
sudo chown pi:pi /opt/telemetry -R   # змінити власника і групу
```

| Число | Значення | Типово для |
|---|---|---|
| 755 | rwxr-xr-x | програми, скрипти, папки |
| 644 | rw-r--r-- | звичайні файли, конфіги |
| 600 | rw------- | секрети: ключі ssh, токени |
| 700 | rwx------ | папка `~/.ssh` |
| 777 | rwxrwxrwx | **ніколи** — «виправити» Permission denied так не можна |

### Процеси і сигнали

**Процес** — запущена програма. У кожного є номер **PID**.

```bash
ps aux                        # усі процеси всіх користувачів
ps aux | grep arducopter      # чи запущений SITL?
pgrep -a arducopter           # те саме коротше: PID і команда
top                           # живий список (q — вийти); htop — красивіший (sudo apt install htop)
```

Програмі можна надіслати **сигнал** — коротке повідомлення від системи:

| Сигнал | № | Коли | Програма може перехопити? |
|---|---|---|---|
| `SIGHUP` | 1 | закрили термінал / «перечитай конфіг» | так |
| `SIGINT` | 2 | **Ctrl+C** | так |
| `SIGKILL` | 9 | `kill -9` — вбити негайно | **ні** |
| `SIGTERM` | 15 | `kill PID` (за замовчуванням) — «завершись акуратно» | так |

```bash
kill 1505            # SIGTERM: програма встигне закрити файли
kill -9 1505         # SIGKILL: крайній захід, файл логу може залишитись пошкодженим
kill -l              # список усіх сигналів
```

Правило: спершу `kill` (TERM), почекай кілька секунд, і тільки якщо не допомогло — `kill -9`.
Добре написана програма телеметрії ловить SIGTERM і встигає дописати лог.

### Сервіси systemd

**systemd** — перший процес системи (PID 1), він запускає й доглядає **сервіси** (програми, що
працюють у фоні: ssh-сервер, мережа, наша телеметрія). Опис сервісу — **unit-файл**:

```ini
# /etc/systemd/system/telemetry.service
[Unit]
Description=Drone telemetry logger
After=network.target

[Service]
ExecStart=/usr/local/bin/telemetry_logger --port 14550
Restart=on-failure
User=pi

[Install]
WantedBy=multi-user.target
```

```bash
sudo systemctl daemon-reload            # перечитати unit-файли після змін
sudo systemctl enable --now telemetry   # увімкнути автозапуск і запустити зараз
systemctl status telemetry              # стан: active (running) / failed + останні рядки логу
sudo systemctl restart telemetry
sudo systemctl stop telemetry
journalctl -u telemetry -n 50           # останні 50 рядків логу сервісу
journalctl -u telemetry -f              # стежити в реальному часі (Ctrl+C — вийти)
journalctl -u telemetry --since "10 min ago"
journalctl -p err -b                    # усі помилки з моменту завантаження
```

`Restart=on-failure` — якщо програма впала, systemd підніме її знову. На борту це різниця між
«телеметрія зникла до кінця польоту» і «зникла на секунду».

**Нюанси платформ:**

| | Що робити |
|---|---|
| **WSL** | systemd працює, якщо увімкнений. Перевір: `ps -p 1 -o comm=` має вивести `systemd`. Якщо ні — у `/etc/wsl.conf` додай `[boot]` і рядок `systemd=true`, потім у PowerShell `wsl --shutdown` і знову відкрий Ubuntu |
| **macOS** | systemd і `systemctl` **немає**. Сервіси — через `launchd`: `launchctl list` (список), `brew services list` / `brew services start <назва>` для програм з Homebrew. Логи — `log show --last 10m` замість `journalctl` |
| **Linux / Raspberry Pi OS** | усе як вище |

### Пакети: apt (і brew)

```bash
sudo apt update                 # оновити СПИСОК пакетів (не самі пакети)
sudo apt install -y tcpdump     # встановити
apt search wireshark            # пошук
apt show tcpdump                # опис і версія
sudo apt remove tcpdump         # видалити
sudo apt upgrade                # оновити все встановлене
```

macOS: `brew install <пакет>`, `brew search`, `brew upgrade`. `sudo` для brew не потрібен.

### Змінні середовища і PATH

**Змінна середовища** — пара «ім'я = значення», яку бачать усі програми, запущені з терміналу.

```bash
echo $HOME                      # /home/oleh
echo $PATH                      # /usr/local/bin:/usr/bin:/bin:...
export SITL_PORT=5762           # створити змінну для цього терміналу і його програм
env | grep SITL                 # SITL_PORT=5762
which cargo                     # де лежить програма: /home/oleh/.cargo/bin/cargo
```

**PATH** — список папок через `:`, де оболонка шукає програми. Коли ти пишеш `cargo`, bash по черзі
перевіряє кожну папку з PATH і запускає **перший** знайдений файл. Тому свою програму з поточної
папки запускаємо як `./example`: поточна папка в PATH не входить (і це безпечно).

Додати папку назавжди — дописати в `~/.bashrc` (macOS: `~/.zshrc`):

```bash
echo 'export PATH="$HOME/bin:$PATH"' >> ~/.bashrc
source ~/.bashrc                # перечитати без перезапуску терміналу
```

### Перенаправлення і конвеєри

У кожної програми три потоки: **stdin** (0, вхід), **stdout** (1, звичайний вивід), **stderr** (2, помилки).

| Запис | Що робить |
|---|---|
| `cmd > out.txt` | stdout у файл (перезаписати) |
| `cmd >> out.txt` | stdout у кінець файла |
| `cmd 2> err.txt` | тільки помилки у файл |
| `cmd > all.txt 2>&1` | і вивід, і помилки в один файл |
| `cmd < in.txt` | взяти вхід з файла |
| `cmd1 \| cmd2` | вивід cmd1 — на вхід cmd2 |
| `cmd \| tee log.txt` | показати на екрані **і** записати у файл |
| `cmd > /dev/null` | викинути вивід |

### Аналіз логу: grep, awk, sort, uniq, wc, sed, find

Файл `code/lesson01/telemetry.log` — лог польоту з 67 рядків:

```
2026-11-30 10:00:20 INFO  TELEM alt=22.0 batt=12.36 sats=10
2026-11-30 10:00:21 WARN  GPS   low sats=5
2026-11-30 10:00:23 ERROR GPS   fix lost
  $1         $2      $3    $4    $5       $6         $7      <- поля для awk
```

| Інструмент | Що робить | Приклад |
|---|---|---|
| `grep` | рядки, що містять зразок | `grep -E "WARN\|ERROR" telemetry.log` |
| `wc -l` | кількість рядків | `wc -l telemetry.log` |
| `awk` | вибрати поля, порахувати | `awk '{print $3}' telemetry.log` |
| `sort` / `sort -n` | сортувати (як текст / як числа) | `sort -n` |
| `uniq -c` | склеїти **сусідні** однакові рядки й порахувати | завжди після `sort` |
| `cut -d= -f2` | розрізати за `=` і взяти 2-ге поле | `batt=12.36` → `12.36` |
| `sed` | замінити текст | `sed 's/INFO /info /'` |
| `find` | шукати файли | `find ~/logs -name "*.log" -mtime -1` |

Типові запити Support-інженера:

```bash
grep -c ERROR telemetry.log                                   # скільки помилок?
awk '{print $3}' telemetry.log | sort | uniq -c | sort -rn    # статистика за рівнями
grep -E "WARN|ERROR" telemetry.log | awk '{print $4}' | sort | uniq -c   # яка підсистема болить?
grep TELEM telemetry.log | awk '{print $6}' | cut -d= -f2 | sort -n | head -1   # мінімальна напруга
awk '$3=="ERROR" {n++} END {print "errors:", n}' telemetry.log  # awk сам рахує
find . -name "*.log" -size +1M                                # великі логи
find ~/logs -name "*.log" -mtime +30 -exec rm {} \;           # видалити логи старші 30 днів (обережно!)
```

Читай конвеєр зліва направо, як конвеєр на заводі: кожна команда робить одну операцію.

### ssh і scp: робота з бортовим комп'ютером

```bash
ssh pi@192.168.1.50                       # зайти на Raspberry Pi
ssh-keygen -t ed25519                     # створити ключ (якщо ще немає, див. тема 1, урок 12)
ssh-copy-id pi@192.168.1.50               # покласти публічний ключ на Pi: далі вхід без пароля
scp build/telemetry_logger pi@192.168.1.50:/home/pi/     # файл на Pi
scp pi@192.168.1.50:/home/pi/logs/flight.log .           # файл з Pi сюди
scp -r logs/ pi@192.168.1.50:/home/pi/                   # папку
ssh pi@192.168.1.50 'journalctl -u telemetry -n 20'      # виконати одну команду і вийти
```

Як працює ключ: публічний ключ (`id_ed25519.pub`) лежить на Pi у `~/.ssh/authorized_keys`,
приватний (`id_ed25519`) — тільки в тебе, з правами 600. Як замок і ключ: замок можна роздати
всім, ключ — нікому. Якщо `ssh-copy-id` немає — допиши вміст `.pub` у `~/.ssh/authorized_keys` на Pi вручну.

### tmux: сесія, що не вмирає

Якщо ssh обірвався, усі запущені в ньому програми отримують SIGHUP і завершуються. **tmux** тримає
сесію на сервері:

| Команда / клавіші | Що робить |
|---|---|
| `tmux new -s sitl` | нова сесія з ім'ям `sitl` |
| **Ctrl+b**, потім **d** | від'єднатися (програми працюють далі) |
| `tmux ls` | список сесій |
| `tmux attach -t sitl` | повернутися |
| **Ctrl+b** `%` / **Ctrl+b** `"` | розділити вікно вертикально / горизонтально |
| **Ctrl+b** стрілка | перейти в іншу панель |

Зручно: у одній панелі SITL, у другій — твоя програма, у третій — `tcpdump`.

### bash-скрипти

Скрипт — файл з командами. Перший рядок `#!/usr/bin/env bash` (shebang) каже, чим запускати.

```bash
#!/usr/bin/env bash
set -euo pipefail          # -e: зупинитись на першій помилці; -u: помилка на невідому змінну;
                           # pipefail: конвеєр падає, якщо впала будь-яка його частина
LOG="$1"                   # перший аргумент; "$#" — кількість аргументів
MIN_SATS="${2:-8}"         # другий аргумент або 8 за замовчуванням

if [ ! -f "$LOG" ]; then   # -f: файл існує; -d: папка; -z: рядок порожній
    echo "Файл не знайдено: $LOG" >&2     # повідомлення про помилку — у stderr
    exit 2
fi

errors=$(grep -c ERROR "$LOG" || true)    # $(...) — підставити вивід команди
if [ "$errors" -gt 0 ]; then              # -gt >, -lt <, -eq ==, -ne !=
    echo "є помилки"
fi

for f in *.log; do                        # цикл по файлах
    echo "$f: $(wc -l < "$f") рядків"
done
```

**Код виходу** (exit code): 0 — успіх, не 0 — помилка. `$?` — код останньої команди.
`set -e` використовує саме його. Пастка: `grep` повертає 1, коли нічого не знайшов, — для `set -e`
це «помилка», тому пишемо `grep ... || true`.

Завжди бери змінні в лапки: `"$LOG"`. Без лапок ім'я файла з пробілом розвалиться на два слова.

## Запусти приклад

```bash
cd tema-5-merezhi-instrumenty/code/lesson01
./log_report.sh telemetry.log
echo "код: $?"
```

Якщо бачиш `Permission denied` (код 126) — у файла немає права `x`: `chmod +x log_report.sh`.

**Що маєш побачити:**

```
Лог:          telemetry.log
Рядків:       67
Попереджень:  3
Помилок:      3
Мін. напруга: 11.86 В
Помилки за підсистемами:
      1 GPS
      2 LINK
Секунди з супутниками < 8:
  10:00:21 sats=5
  10:00:22 sats=5
РЕЗУЛЬТАТ: є помилки
код: 1
```

Без аргументів скрипт підкаже, як ним користуватися, і поверне код 2:

```
Використання: ./log_report.sh <файл_логу> [мінімум_супутників]
код: 2
```

Спробуй конвеєр зі статистикою за рівнями:

```bash
awk '{print $3}' telemetry.log | sort | uniq -c | sort -rn
```

**Що маєш побачити** (порядок рядків з однаковим числом може відрізнятися):

```
     61 INFO
      3 WARN
      3 ERROR
```

## Типові помилки

| Помилка | Що буде | Як виправити |
|---|---|---|
| `chmod 777` «щоб працювало» | будь-хто може змінити файл; ssh відмовиться працювати з ключем | дай мінімум прав: 755 / 644 / 600 |
| Приватний ключ з правами 644 | `UNPROTECTED PRIVATE KEY FILE!`, ssh ігнорує ключ | `chmod 600 ~/.ssh/id_ed25519` |
| `uniq -c` без `sort` | однакові значення порахуються кількома рядками | `sort \| uniq -c` |
| `kill -9` одразу | програма не встигла дописати лог, файл пошкоджений | спершу `kill PID`, потім `-9` |
| `$VAR` без лапок | ім'я з пробілом ламає скрипт | `"$VAR"` |
| `set -e` і `grep` без збігів | скрипт тихо завершується посередині | `grep ... \|\| true` |
| Змінив unit-файл і одразу `restart` | systemd бачить стару версію | `sudo systemctl daemon-reload` |
| `systemctl` на macOS | `command not found` | `launchctl` / `brew services` |
| Ведеш довгий запис логу у ssh без tmux | обрив зв'язку вбиває процес | `tmux new -s log` |

## Вправи

### Практика в терміналі (з `telemetry.log`)

| № | Що зробити | Складність |
|---|---|---|
| 1 | Подивись права `log_report.sh`, зніми `x` (`chmod -x`), запусти, отримай код 126, поверни `chmod 755` | ★ |
| 2 | Одним конвеєром виведи максимальну висоту з рядків TELEM (підказка: `awk`, `cut`, `sort -n`, `tail -1`). Відповідь: 22.0 | ★ |
| 3 | Збережи всі WARN і ERROR у `problems.txt`, а помилки самої команди — у `err.txt`; перевір `cat` | ★★ |
| 4 | Запусти `sleep 600 &`, знайди PID через `pgrep`, заверши SIGTERM, перевір `echo $?` після `wait` | ★★ |
| 5 | Додай у `log_report.sh` рядок «Режими: GUIDED RTL» (усі значення з рядків MODE через `awk` і `tr '\n' ' '`) | ★★ |
| 6 | (Linux/WSL з systemd) Створи сервіс `pinger.service`, який раз на 5 с пише дату (`ExecStart=/bin/bash -c 'while true; do date; sleep 5; done'`), запусти, подивись `journalctl -u pinger -f`, зупини і вимкни | ★★★ |
| 7 | Відкрий `tmux`, розділи на дві панелі: зліва `top`, справа `journalctl -f`; від'єднайся і повернись | ★★ |

### Тест (exercises.rs)

Файл: `code/lesson01/exercises.rs` — те саме, що роблять `chmod`, `kill`, `grep -c`, `uniq -c` і пошук у `PATH`, своїми руками на Rust.

| № | Що зробити | Складність |
|---|---|---|
| 1 | `perms_to_octal("rwxr-x---")` → `Some(0o750)` | ★ |
| 2 | `octal_to_perms(0o644)` → `"rw-r--r--"` | ★★ |
| 3 | `signal_number("SIGTERM")` → `Some(15)` | ★ |
| 4 | `count_matches` — аналог `grep -c` (підказка: `contains`) | ★ |
| 5 | `count_field` — аналог `awk '{print $N}' \| sort \| uniq -c` (`HashMap` «значення — лічильник») | ★★ |
| 6 | `find_in_path` — як bash шукає програму в `PATH` | ★★★ |

```bash
rustc --edition 2024 exercises.rs && ./exercises
```

## Перевір себе

1. Що означає `chmod 640 config.yaml`?
   <details><summary>Відповідь</summary>Власник: читати й писати (6 = 4+2), група: тільки читати (4), інші: нічого (0).</details>
2. Чим `kill PID` відрізняється від `kill -9 PID`?
   <details><summary>Відповідь</summary><code>kill</code> надсилає SIGTERM — програма може перехопити його і акуратно завершитись. <code>-9</code> — SIGKILL, його не можна перехопити: ядро вбиває процес миттєво, незбережені дані втрачаються.</details>
3. Програма телеметрії впала вночі. Як дізнатися чому, і як зробити, щоб вона сама піднімалась?
   <details><summary>Відповідь</summary><code>journalctl -u telemetry --since "yesterday"</code> або <code>systemctl status telemetry</code>. У unit-файлі — <code>Restart=on-failure</code>.</details>
4. Чому для запуску своєї програми треба писати `./example`, а не `example`?
   <details><summary>Відповідь</summary>Оболонка шукає програми тільки в папках з <code>PATH</code>, а поточної папки там немає (з міркувань безпеки).</details>
5. Що робить `2>&1` у `./prog > all.txt 2>&1`?
   <details><summary>Відповідь</summary>Перенаправляє потік помилок (2) туди ж, куди вже йде звичайний вивід (1), — у файл <code>all.txt</code>.</details>

## Коротко

- Права `rwx` для власника/групи/інших; 755 — програми, 644 — файли, 600 — секрети; `sudo` — свідомо.
- Процес = PID; `kill` шле SIGTERM (акуратно), `kill -9` — SIGKILL (негайно); Ctrl+C — SIGINT.
- Сервіси: `systemctl enable --now / status / restart`, логи: `journalctl -u NAME -f`; на macOS — `launchctl`/`brew services`.
- Логи розбирає конвеєр `grep | awk | sort | uniq -c`; результат — у файл через `>`, помилки — `2>`.
- `ssh` + ключі (600!) + `scp` + `tmux` — стандарт роботи з бортовим комп'ютером; скрипти — з `set -euo pipefail` і кодами виходу.
