#!/usr/bin/env bash
# Перевірка всього курсу: приклади, вправи, проєкти; розв'язки і тести.
# Для викладача і для GitHub Actions. Слухачам запускати не обов'язково.
#
#   bash scripts/check_all.sh              # компілятор gcc
#   CC=clang bash scripts/check_all.sh     # компілятор clang
#
# Зовнішні бібліотеки (у репозиторій не комітимо) — скрипт сам клонує їх у папку збірки,
# або візьме готові копії:
#   MAVLINK_DIR=/шлях/до/c_library_v2   UNITY_DIR=/шлях/до/Unity
#
# Прошивки STM32 (PlatformIO) тут НЕ збираються — для них окремий job у .github/workflows/ci.yml.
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

compile() {   # compile <out> <sources...>  (додаткові -I/-D можна передати серед аргументів)
    local out="$1"
    shift
    if "$CC" $CFLAGS "$@" -o "$out" -lm 2> "$out.log"; then
        ok "збирається: ${*#$ROOT/}"
        return 0
    fi
    fail "збирається: $*"
    sed 's/^/        /' "$out.log" | head -20
    return 1
}

run_ok() {   # run_ok <назва> <команда...> — команда має завершитись з кодом 0
    local name="$1"
    shift
    if "$@" > "$BUILD/run.log" 2>&1; then
        ok "$name"
    else
        fail "$name"
        grep -E "FAIL|rror" "$BUILD/run.log" | head -10 | sed 's/^/        /'
    fi
}

cmake_build() {   # cmake_build <src dir> <build dir> [cmake args]
    local src="$1" bld="$2"
    shift 2
    if cmake -S "$src" -B "$bld" -DCMAKE_C_COMPILER="$CC" -DCMAKE_C_FLAGS="-Wall -Wextra -Werror" "$@" > "$bld.log" 2>&1 \
       && cmake --build "$bld" -j 4 >> "$bld.log" 2>&1; then
        ok "cmake: ${src#$ROOT/}"
        return 0
    fi
    fail "cmake: ${src#$ROOT/}"
    tail -20 "$bld.log" | sed 's/^/        /'
    return 1
}

echo "== Компілятор: $CC"

# --- Зовнішні бібліотеки ------------------------------------------------------
if [ -z "${MAVLINK_DIR:-}" ]; then
    MAVLINK_DIR="$BUILD/deps/c_library_v2"
    [ -f "$MAVLINK_DIR/ardupilotmega/mavlink.h" ] || git clone -q --depth 1 https://github.com/mavlink/c_library_v2 "$MAVLINK_DIR"
fi
if [ -z "${UNITY_DIR:-}" ]; then
    UNITY_DIR="$BUILD/deps/Unity"
    [ -f "$UNITY_DIR/src/unity.c" ] || git clone -q --depth 1 --branch v2.6.1 https://github.com/ThrowTheSwitch/Unity "$UNITY_DIR"
fi

echo "== 1. Приклади і вправи"
for f in tema-1-rust/code/lesson*/example.c tema-1-rust/code/lesson*/exercises.c \
         tema-2-algorytmy/code/lesson*/example.c tema-2-algorytmy/code/lesson*/exercises.c \
         tema-3-embedded/code/lesson*/exercises.c \
         tema-4-miltech/code/exercises/lesson*_exercises.c \
         tema-5-merezhi-instrumenty/code/lesson0[1-8]/example.c tema-5-merezhi-instrumenty/code/lesson0[1-8]/exercises.c \
         tema-5-merezhi-instrumenty/code/lesson08/buggy.c; do
    [ -f "$f" ] || continue
    name="$(echo "$f" | tr '/' '_' | sed 's/\.c$//')"
    extra=()
    # тема 1, урок 9: приклад складається з двох файлів (модуль battery)
    if [ "$f" = "tema-1-rust/code/lesson09/example.c" ]; then extra=("$ROOT/tema-1-rust/code/lesson09/battery.c"); fi
    compile "$BUILD/$name" "$ROOT/$f" "${extra[@]}"
done
compile "$BUILD/t3_l14_pc_test" -I"$ROOT/tema-3-embedded/code/lesson14/firmware/include" \
    "$ROOT/tema-3-embedded/code/lesson14/firmware/pc_test/test_telemetry.c" "$ROOT/tema-3-embedded/code/lesson14/firmware/src/telemetry.c"

if [ -d "$SOL" ]; then
    echo "== 2. Розв'язки (мають дати всі [OK])"
    for n in 1 2 3 4 5; do
        for f in "$SOL"/tema-$n/lesson*_exercises.c; do
            [ -f "$f" ] || continue
            out="$BUILD/sol_t${n}_$(basename "$f" .c)"
            if compile "$out" "$f"; then
                run_ok "розв'язок проходить: ${f#$ROOT/}" "$out"
            fi
        done
    done
    L14="$SOL/tema-3/lesson14"
    if compile "$BUILD/sol_t3_l14" -I"$L14/include" "$L14/pc_test/test_telemetry.c" "$L14/src/telemetry.c"; then
        run_ok "розв'язок проходить: тема 3, урок 14 (протокол)" "$BUILD/sol_t3_l14"
    fi
else
    echo "== 2. Розв'язки: папки dlya-vykladacha/rozvyazky немає — пропускаю"
fi

echo "== 3. Проєкти Make / CMake"
# Тема 1, урок 13: заготовка збирається make і cmake; розв'язок — ще й тести зелені
run_ok "make: tema-1-rust/code/lesson13" make -s -C "$ROOT/tema-1-rust/code/lesson13" CC="$CC" BUILD_DIR="$BUILD/t1_l13_make" all
make -s -C "$ROOT/tema-1-rust/code/lesson13" clean > /dev/null 2>&1
cmake_build "$ROOT/tema-1-rust/code/lesson13" "$BUILD/t1_l13"
if [ -d "$SOL/tema-1/lesson13" ] && cmake_build "$SOL/tema-1/lesson13" "$BUILD/t1_l13_sol"; then
    run_ok "ctest: розв'язок теми 1, урок 13" ctest --test-dir "$BUILD/t1_l13_sol" --output-on-failure
fi

# Тема 3, урок 14: приймач телеметрії на ПК
if cmake_build "$ROOT/tema-3-embedded/code/lesson14/pc" "$BUILD/t3_l14_pc"; then
    run_ok "ctest: приймач телеметрії" ctest --test-dir "$BUILD/t3_l14_pc" --output-on-failure
fi

# Тема 4: увесь код на MAVLink C library
if cmake_build "$ROOT/tema-4-miltech/code" "$BUILD/t4" -DMAVLINK_DIR="$MAVLINK_DIR"; then
    ok "тема 4 зібрана (запуск потребує SITL — не перевіряється)"
fi
cmake_build "$ROOT/proekty/realnyi-dron/code" "$BUILD/dron" -DMAVLINK_DIR="$MAVLINK_DIR" \
    && run_ok "ctest: реальний дрон (вартовий)" ctest --test-dir "$BUILD/dron" --output-on-failure

# Тема 5, уроки 9–10: тести на Unity (CMake шукає Unity в third_party/ — збираємо копію)
for n in 09 10; do
    tmp="$BUILD/t5_l$n-src"
    rm -rf "$tmp" && cp -r "$ROOT/tema-5-merezhi-instrumenty/code/lesson$n" "$tmp"
    mkdir -p "$tmp/third_party" && ln -sfn "$UNITY_DIR" "$tmp/third_party/Unity"
    cmake_build "$tmp" "$BUILD/t5_l$n" > /dev/null || fail "cmake: тема 5, урок $n"
done
if [ -d "$SOL/tema-5/lesson09/tests" ]; then
    tmp="$BUILD/t5_l09sol-src"
    rm -rf "$tmp" && cp -r "$ROOT/tema-5-merezhi-instrumenty/code/lesson09" "$tmp" && cp -r "$SOL/tema-5/lesson09/tests/." "$tmp/tests/"
    mkdir -p "$tmp/third_party" && ln -sfn "$UNITY_DIR" "$tmp/third_party/Unity"
    cmake_build "$tmp" "$BUILD/t5_l09sol" && run_ok "ctest: розв'язок теми 5, урок 9 (Unity)" ctest --test-dir "$BUILD/t5_l09sol" --output-on-failure
fi
[ -d "$BUILD/t5_l10" ] && run_ok "ctest: тема 5, урок 10" ctest --test-dir "$BUILD/t5_l10" --output-on-failure

# Підсумковий проєкт
P="$ROOT/proekty/pidsumkovyi-proekt/code"
if cmake_build "$P" "$BUILD/proekt" -DMAVLINK_DIR="$MAVLINK_DIR"; then
    run_ok "тести підсумкового проєкту" bash -c "cd '$P' && '$BUILD/proekt/tests'"
    for map in lesson misto; do
        run_ok "планувальник: карта $map" bash -c "cd '$BUILD' && '$BUILD/proekt/plan' '$P/maps/$map.txt'"
    done
    if [ -f "$SOL/pidsumkovyi-proekt/final_task_solution.c" ]; then
        tmp="$BUILD/proekt_sol-src"
        rm -rf "$tmp" && cp -r "$P" "$tmp" && cp "$SOL/pidsumkovyi-proekt/final_task_solution.c" "$tmp/final_task.c"
        cmake_build "$tmp" "$BUILD/proekt_sol" -DMAVLINK_DIR="$MAVLINK_DIR" > /dev/null \
            && ok "розв'язок підсумкового проєкту збирається"
    fi
fi

# Пульт оператора: логіка прошивки на ПК + міст
PF="$ROOT/proekty/pult-operatora/firmware"
if compile "$BUILD/pult_logic" -I"$PF/include" "$PF/src/pult_logic.c" "$PF/test_pc/test_pult_logic.c"; then
    run_ok "тест логіки пульта" "$BUILD/pult_logic"
fi
cmake_build "$ROOT/proekty/pult-operatora/pc" "$BUILD/pult" -DMAVLINK_DIR="$MAVLINK_DIR"

echo
echo "Пройдено: $PASSED, помилок: $FAILED"
[ "$FAILED" -eq 0 ]
