#!/usr/bin/env bash
# Перевірка всього курсу: приклади, вправи, Cargo-проєкти, розв'язки; проєкти на C.
# Для викладача і для GitHub Actions. Слухачам запускати не обов'язково.
#
#   bash scripts/check_all.sh              # проєкти на C — компілятором gcc
#   CC=clang bash scripts/check_all.sh     # проєкти на C — компілятором clang
#
# Rust-код знаходиться сам, нічого дописувати сюди не треба:
#   tema-*/code/lesson*/{example,exercises,buggy}.rs — збираються rustc (приклади — без попереджень)
#   tema-*/code/lesson*/nostd_*.rs               — збираються як бібліотека
#   tema-*/code/**/Cargo.toml                    — cargo build --all-targets (тести-заготовки можуть падати)
#   rozvyazky/tema-*/lesson*_exercises.rs        — clippy без попереджень і запуск: усі [OK]
#   rozvyazky/tema-*/**/Cargo.toml               — cargo clippy + cargo test
# Прошивки (.cargo/config.toml з target thumbv*) лише збираються: тести запускаються тільки на ПК.
#
# MAVLink C library для проєктів (у репозиторій не комітимо) скрипт клонує сам або бере MAVLINK_DIR.
set -u
cd "$(dirname "$0")/.."
ROOT="$(pwd)"
CC="${CC:-gcc}"
CFLAGS="-std=c11 -Wall -Wextra -Werror"
BUILD="${BUILD_DIR:-$ROOT/build-check}"
SOL="$ROOT/dlya-vykladacha/rozvyazky"
mkdir -p "$BUILD"
FAILED=0
PASSED=0

ok()   { echo "  [OK]   $1"; PASSED=$((PASSED + 1)); }
fail() { echo "  [FAIL] $1"; FAILED=$((FAILED + 1)); }

step() {   # step <назва> <команда...> — команда має завершитись з кодом 0
    local name="$1"
    shift
    if "$@" > "$BUILD/step.log" 2>&1; then
        ok "$name"
        return 0
    fi
    fail "$name"
    grep -E "FAIL|error|warning|panicked" "$BUILD/step.log" | head -15 | sed 's/^/        /'
    return 1
}

cargo_dirs() {   # cargo_dirs <корінь...> — папки з Cargo.toml, без членів workspace і без target/
    find "$@" -name Cargo.toml -not -path '*/target/*' 2>/dev/null | sort | while read -r toml; do
        d="$(dirname "$toml")"
        p="$(dirname "$d")"
        nested=0
        while [ "$p" != "$ROOT" ] && [ "$p" != "/" ] && [ "$p" != "." ]; do
            [ -f "$p/Cargo.toml" ] && nested=1 && break
            p="$(dirname "$p")"
        done
        [ "$nested" -eq 0 ] && echo "$d"
    done
}

is_firmware() { grep -qs 'thumbv' "$1/.cargo/config.toml"; }

# cargo_in <папка> <аргументи cargo...> — з папки проєкту (щоб діяв її .cargo/config.toml), зі своїм target/:
# у заготовки і розв'язку однакові імена крейтів, спільний target/ їх плутає.
cargo_in() {
    local d="$1"
    shift
    (cd "$d" && CARGO_TARGET_DIR="$BUILD/cargo/$(echo "${d#$ROOT/}" | tr '/' '_')" cargo "$@")
}

compile_c() {   # compile_c <out> <sources...>
    local out="$1"
    shift
    step "gcc: ${*#$ROOT/}" "$CC" $CFLAGS "$@" -o "$out" -lm
}

cmake_build() {   # cmake_build <src dir> <build dir> [cmake args]
    local src="$1" bld="$2"
    shift 2
    step "cmake: ${src#$ROOT/}" bash -c 'cmake -S "$1" -B "$2" -DCMAKE_C_COMPILER="$3" -DCMAKE_C_FLAGS="-Wall -Wextra -Werror" "${@:4}" && cmake --build "$2" -j 4' \
        _ "$src" "$bld" "$CC" "$@"
}

echo "== $(rustc --version), C: $CC"

echo "== 1. Приклади і вправи (rustc)"
for f in tema-*/code/lesson*/example.rs tema-*/code/lesson*/exercises.rs tema-*/code/lesson*/buggy.rs tema-*/code/lesson*/nostd_*.rs; do
    [ -f "$f" ] || continue
    out="$BUILD/$(echo "$f" | tr '/' '_' | sed 's/\.rs$//')"
    case "$f" in
        */example.rs) step "rustc: $f" rustc --edition 2024 -D warnings "$f" -o "$out" ;;
        */nostd_*.rs) step "rustc: $f" rustc --edition 2024 -D warnings --crate-type=lib "$f" -o "$out.rlib" ;;
        *)            step "rustc: $f" rustc --edition 2024 "$f" -o "$out" ;;
    esac
done

echo "== 2. Cargo-проєкти тем (заготовки)"
for d in $(cargo_dirs "$ROOT"/tema-*/code); do
    step "cargo build: ${d#$ROOT/}" cargo_in "$d" build --quiet --all-targets
done

if [ -d "$SOL" ]; then
    echo "== 3. Розв'язки (мають дати всі [OK])"
    for f in "$SOL"/tema-*/lesson*_exercises.rs; do
        [ -f "$f" ] || continue
        out="$BUILD/sol_$(basename "$(dirname "$f")")_$(basename "$f" .rs)"
        step "clippy: ${f#$ROOT/}" clippy-driver --edition 2024 -D warnings "$f" -o "$out" \
            && step "розв'язок проходить: ${f#$ROOT/}" bash -c "cd '$(dirname "$f")' && '$out'"
    done
    for d in $(cargo_dirs "$SOL"/tema-*); do
        step "cargo clippy: ${d#$ROOT/}" cargo_in "$d" clippy --quiet --all-targets -- -D warnings || continue
        if is_firmware "$d"; then
            step "cargo build --release: ${d#$ROOT/}" cargo_in "$d" build --quiet --release
        else
            step "cargo test: ${d#$ROOT/}" cargo_in "$d" test --quiet
        fi
    done
else
    echo "== 3. Розв'язки: папки dlya-vykladacha/rozvyazky немає — пропускаю"
fi

echo "== 4. Проєкти на C"
if [ -z "${MAVLINK_DIR:-}" ]; then
    MAVLINK_DIR="$BUILD/deps/c_library_v2"
    [ -f "$MAVLINK_DIR/ardupilotmega/mavlink.h" ] || git clone -q --depth 1 https://github.com/mavlink/c_library_v2 "$MAVLINK_DIR"
fi

cmake_build "$ROOT/proekty/realnyi-dron/code" "$BUILD/dron" -DMAVLINK_DIR="$MAVLINK_DIR" \
    && step "ctest: реальний дрон (вартовий)" ctest --test-dir "$BUILD/dron" --output-on-failure

P="$ROOT/proekty/pidsumkovyi-proekt/code"
if cmake_build "$P" "$BUILD/proekt" -DMAVLINK_DIR="$MAVLINK_DIR"; then
    step "тести підсумкового проєкту" bash -c "cd '$P' && '$BUILD/proekt/tests'"
    for map in lesson misto; do
        step "планувальник: карта $map" bash -c "cd '$BUILD' && '$BUILD/proekt/plan' '$P/maps/$map.txt'"
    done
    if [ -f "$SOL/pidsumkovyi-proekt/final_task_solution.c" ]; then
        tmp="$BUILD/proekt_sol-src"
        rm -rf "$tmp" && cp -r "$P" "$tmp" && cp "$SOL/pidsumkovyi-proekt/final_task_solution.c" "$tmp/final_task.c"
        cmake_build "$tmp" "$BUILD/proekt_sol" -DMAVLINK_DIR="$MAVLINK_DIR"
    fi
fi

PF="$ROOT/proekty/pult-operatora/firmware"
compile_c "$BUILD/pult_logic" -I"$PF/include" "$PF/src/pult_logic.c" "$PF/test_pc/test_pult_logic.c" \
    && step "тест логіки пульта" "$BUILD/pult_logic"
cmake_build "$ROOT/proekty/pult-operatora/pc" "$BUILD/pult" -DMAVLINK_DIR="$MAVLINK_DIR"

echo
echo "Пройдено: $PASSED, помилок: $FAILED"
[ "$FAILED" -eq 0 ]
