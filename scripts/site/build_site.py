#!/usr/bin/env python3
"""Генератор інтерактивного сайту курсу для GitHub Pages.

Читає уроки всіх тем (tema-*/NN_*.md) і робить з них HTML-сторінки в docs/:
навігація, прогрес, кнопки «скопіювати», картки «Перевір себе», чекліст вправ
і інтерактивні віджети (docs/assets/widgets/*.js, де вставляти — widgets_map.json).

Запуск з кореня репозиторію (потрібен пакет markdown і pygments: pip install markdown pygments):
    python3 scripts/site/build_site.py              # уроки, сторінки тем, головна
    python3 scripts/site/build_site.py --sandbox    # + пісочниця C (docs/pisochnytsia.html)

Це інструмент для того, хто підтримує сайт. Слухачам Python не потрібен — вони відкривають
готовий сайт на GitHub Pages.
"""
import html
import json
import re
import sys
from pathlib import Path

import markdown
from pygments import highlight
from pygments.formatters import HtmlFormatter
from pygments.lexers import RustLexer

ROOT = Path(__file__).resolve().parents[2]
DOCS = ROOT / "docs"
SITE_DIR = Path(__file__).resolve().parent
REPO_URL = "https://github.com/Vovchick4/embedded-dev-cpp"
BRANCH = "main"

TOPICS = [
    # (папка, slug на сайті, назва, чи є інтерактивна версія)
    ("tema-1-rust", "tema-1", "Тема 1. Основи програмування на Rust", True),
    ("tema-2-algorytmy", "tema-2", "Тема 2. Алгоритми, структури даних і математика", True),
    ("tema-3-embedded", "tema-3", "Тема 3. Embedded-розробка на мікроконтролерах", True),
    ("tema-4-miltech", "tema-4", "Тема 4. MilTech системи: автопілот, дрони, симуляція", True),
    ("tema-5-merezhi-instrumenty", "tema-5", "Тема 5. Мережі та інструменти інженера", True),
]


class LangHtmlFormatter(HtmlFormatter):
    """Як звичайний HtmlFormatter, але додає мову блоку в <code class="language-rust">.
    За класом language-c runner.js додає кнопку «▶ Запустити» (пісочниця вміє лише C)."""

    def __init__(self, **options):
        self.lang_str = options.pop("lang_str", "") or ""
        super().__init__(**options)

    def _wrap_code(self, inner):
        lang = self.lang_str if self.lang_str and self.lang_str != "language-" else ""
        yield 0, f'<code class="{lang}">' if lang else "<code>"
        yield from inner
        yield 0, "</code>"


def embed_examples(body_html):
    """Після блоку «cd tema-X/code/lessonNN + rustc --edition 2024 name.rs && ./name» вставити повний код
    цього файлу (згорнутий <details>), щоб його можна було переглянути, не відкриваючи GitHub."""

    def repl(m):
        block = m.group(0)
        text = html.unescape(re.sub(r"<[^>]+>", "", block))
        cd = re.search(r"^\s*cd\s+(tema-[\w-]+/code/lesson\d+)\s*$", text, re.M)
        # лише «rustc ... name.rs && ./name» без аргументів запуску
        rc = re.search(r"^\s*rustc\s+[^\n]*?(?<!\S)([\w-]+)\.rs\s*&&\s*\./([\w-]+)\s*$", text, re.M)
        if not cd or not rc or rc.group(1) != rc.group(2):
            return block
        src = ROOT / cd.group(1) / f"{rc.group(1)}.rs"
        if not src.is_file():
            return block
        code_html = highlight(src.read_text(encoding="utf-8"), RustLexer(),
                              LangHtmlFormatter(cssclass="hl", wrapcode=True, lang_str="language-rust"))
        return (block + f'<details class="run-example"><summary>Повний код <code>{html.escape(src.name)}</code> '
                f'з репозиторію</summary>{code_html}</details>')

    return re.sub(r'<div class="hl"><pre><span></span><code class="language-bash">.*?</code></pre></div>',
                  repl, body_html, flags=re.S)


def slugify(text, sep="-"):
    """Id заголовка: кирилиця лишається, пробіли і знаки -> дефіс."""
    text = re.sub(r"<[^>]+>", "", text)
    text = html.unescape(text).strip().lower()
    text = re.sub(r"[^\w\s-]", "", text, flags=re.UNICODE)
    return re.sub(r"[\s_-]+", sep, text).strip(sep) or "section"


def lesson_meta(md_text):
    title = re.search(r"^# (.+)$", md_text, re.M).group(1).strip()
    hours = re.search(r"^> (Тема .+)$", md_text, re.M)
    return title, hours.group(1).strip() if hours else ""


def short_title(title):
    """«Урок 4. Змінні та типи даних, переповнення» -> («4», «Змінні та типи даних, переповнення»)."""
    m = re.match(r"Урок (\d+)\.\s*(.+)", title)
    return (m.group(1), m.group(2)) if m else ("", title)


def rewrite_links(body_html, topic_dir, has_html_topic):
    """Посилання на .md і code/ -> HTML-сторінки або GitHub."""

    def repl(m):
        href = m.group(1)
        if href.startswith(("http://", "https://", "mailto:", "#")):
            return m.group(0)
        anchor = ""
        if "#" in href:
            href, anchor = href.split("#", 1)
            anchor = "#" + anchor
        # урок цієї ж теми
        if re.fullmatch(r"\d\d_[\w-]+\.md", href):
            return f'href="{href[:-3]}.html{anchor}"'
        if href == "README.md":
            return f'href="index.html{anchor}"'
        # усе інше — на GitHub відносно папки теми
        target = (Path(topic_dir) / href).as_posix()
        parts = []
        for p in target.split("/"):
            if p == "..":
                if parts:
                    parts.pop()
            elif p not in ("", "."):
                parts.append(p)
        path = "/".join(parts)
        # урок або README іншої інтерактивної теми -> сторінка сайту
        mt = re.fullmatch(r"(tema-[\w-]+)/(\d\d_[\w-]+|README)\.md", path)
        if mt:
            for d, sl, _t, has in TOPICS:
                if d == mt.group(1) and has:
                    page_name = "index" if mt.group(2) == "README" else mt.group(2)
                    return f'href="../{sl}/{page_name}.html{anchor}"'
        kind = "blob" if re.search(r"\.\w+$", path) else "tree"
        return f'href="{REPO_URL}/{kind}/{BRANCH}/{path}{anchor}" target="_blank" rel="noopener"'

    return re.sub(r'href="([^"]+)"', repl, body_html)


def insert_widgets(body_html, widgets):
    """Після заголовка h3 з потрібним текстом вставити контейнер віджета."""
    used = []
    for heading, wid in widgets:
        pattern = re.compile(r"(<h3 id=\"[^\"]*\">" + re.escape(html.escape(heading, quote=False)) + r"</h3>)")
        if not pattern.search(body_html):
            # заголовок може містити <code> — порівнюємо по тексту
            for m in re.finditer(r"<h3 id=\"[^\"]*\">(.*?)</h3>", body_html):
                if re.sub(r"<[^>]+>", "", m.group(1)).strip() == heading:
                    pattern = re.compile(re.escape(m.group(0)))
                    break
        block = (f'<div class="widget" data-widget="{wid}">'
                 f'<noscript>Інтерактивний приклад потребує JavaScript.</noscript></div>')
        body_html, n = pattern.subn(lambda m: m.group(0) + block, body_html, count=1)
        if n:
            used.append(wid)
        else:
            print(f"  УВАГА: заголовок «{heading}» не знайдено — віджет {wid} не вставлено", file=sys.stderr)
    return body_html, used


def enhance_sections(body_html):
    """Позначити розділи класами, щоб JS і CSS знали, що з ними робити."""
    mark = {
        "Запусти приклад": "sec-run",
        "Типові помилки": "sec-mistakes",
        "Вправи": "sec-exercises",
        "Перевір себе": "sec-quiz",
        "Коротко": "sec-summary",
        "Що вивчимо": "sec-goals",
    }
    parts = re.split(r"(<h2 id=\"[^\"]*\">.*?</h2>)", body_html)
    out = [parts[0]]
    for i in range(1, len(parts), 2):
        head, content = parts[i], parts[i + 1]
        text = re.sub(r"<[^>]+>", "", head).strip()
        cls = next((c for k, c in mark.items() if text.startswith(k)), "")
        out.append(f'<section class="lesson-section {cls}">{head}{content}</section>')
    return "".join(out)


def toc_from(body_html):
    items = []
    for m in re.finditer(r"<h2 id=\"([^\"]+)\">(.*?)</h2>", body_html):
        items.append((m.group(1), re.sub(r"<[^>]+>", "", m.group(2))))
    return items


def page(title, body, nav_html, toc, depth, lesson_info, scripts):
    up = "../" * depth
    toc_html = "".join(f'<li><a href="#{i}">{html.escape(t)}</a></li>' for i, t in toc)
    widget_scripts = "".join(f'<script src="{up}assets/widgets/{w}.js" defer></script>' for w in scripts)
    data = json.dumps(lesson_info, ensure_ascii=False)
    return f"""<!doctype html>
<html lang="uk">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{html.escape(title)} · Embedded Dev Rust</title>
<link rel="stylesheet" href="{up}assets/site.css">
<link rel="stylesheet" href="{up}assets/code.css">
<link rel="stylesheet" href="{up}assets/runner.css">
<script>try{{var t=localStorage.getItem('edc-theme');if(t)document.documentElement.dataset.theme=t;}}catch(e){{}}</script>
</head>
<body>
<a class="skip-link" href="#main">До змісту</a>
<header class="topbar">
  <button class="nav-toggle" aria-label="Меню" aria-expanded="false">☰</button>
  <a class="brand" href="{up}index.html">Embedded Dev Rust</a>
  <div class="progress-mini" aria-live="polite"></div>
  <button class="theme-toggle" aria-label="Світла / темна тема">◐</button>
</header>
<div class="layout">
  <nav class="sidebar" aria-label="Уроки">{nav_html}</nav>
  <main id="main" class="content">
    {body}
  </main>
  <aside class="toc" aria-label="На цій сторінці">{'<p class="toc-title">На цій сторінці</p><ul>' + toc_html + '</ul>' if toc else ''}</aside>
</div>
<script>window.LESSON = {data};</script>
<script src="{up}assets/site.js" defer></script>
<script src="{up}assets/runner.js" defer></script>
{widget_scripts}
</body>
</html>
"""


def build():
    md = markdown.Markdown(
        extensions=["fenced_code", "tables", "toc", "sane_lists", "codehilite"],
        extension_configs={
            "toc": {"slugify": slugify, "permalink": False},
            "codehilite": {"guess_lang": False, "css_class": "hl", "pygments_formatter": LangHtmlFormatter},
        },
    )
    widgets_map = json.loads((SITE_DIR / "widgets_map.json").read_text(encoding="utf-8"))
    # Додаткові карти по темах: widgets_map.tema-2.json = {"01": [[заголовок, id], ...], ...}
    for extra in sorted(SITE_DIR.glob("widgets_map.tema-*.json")):
        sl = extra.stem.split(".", 1)[1]
        widgets_map.setdefault(sl, {}).update(json.loads(extra.read_text(encoding="utf-8")))
    only = sys.argv[sys.argv.index("--only") + 1] if "--only" in sys.argv else None
    (DOCS / "assets").mkdir(parents=True, exist_ok=True)
    (DOCS / "assets" / "code.css").write_text(
        "/* Підсвітка коду (pygments), світла і темна теми */\n"
        + HtmlFormatter(style="friendly").get_style_defs(":root:not([data-theme=dark]) .hl")
        + "\n@media (prefers-color-scheme: dark){"
        + HtmlFormatter(style="monokai").get_style_defs(":root:not([data-theme=light]) .hl")
        + "}\n"
        + HtmlFormatter(style="monokai").get_style_defs(":root[data-theme=dark] .hl"),
        encoding="utf-8",
    )
    (DOCS / ".nojekyll").write_text("", encoding="utf-8")

    for topic_dir, slug, topic_title, has_html in TOPICS:
        if not has_html or (only and slug != only):
            continue
        src = ROOT / topic_dir
        lessons = sorted(src.glob("[0-9][0-9]_*.md"))
        metas = []
        for f in lessons:
            text = f.read_text(encoding="utf-8")
            title, hours = lesson_meta(text)
            num, name = short_title(title)
            metas.append({"file": f, "id": f.stem[:2], "slug": f.stem, "title": title, "num": num, "name": name, "hours": hours})

        out_dir = DOCS / slug
        out_dir.mkdir(parents=True, exist_ok=True)

        def nav(active):
            items = [f'<p class="nav-topic"><a href="index.html">{html.escape(topic_title)}</a></p><ol class="nav-lessons">']
            for m in metas:
                cur = ' aria-current="page"' if m["id"] == active else ""
                items.append(f'<li data-lesson="{m["id"]}"><a href="{m["slug"]}.html"{cur}>'
                             f'<span class="nav-num">{m["num"]}</span><span class="nav-name">{html.escape(m["name"])}</span>'
                             f'<span class="nav-done" aria-hidden="true"></span></a></li>')
            items.append("</ol><p class=\"nav-other\">Інші теми</p><ul class=\"nav-topics\">")
            for d, sl, t, has in TOPICS:
                if sl == slug:
                    continue
                if has:
                    items.append(f'<li><a href="../{sl}/index.html">{html.escape(t)}</a></li>')
                else:
                    items.append(f'<li><a href="{REPO_URL}/tree/{BRANCH}/{d}" target="_blank" rel="noopener">{html.escape(t)}</a></li>')
            items.append('<li><a href="../pisochnytsia.html">Пісочниця C (компілятор у браузері)</a></li>')
            items.append("</ul>")
            return "".join(items)

        for i, m in enumerate(metas):
            md.reset()
            text = m["file"].read_text(encoding="utf-8")
            text = re.sub(r"^# .+\n", "", text, count=1)          # заголовок малюємо самі
            text = re.sub(r"^> Тема .+\n", "", text, count=1, flags=re.M)
            body = md.convert(text)
            body = rewrite_links(body, topic_dir, True)
            body = embed_examples(body)
            body, used = insert_widgets(body, widgets_map.get(slug, {}).get(m["id"], []))
            body = enhance_sections(body)
            toc = toc_from(body)
            prev_m = metas[i - 1] if i > 0 else None
            next_m = metas[i + 1] if i + 1 < len(metas) else None
            code_url = f"{REPO_URL}/tree/{BRANCH}/{topic_dir}/code/lesson{m['id']}"
            header = (f'<p class="crumbs"><a href="index.html">{html.escape(topic_title)}</a></p>'
                      f'<h1><span class="lesson-num">Урок {m["num"]}</span> {html.escape(m["name"])}</h1>'
                      f'<p class="lesson-meta">{html.escape(m["hours"])}'
                      f' · <a href="{code_url}" target="_blank" rel="noopener">Код уроку на GitHub</a>'
                      f' · <a href="{REPO_URL}/blob/{BRANCH}/{topic_dir}/{m["slug"]}.md" target="_blank" rel="noopener">Markdown-версія</a></p>')
            footer = '<div class="lesson-done-wrap"><button class="lesson-done" type="button">Позначити урок як пройдений</button></div><nav class="pager">'
            footer += (f'<a class="prev" href="{prev_m["slug"]}.html">← Урок {prev_m["num"]}. {html.escape(prev_m["name"])}</a>'
                       if prev_m else '<span></span>')
            footer += (f'<a class="next" href="{next_m["slug"]}.html">Урок {next_m["num"]}. {html.escape(next_m["name"])} →</a>'
                       if next_m else '<span></span>')
            footer += "</nav>"
            info = {"topic": slug, "id": m["id"], "title": m["title"], "lessons": [x["id"] for x in metas]}
            out = page(m["title"], header + body + footer, nav(m["id"]), toc, 1, info, used)
            (out_dir / f"{m['slug']}.html").write_text(out, encoding="utf-8")
            print(f"  {slug}/{m['slug']}.html  (віджети: {', '.join(used) or '—'})")

        # Сторінка теми з README
        md.reset()
        readme = (src / "README.md").read_text(encoding="utf-8")
        readme_title = re.search(r"^# (.+)$", readme, re.M).group(1)
        readme = re.sub(r"^# .+\n", "", readme, count=1)
        body = rewrite_links(md.convert(readme), topic_dir, True)
        cards = ['<h2 id="uroky-interaktyv">Уроки</h2><ol class="lesson-cards">']
        for m in metas:
            cards.append(f'<li data-lesson="{m["id"]}"><a href="{m["slug"]}.html"><span class="card-num">{m["num"]}</span>'
                         f'<span class="card-name">{html.escape(m["name"])}</span><span class="card-hours">{html.escape(re.sub(r"^Тема \d+ · ", "", m["hours"]))}</span>'
                         f'<span class="card-done" aria-hidden="true"></span></a></li>')
        cards.append("</ol>")
        head = f'<h1>{html.escape(readme_title)}</h1><div class="topic-progress"></div>'
        info = {"topic": slug, "id": "index", "title": readme_title, "lessons": [x["id"] for x in metas]}
        (out_dir / "index.html").write_text(page(readme_title, head + "".join(cards) + body, nav(None), [], 1, info, []), encoding="utf-8")
        print(f"  {slug}/index.html")

    # Головна сторінка сайту
    rows = []
    for d, s, t, has in TOPICS:
        if has:
            rows.append(f'<li class="topic-card ready"><a href="{s}/index.html"><strong>{html.escape(t)}</strong>'
                        f'<span>Інтерактивна версія: віджети, вправи, самоперевірка</span></a></li>')
        else:
            rows.append(f'<li class="topic-card"><a href="{REPO_URL}/tree/{BRANCH}/{d}" target="_blank" rel="noopener">'
                        f'<strong>{html.escape(t)}</strong><span>Поки в репозиторії (Markdown)</span></a></li>')
    home = (f'<h1>Embedded Dev Rust</h1><p class="lead">Курс підготовки Embedded-інженерів з нуля: мова Rust, '
            f'мікроконтролери STM32 з embassy, автопілот ArduPilot, мережі. Створено разом з компанією-партнером, '
            f'яка працевлаштовує випускників.</p><ul class="topic-cards">{"".join(rows)}</ul>'
            f'<p class="sandbox-promo"><a href="pisochnytsia.html"><strong>Пісочниця C</strong></a> — пиши і запускай програми на C '
            f'прямо в браузері (справжній компілятор clang у WebAssembly, без встановлення). Rust з уроків збирай у терміналі: '
            f'<code>rustc --edition 2024 example.rs &amp;&amp; ./example</code>.</p>'
            f'<p class="muted">Повний курс з кодом і проєктами — у <a href="{REPO_URL}" target="_blank" rel="noopener">репозиторії на GitHub</a>. '
            f'Прогрес зберігається лише у твоєму браузері.</p>')
    home_nav = (f'<p class="nav-topic">Теми курсу</p><ul class="nav-topics">'
                + "".join(f'<li><a href="{s + "/index.html" if has else REPO_URL + "/tree/" + BRANCH + "/" + d}">{html.escape(t)}</a></li>'
                          for d, s, t, has in TOPICS)
                + '<li><a href="pisochnytsia.html">Пісочниця C (компілятор у браузері)</a></li></ul>')
    info = {"topic": "", "id": "home", "title": "Embedded Dev Rust", "lessons": []}
    (DOCS / "index.html").write_text(page("Головна", home, home_nav, [], 0, info, []), encoding="utf-8")
    print("  index.html")
    if "--sandbox" in sys.argv:   # пісочниця C — окрема сторінка, без прапорця не перегенеровується
        build_sandbox(home_nav)


def build_sandbox(nav_html):
    """docs/pisochnytsia.html — редактор + компілятор C у браузері (runner.js) з прикладами з
    scripts/site/pisochnytsia/*.c (перший коментар — назва, рядок «// stdin: …» — вхідні дані)."""
    examples = []
    for f in sorted((SITE_DIR / "pisochnytsia").glob("*.c")):
        code = f.read_text(encoding="utf-8")
        title = re.match(r"/\*\s*(.+?)\s*\*/", code).group(1)
        stdin = re.search(r"^// stdin: (.*)\n", code, re.M)
        if stdin:
            code = code.replace(stdin.group(0), "", 1)
        examples.append({"title": title, "code": code, "stdin": stdin.group(1) + "\n" if stdin else ""})
    data = json.dumps(examples, ensure_ascii=False).replace("</", "<\\/")
    body = f"""<h1>Пісочниця C</h1>
<p class="lead">Пиши програму на C і натискай «Запустити»: код компілює справжній clang, перетворений у WebAssembly,
і програма виконується прямо в цьому браузері — без сервера і без встановлення.</p>
<div id="edc-sandbox" class="sandbox"><noscript>Пісочниця потребує JavaScript.</noscript></div>
<script type="application/json" id="edc-sandbox-examples">{data}</script>
<section class="lesson-section sandbox-limits">
<h2 id="yak-korystuvatysia">Як користуватися</h2>
<ul>
<li><strong>Перший запуск</strong> завантажує компілятор (~17 МБ) — один раз; далі він береться з кешу браузера і запуск займає секунду.</li>
<li><strong>Tab</strong> у редакторі — відступ 4 пробіли, <strong>Esc</strong> — вийти з редактора, <strong>Ctrl+Enter</strong> — запустити.</li>
<li><strong>scanf / getchar / fgets</strong> читають з поля «Вхідні дані (stdin)» — впиши туди все заздалегідь (як <code>echo "4 15.4" | ./example</code>).</li>
<li><strong>Нескінченний цикл</strong> — натисни «Зупинити»; без цього програму зупинить ліміт 10 секунд.</li>
<li><strong>«Посилання з кодом»</strong> кладе код в адресу сторінки (після <code>#code=</code>) — його можна надіслати викладачу чи одногрупнику.
Останній код також запам'ятовується в цьому браузері.</li>
</ul>
<h2 id="obmezhennya">Обмеження (чесно)</h2>
<ul>
<li>Це <strong>clang 8 → WebAssembly (wasm32-wasi)</strong>, а не gcc і не ARM. Ключі: <code>-std=c11 -Wall -Wextra -O0</code>;
попередження clang і gcc трохи відрізняються формулюванням.</li>
<li>Платформа <strong>32-бітна</strong>: <code>sizeof(long) = 4</code>, <code>sizeof(void *) = 4</code>, <code>sizeof(size_t) = 4</code>
(на 64-бітному Linux — 8, 8, 8; на STM32 — 4, 4, 4), <code>sizeof(long double) = 16</code>. Тому приклади з
<code>sizeof</code> вказівника чи <code>strtol</code> до <code>LONG_MAX</code> дають інші числа, ніж у «Що маєш побачити».</li>
<li>Немає HAL і заліза STM32, сокетів, послідовного порту (termios), потоків, файлів пристроїв; програма — лише один файл
(без своїх <code>#include "…"</code>). Файли, які програма створює через <code>fopen</code>, живуть лише в пам'яті до кінця запуску.</li>
<li>Помилки пам'яті поводяться інакше, ніж на ПК: читання/запис через <code>NULL</code> у WebAssembly <strong>не падає</strong>
(адреса 0 — звичайна пам'ять), вихід за межі масиву часто теж мовчить. Переповнення стеку і ділення цілого на нуль — зупиняють програму з повідомленням.
Для пошуку таких помилок — gcc з <code>-fsanitize=address</code> і gdb (тема 1, урок 11).</li>
<li><code>sleep</code>/<code>usleep</code> і функції ОС з <code>&lt;unistd.h&gt;</code> не працюють як у Linux; вивід — не більше 1 МБ; пам'ять — до 256 МБ.</li>
<li>Для повної перевірки завжди збирай у терміналі: <code>gcc -std=c11 -Wall -Wextra example.c -o example &amp;&amp; ./example</code>
(<a href="tema-1/02_linux_i_terminal.html">тема 1, урок 2</a>).</li>
</ul>
<p class="muted">Компілятор: <a href="https://github.com/binji/wasm-clang" target="_blank" rel="noopener">binji/wasm-clang</a>
(Apache-2.0 з винятком LLVM), файли — <code>assets/compiler/</code>.</p>
</section>"""
    info = {"topic": "", "id": "sandbox", "title": "Пісочниця C", "lessons": []}
    (DOCS / "pisochnytsia.html").write_text(page("Пісочниця C", body, nav_html, [], 0, info, []), encoding="utf-8")
    print("  pisochnytsia.html")


if __name__ == "__main__":
    build()
