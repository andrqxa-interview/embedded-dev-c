# Урок 10. CI/CD

> Тема 5 · аудиторія 4 год · самостійно 5 год

## Що вивчимо

- що таке безперервна інтеграція (CI) і доставка (CD) і навіщо вони в embedded;
- GitHub Actions: workflow, тригери `on:`, jobs, `runs-on`, steps, `uses`/`run`;
- matrix (stable і beta), артефакти, кеш, секрети, бейдж статусу;
- CD: теги і GitHub Releases з бінарниками й прошивками;
- CI для Cargo-проєкту: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` ([урок 9](09_modulni_testy.md)) і для прошивки embassy; розберемо CI цього курсу.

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
| **CI** (Continuous Integration) | на кожен push/PR автоматично: зібрати, перевірити попередження, запустити тести | «PR #42: stable OK, beta OK, clippy чистий, тести 57/57» |
| **CD** (Continuous Delivery) | готовий до встановлення результат з'являється автоматично | тег `v1.4.2` → реліз з `firmware.bin` |
| **CD** (Continuous Deployment) | ще й автоматично встановлюється | нова версія сервера телеметрії сама розгортається |

```
  git push ──► GitHub ──► runner (чиста віртуальна машина Ubuntu)
                           1. checkout коду
                           2. встановити інструменти
                           3. fmt, clippy, зібрати            ──► червоне: PR не зливаємо
                           4. тести (cargo test, SITL)        ──► зелене: можна в main
                           5. артефакт: бінарник / firmware.bin
  git tag v1.0.0 ──► release workflow ──► GitHub Release з файлами
```

Чим це корисно саме в embedded:
- збірка прошивки на «чистій» машині ловить «забув закомітити файл» і «працює тільки з моєю версією бібліотеки»;
- тести логіки (CRC, розбір протоколу, батарея) на ПК — `cargo test` з [уроку 9](09_modulni_testy.md), як тести логіки у [темі 3, уроці 14](../tema-3-embedded/14_mini_proekt_telemetriya.md);
- артефакт — точно відомо, який бінарник з якого коміту прошили на стенд;
- тести в SITL ([тема 4, урок 9](../tema-4-miltech/09_testuvannya_bezpeka.md)) у CI — автоматичний «політ» на кожен PR або щоночі ([урок 9](09_modulni_testy.md), розділ «Автотест у SITL»).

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
      - run: rustup toolchain install stable --profile minimal --component rustfmt,clippy   # команда shell
      - run: cargo fmt --check             # код відформатовано (rustfmt)
      - run: cargo clippy --all-targets -- -D warnings   # жодного попередження
      - run: |                             # кілька команд
          cargo test
          cargo build --release
```

| Ключ | Значення |
|---|---|
| `on:` | тригери: `push`, `pull_request`, `schedule` (cron), `workflow_dispatch` (кнопка вручну), `push: tags:` |
| `jobs.<id>.runs-on` | `ubuntu-24.04`, `ubuntu-latest`, `macos-latest`, `windows-latest` |
| `steps[].uses` | готова дія: `actions/checkout@v4` (код), `actions/upload-artifact@v4`, `actions/cache@v4`, `actions/setup-python@v5` |
| `steps[].run` | команди shell (bash на Linux) |
| `steps[].name` | підпис кроку в журналі |
| `${{ ... }}` | вирази: `${{ matrix.toolchain }}`, `${{ secrets.TOKEN }}`, `${{ github.ref_name }}` |

YAML чутливий до **відступів** (тільки пробіли, не Tab) — помилка відступу = workflow не запуститься.
Перевірка локально — утиліта `yamllint` (`sudo apt install yamllint`, macOS: `brew install yamllint`), див. «Вправи».

### Matrix: кілька конфігурацій одним описом

```yaml
    strategy:
      fail-fast: false               # не зупиняти інші варіанти, якщо один впав
      matrix:
        toolchain: [stable, beta]    # job запуститься двічі паралельно
    steps:
      - run: |
          rustup toolchain install ${{ matrix.toolchain }} --profile minimal --component rustfmt,clippy
          rustup default ${{ matrix.toolchain }}
```

`beta` — наступна версія Rust, що вийде за шість тижнів: її нові попередження clippy і зміни компілятора
видно заздалегідь, а не в день релізу. Матриця може бути багатовимірною:
`os: [ubuntu-24.04, windows-latest]` × `toolchain` = 4 job.

### Артефакти і кеш

**Артефакт** — файл, який job зберігає після себе (бінарник, прошивка, лог, `.pcap`). Завантажити — на
сторінці запуску workflow, розділ *Artifacts*.

```yaml
      - uses: actions/upload-artifact@v4
        with:
          name: battery-monitor-${{ matrix.toolchain }}   # у v4 ім'я має бути унікальним у межах запуску!
          path: target/release/battery-monitor
          retention-days: 7
```

**Кеш** — зберегти між запусками те, що довго завантажувати і збирати (крейти, зібрані залежності):

```yaml
      - uses: actions/cache@v4
        with:
          path: |
            ~/.cargo/registry
            target
          key: cargo-${{ runner.os }}-${{ matrix.toolchain }}-${{ hashFiles('**/Cargo.lock') }}
```

Змінився `Cargo.lock` — змінився ключ — кеш створиться заново. Готова дія `Swatinem/rust-cache@v2` робить
те саме одним рядком.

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
      - name: Тести і збірка
        run: |
          rustup toolchain install stable --profile minimal
          cargo test
          cargo build --release
      - name: GitHub Release
        env:
          GH_TOKEN: ${{ github.token }}
        run: gh release create "${{ github.ref_name }}" target/release/battery-monitor --title "${{ github.ref_name }}" --generate-notes
```

```bash
git tag v1.0.0
git push origin v1.0.0         # тег треба пушити окремо
```

Для прошивки замість `target/release/battery-monitor` прикладають ELF-файл прошивки (його прошиває `probe-rs`).
Версію в `Cargo.toml` (`version = "1.0.0"`) тримай такою самою, як тег. Нумерація
**MAJOR.MINOR.PATCH** (semantic versioning): PATCH — виправлення, MINOR — нові можливості, MAJOR —
несумісні зміни (наприклад, змінився формат пакета телеметрії).

### CI для прошивки (embassy)

```yaml
jobs:
  firmware:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@v4
      - run: |
          rustup toolchain install stable --profile minimal
          rustup target add thumbv7em-none-eabihf   # Cortex-M4F (Nucleo-F446RE)
      - run: cargo build --release                  # target задано в .cargo/config.toml (тема 3)
        working-directory: firmware
      - uses: actions/upload-artifact@v4
        with:
          name: firmware-nucleo_f446re
          path: firmware/target/thumbv7em-none-eabihf/release/firmware
```

Плату для цього не потрібно: CI тільки **компілює**. Тести логіки — окремим job на ПК (`cargo test`, [урок 9](09_modulni_testy.md)):
тести на `thumbv7em` не запускаються, тож логіку тримай в окремому крейті, який збирається і для ПК.
Тести на залізі — на спеціальному стенді (self-hosted runner) — це вже рівень великих команд.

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
    steps:
      - uses: actions/checkout@v4

      - name: Rust
        run: |
          rustup toolchain install stable --profile minimal --component rustfmt,clippy
          rustup target add thumbv7em-none-eabihf

      - name: Перевірка курсу
        run: bash scripts/check_all.sh
```

Читаємо: на **будь-який** push і PR (без фільтра гілок) запускається job, який ставить Rust з clippy і
target для STM32 і запускає скрипт `scripts/check_all.sh`. Скрипт збирає всі приклади з `-D warnings`,
вправи, Cargo-проєкти тем і прошивки, проганяє розв'язки через clippy і `cargo test`. Уся логіка — у
скрипті, тож те саме можна запустити локально: `bash scripts/check_all.sh`. Це добра практика:
workflow — тонка обгортка, перевірки відтворюються без GitHub.

## Запусти приклад

`code/lesson10/` — готовий міні-проєкт на Rust: бібліотека монітора батареї (виправлена версія з
[уроку 8](08_bag_trekinh.md)), програма, тести ([урок 9](09_modulni_testy.md)) і workflow.
Спершу локально — ті самі команди, що виконає CI:

```bash
cd tema-5-merezhi-instrumenty/code/lesson10
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run --release -- 12450
```

**Що маєш побачити** (уривок):

```
     Running tests/test_battery.rs (target/debug/.../test_battery-...)

running 5 tests
test low_battery_warning ... ok
test percent_in_range ... ok
test percent_is_clamped ... ok
test voltage_has_two_decimals ... ok
test zero_cells_gives_zero ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
...
12.45 V, 3S: 94%
```

`cargo fmt --check` і `cargo clippy` нічого не друкують, коли все гаразд. Тепер зламай тест (у
`tests/test_battery.rs` заміни `94` на `95`) і запусти `cargo test` ще раз:

```
test percent_in_range ... FAILED
...
thread 'percent_in_range' (...) panicked at tests/test_battery.rs:7:5:
assertion `left == right` failed
  left: 94
 right: 95
...
test result: FAILED. 4 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test test_battery`
```

`cargo test` повернув код 101 — у GitHub Actions крок «Тести» стане червоним. Саме так CI зупиняє
зламаний код. Поверни `94`. Так само червоним стане крок «Формат», якщо код не відформатовано
(`cargo fmt --check` друкує `Diff in .../src/lib.rs:16:` і різницю), і крок «Clippy» на будь-якому
попередженні, наприклад `` error: function `unused_helper` is never used ``.

**Запуск у GitHub:** workflow працює тільки з `.github/workflows/` **у корені** репозиторію. Тому створи новий
репозиторій `battery-monitor` і скопіюй у його корінь **вміст** `code/lesson10` разом з прихованою папкою `.github`:

```bash
mkdir ~/battery-monitor && cp -r tema-5-merezhi-instrumenty/code/lesson10/. ~/battery-monitor/
cd ~/battery-monitor && rm -rf target               # зібране не комітимо (.gitignore)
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
| Забули `cargo fmt` перед комітом | крок «Формат» червоний: `Diff in ...` | `cargo fmt` локально; у редакторі — format on save |
| Нове попередження clippy у `beta` | `stable` зелений, `beta` червоний | виправ попередження зараз — за шість тижнів воно буде і в `stable` |
| Однакове ім'я артефакту в matrix (upload-artifact v4) | другий job падає з конфліктом імені | `name: app-${{ matrix.toolchain }}` |
| Токен у коді або в `run: curl -H "Authorization: ..."` | витік, токен треба відкликати | `secrets.*`, ніколи не в репозиторії |
| «Не відтворюється локально» | CI червоний, у тебе зелений | логіку — у скрипт (`check_all.sh`), CI тільки викликає його; фіксуй версії залежностей |
| Свій тестовий «фреймворк» не повертає ненульовий код | CI зелений, хоча тест упав | `#[test]` + `cargo test` роблять це самі; у своєму — `std::process::exit(1)` при провалі |
| У CI немає target для прошивки | `` error[E0463]: can't find crate for `core` `` і `` note: the `thumbv7em-none-eabihf` target may not be installed `` | крок `rustup target add thumbv7em-none-eabihf` |
| Забули `git push origin v1.0.0` | реліз не з'явився | теги пушаться окремо |
| `ubuntu-latest` змінився і зламав збірку | раптом червоне без змін коду | фіксуй `ubuntu-24.04`, версії дій `@v4`; версію Rust — файлом `rust-toolchain.toml` |

## Вправи

Практичні — у твоєму репозиторії `battery-monitor` на GitHub:

| № | Що зробити | Складність |
|---|---|---|
| 1 | Залий проєкт на GitHub і переконайся, що workflow `ci` зелений | ★ |
| 2 | TODO 1–2 у `ci.yml`: додай `beta` у matrix і кеш Cargo; перевір, що запускається 2 job і другий запуск швидший | ★–★★ |
| 3 | TODO 3: завантаж `target/release/battery-monitor` як артефакт з унікальним іменем для кожної версії Rust; скачай його зі сторінки запуску | ★★ |
| 4 | Додай бейдж CI у `README.md` | ★ |
| 5 | Створи гілку, зламай тест, відкрий pull request — побач червону перевірку; виправ — стане зеленою | ★★ |
| 6 | Створи тег `v1.0.0` і переконайся, що `release.yml` створив GitHub Release з файлом | ★★ |
| 7 | Додай job `firmware` для свого embassy-проєкту з теми 3 (`rustup target add thumbv7em-none-eabihf`, `cargo build --release`, артефакт — ELF прошивки, кеш `target`) | ★★★ |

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
   <details><summary>Відповідь</summary>Матриця запускає той самий job для кожного набору значень (stable і beta) паралельно. <code>fail-fast: false</code> не скасовує інші варіанти, коли один упав, — видно всі проблеми одразу.</details>
3. Як передати токен у workflow безпечно?
   <details><summary>Відповідь</summary>Додати його в Settings → Secrets and variables → Actions і звертатися як <code>${{ secrets.NAME }}</code> (зазвичай через <code>env:</code>). У журналі він буде замаскований.</details>
4. Чому CI має «падати», а не просто друкувати `[FAIL]`?
   <details><summary>Відповідь</summary>GitHub Actions визначає результат кроку за кодом виходу команди. Тести мають повертати ненульовий код при провалі (<code>cargo test</code> повертає 101), інакше CI буде зеленим зі зламаним кодом.</details>
5. Навіщо прошивку збирати в CI, якщо на runner немає плати?
   <details><summary>Відповідь</summary>Компіляція не потребує плати: CI ловить помилки збірки й попередження, перевіряє, що всі файли закомічені, і зберігає точний бінарник як артефакт для прошивки стенда.</details>

## Коротко

- CI: на кожен push/PR — `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`; CD: тег → реліз з бінарником/прошивкою.
- GitHub Actions: `.github/workflows/*.yml` → `on`, `jobs`, `runs-on`, `steps` (`uses`/`run`).
- Matrix (stable/beta), артефакти (`upload-artifact@v4`, унікальні імена), кеш (`actions/cache@v4`), секрети (`secrets.*`), бейдж.
- Прошивка в CI: `rustup target add thumbv7em-none-eabihf`, `cargo build --release`, артефакт — ELF з `target/thumbv7em-none-eabihf/release/`.
- Логіку перевірок — у скрипт, workflow — тонка обгортка (як `check_all.sh` у цьому курсі).
