# Урок 10. CI/CD

> Тема 5 · аудиторія 4 год · самостійно 5 год

## Що вивчимо

- що таке безперервна інтеграція (CI) і доставка (CD) і навіщо вони в embedded;
- GitHub Actions: workflow, тригери `on:`, jobs, `runs-on`, steps, `uses`/`run`;
- matrix (gcc і clang), артефакти, кеш, секрети, бейдж статусу;
- CD: теги і GitHub Releases з бінарниками й прошивками;
- CI для CMake-проєкту на C з тестами Unity і `ctest` ([урок 9](09_modulni_testy_c.md)) і для прошивки PlatformIO; розберемо CI цього курсу.

## Навіщо це дрону / embedded-розробнику

Прошивку збирають десятки людей. Без CI «у мене збирається» зустрічається з «а на стенді впало».
CI на **кожен коміт** збирає прошивку і програми, проганяє тести і зберігає бінарник — тож зламаний
код не потрапить у `main`, а на стенд іде саме та прошивка, що пройшла перевірки. ArduPilot і PX4
так перевіряють кожен pull request (збірка під десятки плат + тести в SITL). Вимога **CI/CD** є у
вакансіях Support і Automation Engineer.

## Теорія

### CI і CD

| Термін | Що означає | Приклад |
|---|---|---|
| **CI** (Continuous Integration) | на кожен push/PR автоматично: зібрати, перевірити попередження, запустити тести | «PR #42: збірка gcc OK, clang OK, тести 57/57» |
| **CD** (Continuous Delivery) | готовий до встановлення результат з'являється автоматично | тег `v1.4.2` → реліз з `firmware.bin` |
| **CD** (Continuous Deployment) | ще й автоматично встановлюється | нова версія сервера телеметрії сама розгортається |

```
  git push ──► GitHub ──► runner (чиста віртуальна машина Ubuntu)
                           1. checkout коду
                           2. встановити інструменти
                           3. зібрати (gcc, clang)            ──► червоне: PR не зливаємо
                           4. тести (ctest + Unity, SITL)     ──► зелене: можна в main
                           5. артефакт: бінарник / firmware.bin
  git tag v1.0.0 ──► release workflow ──► GitHub Release з файлами
```

Чим це корисно саме в embedded:
- збірка прошивки на «чистій» машині ловить «забув закомітити файл» і «працює тільки з моєю версією бібліотеки»;
- тести логіки (CRC, розбір протоколу, батарея) на ПК — Unity і CTest з [уроку 9](09_modulni_testy_c.md), як `pc_test` у [темі 3, уроці 14](../tema-3-embedded/14_mini_proekt_telemetriya.md);
- артефакт — точно відомо, який бінарник з якого коміту прошили на стенд;
- тести в SITL ([тема 4, урок 9](../tema-4-miltech/09_testuvannya_bezpeka.md)) у CI — автоматичний «політ» на кожен PR або щоночі ([урок 9](09_modulni_testy_c.md), розділ «Автотест у SITL»).

### GitHub Actions: з чого складається

Workflow — YAML-файл у **`.github/workflows/`** у корені репозиторію. GitHub запускає його сам.

```yaml
name: ci                       # назва у вкладці Actions

on:                            # КОЛИ запускати
  push:
    branches: [main]           # push у main
  pull_request:                # будь-який PR

jobs:                          # ЩО робити: одна або кілька задач (паралельно)
  build-test:
    runs-on: ubuntu-24.04      # на якій машині (runner)
    steps:                     # кроки по черзі; впав крок — job червоний
      - uses: actions/checkout@v4          # готова дія (action) з GitHub Marketplace
      - run: sudo apt-get update && sudo apt-get install -y cmake gcc   # команда shell
      - run: ./get_unity.sh                # завантажити Unity (урок 9)
      - run: |                             # кілька команд
          cmake -S . -B build
          cmake --build build
      - run: ctest --test-dir build --output-on-failure
```

| Ключ | Значення |
|---|---|
| `on:` | тригери: `push`, `pull_request`, `schedule` (cron), `workflow_dispatch` (кнопка вручну), `push: tags:` |
| `jobs.<id>.runs-on` | `ubuntu-24.04`, `ubuntu-latest`, `macos-latest`, `windows-latest` |
| `steps[].uses` | готова дія: `actions/checkout@v4` (код), `actions/upload-artifact@v4`, `actions/cache@v4`, `actions/setup-python@v5` |
| `steps[].run` | команди shell (bash на Linux) |
| `steps[].name` | підпис кроку в журналі |
| `${{ ... }}` | вирази: `${{ matrix.compiler }}`, `${{ secrets.TOKEN }}`, `${{ github.ref_name }}` |

YAML чутливий до **відступів** (тільки пробіли, не Tab) — помилка відступу = workflow не запуститься.
Перевірка локально — утиліта `yamllint` (`sudo apt install yamllint`, macOS: `brew install yamllint`), див. «Вправи».

### Matrix: кілька конфігурацій одним описом

```yaml
    strategy:
      fail-fast: false               # не зупиняти інші варіанти, якщо один впав
      matrix:
        compiler: [gcc, clang]       # job запуститься двічі паралельно
    steps:
      - run: cmake -S . -B build -DCMAKE_C_COMPILER=${{ matrix.compiler }}
```

Різні компілятори знаходять різні попередження і помилки — саме тому весь курс перевіряється і gcc, і clang.
Матриця може бути багатовимірною: `os: [ubuntu-24.04, macos-latest]` × `compiler` = 4 job.

### Артефакти і кеш

**Артефакт** — файл, який job зберігає після себе (бінарник, прошивка, лог, `.pcap`). Завантажити — на
сторінці запуску workflow, розділ *Artifacts*.

```yaml
      - uses: actions/upload-artifact@v4
        with:
          name: battery_monitor-${{ matrix.compiler }}   # у v4 ім'я має бути унікальним у межах запуску!
          path: build/battery_monitor
          retention-days: 7
```

**Кеш** — зберегти між запусками те, що довго завантажувати (тулчейни PlatformIO, залежності):

```yaml
      - uses: actions/cache@v4
        with:
          path: ~/.platformio
          key: pio-${{ runner.os }}-${{ hashFiles('**/platformio.ini') }}
```

Змінився `platformio.ini` — змінився ключ — кеш створиться заново.

### Секрети

Токени, паролі, ключі **ніколи не комітять** у репозиторій — навіть у приватний (історія Git зберігає все,
[тема 1, урок 12](../tema-1-rust/12_git.md)). Їх кладуть у **Settings → Secrets and variables → Actions** і
використовують так:

```yaml
      - run: ./upload.sh
        env:
          TELEMETRY_API_TOKEN: ${{ secrets.TELEMETRY_API_TOKEN }}   # у журналі буде показано ***
```

Для дій з самим репозиторієм (створити реліз) є вбудований `${{ github.token }}` — права задають
ключем `permissions:`. Якщо секрет таки потрапив у коміт — вважай його скомпрометованим: відклич і створи
новий, видалення файлу не допоможе.

### Бейдж статусу

У `README.md` проєкту:

```markdown
![CI](https://github.com/<користувач>/<репозиторій>/actions/workflows/ci.yml/badge.svg)
```

Зелений «passing» / червоний «failing» — одразу видно, чи `main` у робочому стані.

### CD: теги і GitHub Releases

Версію позначають **тегом** (`v1.0.0`), на тег спрацьовує окремий workflow, що збирає і публікує
реліз з файлами (`code/lesson10/.github/workflows/release.yml`):

```yaml
on:
  push:
    tags: ['v*']
permissions:
  contents: write
jobs:
  release:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@v4
      - name: Збірка і тести
        run: |
          ./get_unity.sh
          cmake -S . -B build -DCMAKE_BUILD_TYPE=Release
          cmake --build build
          ctest --test-dir build --output-on-failure
      - name: GitHub Release
        env:
          GH_TOKEN: ${{ github.token }}
        run: gh release create "${{ github.ref_name }}" build/battery_monitor --title "${{ github.ref_name }}" --generate-notes
```

```bash
git tag v1.0.0
git push origin v1.0.0         # тег треба пушити окремо
```

Для прошивки замість `build/battery_monitor` прикладають `firmware.bin`/`firmware.elf`. Нумерація
**MAJOR.MINOR.PATCH** (semantic versioning): PATCH — виправлення, MINOR — нові можливості, MAJOR —
несумісні зміни (наприклад, змінився формат пакета телеметрії).

### CI для прошивки PlatformIO

```yaml
jobs:
  firmware:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-python@v5
        with:
          python-version: '3.12'
      - uses: actions/cache@v4
        with:
          path: ~/.platformio
          key: pio-${{ runner.os }}-${{ hashFiles('**/platformio.ini') }}
      - run: pip install platformio
      - run: pio run                      # збирає всі [env:...] з platformio.ini
        working-directory: firmware
      - uses: actions/upload-artifact@v4
        with:
          name: firmware-nucleo_f446re
          path: firmware/.pio/build/nucleo_f446re/firmware.bin
```

Плату для цього не потрібно: CI тільки **компілює**. Тести логіки — окремим job на ПК (`gcc` + Unity + `ctest`, [урок 9](09_modulni_testy_c.md)),
тести на залізі — на спеціальному стенді (self-hosted runner) — це вже рівень великих команд.

### Приклад: CI цього курсу

Файл `.github/workflows/ci.yml` у корені репозиторію курсу влаштований так (скорочено):

```yaml
name: check-course

on:
  push:
  pull_request:

jobs:
  check:
    runs-on: ubuntu-24.04
    strategy:
      fail-fast: false
      matrix:
        compiler: [gcc, clang]
    steps:
      - uses: actions/checkout@v4

      - name: Інструменти
        run: sudo apt-get update && sudo apt-get install -y build-essential clang cmake

      - name: MAVLink C library (лише заголовки, для теми 4 і проєктів)
        run: git clone --depth 1 https://github.com/mavlink/c_library_v2.git third_party/c_library_v2

      - name: Перевірка курсу (${{ matrix.compiler }})
        env:
          CC: ${{ matrix.compiler }}
        run: bash scripts/check_all.sh
```

Читаємо: на **будь-який** push і PR (без фільтра гілок) запускаються два job — gcc і clang; кожен ставить
інструменти, завантажує заголовки MAVLink C library (у серйозному проєкті версію фіксують тегом або комітом,
як Unity в [уроці 9](09_modulni_testy_c.md), — тоді збірка відтворювана) і запускає скрипт
`scripts/check_all.sh`, який збирає всі приклади й вправи з `-Werror` і проганяє розв'язки. Компілятор
передається скрипту через змінну середовища `CC` ([урок 1](01_linux_pohlybleno.md)). Уся логіка — у скрипті,
тож те саме можна запустити локально: `CC=clang bash scripts/check_all.sh`. Це добра практика:
workflow — тонка обгортка, перевірки відтворюються без GitHub.

## Запусти приклад

`code/lesson10/` — готовий міні-проєкт на C: бібліотека монітора батареї (виправлена версія з
[уроку 8](08_bag_trekinh.md)), програма, тести на Unity ([урок 9](09_modulni_testy_c.md)) і workflow.
Спершу локально:

```bash
cd tema-5-merezhi-instrumenty/code/lesson10
./get_unity.sh
cmake -S . -B build
cmake --build build
ctest --test-dir build --output-on-failure
./build/battery_monitor 12450
```

**Що маєш побачити** (кінець виводу):

```
    Start 1: battery_tests
1/1 Test #1: battery_tests ....................   Passed    0.00 sec

100% tests passed, 0 tests failed out of 1

Total Test time (real) =   0.00 sec
12.45 V, 3S: 94%
```

Тепер зламай тест (у `tests/test_battery.c` заміни `TEST_ASSERT_EQUAL_INT(94, ...)` на `95`), збери
(`cmake --build build`) і запусти `ctest --test-dir build --output-on-failure` ще раз (шляхи скорочено):

```
1/1 Test #1: battery_tests ....................***Failed    0.00 sec
.../tests/test_battery.c:16:test_percent_in_range:FAIL: Expected 95 Was 94
.../tests/test_battery.c:47:test_percent_is_clamped:PASS
...
5 Tests 1 Failures 0 Ignored
FAIL

0% tests passed, 1 tests failed out of 1
...
Errors while running CTest
```

`ctest` повернув ненульовий код — у GitHub Actions крок «Тести» стане червоним. Саме так CI зупиняє
зламаний код. Поверни `94`.

**Запуск у GitHub:** workflow працює тільки з `.github/workflows/` **у корені** репозиторію. Тому створи новий
репозиторій `battery-monitor` і скопіюй у його корінь **вміст** `code/lesson10` разом з прихованою папкою `.github`:

```bash
mkdir ~/battery-monitor && cp -r tema-5-merezhi-instrumenty/code/lesson10/. ~/battery-monitor/
cd ~/battery-monitor && rm -rf build third_party      # зібране і Unity не комітимо (.gitignore)
git init -b main && git add . && git commit -m "Battery monitor with CI"
git remote add origin git@github.com:<користувач>/battery-monitor.git
git push -u origin main
```

Відкрий вкладку **Actions** — побачиш запуск `ci` і його кроки.

## Типові помилки

| Помилка | Що буде | Як виправити |
|---|---|---|
| Workflow не в корені `.github/workflows/` | вкладка Actions порожня | файл має бути в корені репозиторію |
| Tab або зсув відступу в YAML | `Invalid workflow file` | тільки пробіли; перевір `yamllint` |
| Однакове ім'я артефакту в matrix (upload-artifact v4) | другий job падає з конфліктом імені | `name: app-${{ matrix.compiler }}` |
| Токен у коді або в `run: curl -H "Authorization: ..."` | витік, токен треба відкликати | `secrets.*`, ніколи не в репозиторії |
| «Не відтворюється локально» | CI червоний, у тебе зелений | логіку — у скрипт (`check_all.sh`), CI тільки викликає його; фіксуй версії залежностей |
| Тести не повертають ненульовий код при провалі | CI зелений, хоча тест упав | `return UNITY_END();` (або `return g_failed == 0 ? 0 : 1;`) |
| У CI немає Unity | `Unity не знайдено` або тести не зібрались | крок `./get_unity.sh`; для submodule — `actions/checkout@v4` з `submodules: true` |
| Забули `git push origin v1.0.0` | реліз не з'явився | теги пушаться окремо |
| `ubuntu-latest` змінився і зламав збірку | раптом червоне без змін коду | фіксуй `ubuntu-24.04`, версії дій `@v4` |

## Вправи

Практичні — у твоєму репозиторії `battery-monitor` на GitHub:

| № | Що зробити | Складність |
|---|---|---|
| 1 | Залий проєкт на GitHub і переконайся, що workflow `ci` зелений | ★ |
| 2 | TODO 1–2 у `ci.yml`: додай `clang` у matrix і пакет `clang`; перевір, що запускається 2 job | ★ |
| 3 | TODO 3: завантаж `build/battery_monitor` як артефакт з унікальним іменем для кожного компілятора; скачай його зі сторінки запуску | ★★ |
| 4 | Додай бейдж CI у `README.md` | ★ |
| 5 | Створи гілку, зламай тест, відкрий pull request — побач червону перевірку; виправ — стане зеленою | ★★ |
| 6 | Створи тег `v1.0.0` і переконайся, що `release.yml` створив GitHub Release з файлом | ★★ |
| 7 | Додай job `firmware` для свого PlatformIO-проєкту з теми 3 (`pip install platformio`, `pio run`, артефакт `firmware.bin`, кеш `~/.platformio`) | ★★★ |

Перевір YAML перед кожним push:

```bash
yamllint -d '{extends: relaxed, rules: {line-length: disable}}' .github/workflows/
```

Порожній вивід і код виходу 0 — YAML правильний. Tab у відступі дає, наприклад,
`4:1 error syntax error: found character '\t' that cannot start any token`.

## Перевір себе

1. Чим CI відрізняється від CD?
   <details><summary>Відповідь</summary>CI — автоматична збірка і тести на кожну зміну, щоб зламаний код не потрапив в основну гілку. CD — автоматичне отримання готового до встановлення результату (реліз, прошивка), а у варіанті deployment — ще й автоматичне встановлення.</details>
2. Що робить `strategy.matrix` і навіщо `fail-fast: false`?
   <details><summary>Відповідь</summary>Матриця запускає той самий job для кожного набору значень (gcc і clang) паралельно. <code>fail-fast: false</code> не скасовує інші варіанти, коли один упав, — видно всі проблеми одразу.</details>
3. Як передати токен у workflow безпечно?
   <details><summary>Відповідь</summary>Додати його в Settings → Secrets and variables → Actions і звертатися як <code>${{ secrets.NAME }}</code> (зазвичай через <code>env:</code>). У журналі він буде замаскований.</details>
4. Чому CI має «падати», а не просто друкувати `[FAIL]`?
   <details><summary>Відповідь</summary>GitHub Actions визначає результат кроку за кодом виходу команди. Тести мають повертати ненульовий код при провалі, інакше CI буде зеленим зі зламаним кодом.</details>
5. Навіщо прошивку збирати в CI, якщо на runner немає плати?
   <details><summary>Відповідь</summary>Компіляція не потребує плати: CI ловить помилки збірки й попередження, перевіряє, що всі файли закомічені, і зберігає точний бінарник як артефакт для прошивки стенда.</details>

## Коротко

- CI: на кожен push/PR — збірка, попередження, тести; CD: тег → реліз з бінарником/прошивкою.
- GitHub Actions: `.github/workflows/*.yml` → `on`, `jobs`, `runs-on`, `steps` (`uses`/`run`).
- Matrix (gcc/clang), артефакти (`upload-artifact@v4`, унікальні імена), кеш (`actions/cache@v4`), секрети (`secrets.*`), бейдж.
- Прошивка PlatformIO в CI: `pip install platformio`, `pio run`, артефакт `.pio/build/<env>/firmware.bin`.
- Логіку перевірок — у скрипт, workflow — тонка обгортка (як `check_all.sh` у цьому курсі).
