# Тема 5. Мережі та інструменти інженера

> Аудиторія 44 год · самостійно 60 год · **додаткова тема** (поза планом 420 год)

Тема **додаткова — під вимоги компанії-партнера**. Курс створено разом з компанією, яка готова
працевлаштувати випускників на ролі **Support Engineer**, **Automation Engineer** і **Software Engineer**.
Теми 1–4 готують Embedded/MilTech-розробника на C, а для цих ролей партнер вимагає ще кілька навичок:
Linux на рівні адміністратора, комутацію і маршрутизацію, `tcpdump`/Wireshark, роботу з тікетами,
автоматизацію тестування, CI/CD і технічну англійську. Ця тема закриває саме їх — на тому ж матеріалі
курсу: телеметрія, MAVLink, SITL, батарея, бортова мережа дрона. Весь код — на C (C11).

Тема не входить у 420 годин основного плану. Проходь її після тем 1–4 (уроки 1–3, 8 і 11 можна раніше —
паралельно з темою 4).

## Навіщо: вимога партнера → урок

| Вимога | Support | Automation | Software | Де в курсі |
|---|---|---|---|---|
| Linux | так | так | так | [урок 1](01_linux_pohlybleno.md) (+ [тема 1, урок 2](../tema-1-rust/02_linux_i_terminal.md)) |
| Switching & Routing | так | так | так | [уроки 2–5](02_merezhi_osnovy.md) |
| Embedded Systems | так | так | так | теми 3–4 ([тема 3](../tema-3-embedded/02_mikrokontroler.md), [тема 4](../tema-4-miltech/01_arkhitektura.md)) |
| tcpdump / Wireshark | так | так | так | [урок 6](06_tcpdump_wireshark.md), [урок 7](07_sokety_c.md) |
| Ticketing / Bug Tracking | так | так | так | [урок 8](08_bag_trekinh.md) |
| Debugging / Troubleshooting | так | так | так | теми 1–4 ([тема 1, урок 11](../tema-1-rust/11_pomylky_i_vidlagodzhennya.md)) + діагностика мереж в уроках 3–7 |
| CI/CD | так | так | — | [урок 10](10_ci_cd.md) |
| Test Automation | — | так | — | [урок 9](09_modulni_testy_c.md) (Unity, CTest) + [тема 4, урок 9](../tema-4-miltech/09_testuvannya_bezpeka.md) (автотести в SITL) |
| C | — | — | так | увесь курс (теми 1–4); тут — сокети POSIX ([урок 7](07_sokety_c.md)) і тести ([урок 9](09_modulni_testy_c.md)) |
| Technical English (Intermediate+) | так | так | так | [урок 11](11_tekhnichna_anhliyska.md) і англійські терміни в кожному уроці |

## Уроки

| № | Урок | Аудиторія, год | Самостійно, год |
|---|---|---|---|
| 1 | [Linux поглиблено: права, процеси, сервіси, логи, ssh, bash-скрипти](01_linux_pohlybleno.md) | 4 | 6 |
| 2 | [Мережі: основи (OSI, TCP/IP, TCP і UDP)](02_merezhi_osnovy.md) | 4 | 5 |
| 3 | [IP-адреси і підмережі](03_ip_pidmerezhi.md) | 4 | 6 |
| 4 | [Комутація і VLAN (Switching)](04_komutaciya_vlan.md) | 4 | 5 |
| 5 | [Маршрутизація (Routing)](05_marshrutyzaciya.md) | 4 | 6 |
| 6 | [tcpdump і Wireshark](06_tcpdump_wireshark.md) | 5 | 7 |
| 7 | [Сокети POSIX на C](07_sokety_c.md) | 4 | 6 |
| 8 | [Баг-трекінг (Ticketing)](08_bag_trekinh.md) | 3 | 4 |
| 9 | [Модульні тести і автоматизація тестування на C](09_modulni_testy_c.md) | 5 | 7 |
| 10 | [CI/CD](10_ci_cd.md) | 4 | 5 |
| 11 | [Технічна англійська (Technical English)](11_tekhnichna_anhliyska.md) | 3 | 3 |
| | **Разом** | **44** | **60** |

## Що встановити

| Що | WSL / Linux (Ubuntu) | macOS |
|---|---|---|
| Компілятори C (gcc, clang), CMake, git | `sudo apt install -y build-essential clang cmake git` | `xcode-select --install`, `brew install cmake` |
| Мережеві утиліти | `sudo apt install -y iproute2 iputils-ping traceroute iputils-tracepath dnsutils` | вбудовані (`ifconfig`, `netstat`, `route`, `ping`, `traceroute`, `dig`) |
| tcpdump | `sudo apt install -y tcpdump` | вбудований |
| Wireshark і tshark | `sudo apt install -y wireshark tshark` (на питання про non-superusers — *Yes*), потім `sudo usermod -aG wireshark $USER` і перелогінитись; у WSL зручніше Wireshark для Windows з wireshark.org | `brew install --cask wireshark` або інсталятор з wireshark.org |
| tmux, htop | `sudo apt install -y tmux htop` | `brew install tmux htop` |
| mavgen — генератор дисектора MAVLink (урок 6, необов'язково) | `sudo apt install -y python3-venv`, далі `python3 -m venv ~/mavenv && source ~/mavenv/bin/activate && pip install pymavlink` | `python3 -m venv ~/mavenv && source ~/mavenv/bin/activate && pip install pymavlink` |
| Unity (урок 9, 10) | завантажує `./get_unity.sh` у папці уроку (потрібні git і інтернет) | те саме |
| yamllint (урок 10) | `sudo apt install -y yamllint` | `brew install yamllint` |
| Акаунт GitHub | для уроків 8 і 10 | те саме |

**Нюанси macOS:** немає `systemd` (замість нього `launchd`, урок 1) і немає network namespaces — лабораторні
уроків 4–5 виконуй у Linux-віртуалці (UTM, Multipass, VirtualBox) або розбирай за виводом в уроці. Loopback
на macOS називається `lo0`, а не `lo`. Сокети (урок 7) і тести (урок 9) працюють як у Linux.

**Нюанси WSL:** усе працює в Ubuntu під WSL2; `systemd` має бути увімкнений (урок 1). Для лабораторних з
namespaces потрібен `sudo`.

Перевірка, що все на місці:

```bash
gcc --version && clang --version && cmake --version
ip -br addr && tcpdump --version && tshark --version
```

## Як працювати з уроком

Як і в попередніх темах: прочитай урок → **«Запусти приклад»** і порівняй з «Що маєш побачити» → вправи →
«Перевір себе». Код — у `code/lessonNN/`:

| Урок | Що в `code/lessonNN/` | Як запускати вправи |
|---|---|---|
| 1 | `telemetry.log`, `log_report.sh`, `exercises.c` | `gcc -std=c11 -Wall -Wextra exercises.c -o exercises && ./exercises` |
| 2, 3, 5 | `example.c`, `exercises.c` (+ `lab_router.sh` в уроці 5) | те саме |
| 4 | `example.c`, `exercises.c`, `lab_switch.sh` | те саме; лабораторна — `sudo ./lab_switch.sh up` |
| 6 | `example.c`, `exercises.c`, `sitl_mavlink.pcap` (генератор трафіку для викладача — `dlya-vykladacha/instrumenty/mavlink_demo.py`) | запускати з папки `code/lesson06` |
| 7 | `example.c` (відправник і приймач UDP), `exercises.c` | те саме (Linux / WSL / macOS) |
| 8 | `buggy.c`, `exercises.c`, `.github/ISSUE_TEMPLATE/bug_report.md` | те саме |
| 9 | `example.c`, модулі в `src/`, тести Unity в `tests/`, `CMakeLists.txt`, `get_unity.sh` | `./get_unity.sh && cmake -S . -B build && cmake --build build && ctest --test-dir build --output-on-failure` |
| 10 | міні-проєкт CMake з тестами Unity і `.github/workflows/` | `./get_unity.sh && cmake -S . -B build && cmake --build build && ctest --test-dir build` |
| 11 | — (вправи в уроці) | — |

Вправи друкують `[OK]` / `[FAIL]` (в уроці 9 — звіт Unity і `ctest`); мета — усі `[OK]` без попереджень компілятора.

## Правила безпеки для лабораторних

- Захоплюй трафік (`tcpdump`, Wireshark) **тільки** на своєму комп'ютері, своїх стендах і в мережах, де маєш
  дозвіл власника. Перехоплення чужого трафіку — порушення закону.
- **Не скануй** чужі мережі й адреси (жодних сканерів портів по інтернету, сусідньому Wi-Fi чи мережі роботодавця
  без письмового дозволу).
- Лабораторні уроків 4–5 працюють **тільки у власних network namespaces** і не змінюють твої справжні
  інтерфейси. Не виконуй мережеві команди без `ip -n <ns>` / `ip netns exec <ns>`; після роботи — `down`.
- Сокети в уроці 7 слухають тільки `127.0.0.1`. Не відкривай порти на `0.0.0.0` без потреби.
- Не публікуй у тікетах, логах, `.pcap` і репозиторіях паролі, токени, ключі SSH (урок 8, урок 10).
- Усі приклади — про телеметрію, навігацію і безпеку польотів. Ніякого бойового застосування.
