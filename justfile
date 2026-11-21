# Список доступных команд по умолчанию
default:
    @just --list

# === Генерация и сборка Rust ===

# Сгенерировать Kotlin-типы данных
codegen:
    cd Android && cargo run --package shared --bin codegen --features codegen,facet_typegen -- --language kotlin --output-dir generated

# Собрать нативную библиотеку через boltffi (с поддержкой 16 KB страниц)
pack-android:
    cd shared && boltffi pack android

# Полный цикл обновления Rust-слоя (генерация типов + сборка .so)
build-rust: codegen pack-android

# === Сборка и запуск Android ===

# Собрать APK
build-android: build-rust
    cd Android && ./gradlew assembleDebug

# Установить приложение на подключенное устройство
install: build-android
    cd Android && ./gradlew installDebug

# Запустить приложение на устройстве
start:
    adb shell am start -n com.crux.examples.counter/.MainActivity

# Полный цикл: собрать всё, установить и запустить одной командой
run: install start

# Остановить запущенное приложение
stop:
    adb shell am force-stop com.crux.examples.counter

# Смотреть логи приложения
logs:
    adb logcat -s "MainActivity" "Crux" "AndroidRuntime"

# === Очистка проекта ===

# Очистить кэш Rust и Gradle
clean:
    cd shared && cargo clean
    cd Android && ./gradlew clean
    rm -rf Android/generated/jniLibs

# Запустить десктопное приложение
run-desktop:
    cargo run -p desktop

# Git commit with message
# commit message="message":
    # cd ~/code/rust/work-less
    # git add .
    # git commit -m "{{message}}"
    # git push
    # jj commit -m "{{message}}"
    
# Share file names and file content for agents
share path:
    #!/usr/bin/env fish
    set base "{{invocation_directory()}}"
    set target "$base/{{path}}"

    # ---- лимиты ----
    set max_file_size  300000     # 300 KB на файл
    set max_total_size 1000000    # 1 MB на весь вывод
    set max_lines      5000        # строк на файл

    set tmp (mktemp)

    function cleanup --on-event fish_exit
        rm -f "$tmp"
    end

    if not test -e "$target"
        echo "[ERROR] '$target' does not exist" >&2
        exit 1
    end

    # ---- собираем список файлов ----
    set files
    if test -f "$target"
        set files "$target"
    else if test -d "$target"
        set repo (git -C "$base" rev-parse --show-toplevel 2>/dev/null)
        if test -n "$repo"
            set target_rel (realpath --relative-to="$repo" "$target")
            echo "[DEBUG] git repo: $repo, pathspec: $target_rel" >&2
            for f in (git -C "$repo" ls-files --cached --others --exclude-standard -- "$target_rel" | sort)
                set -a files "$repo/$f"
            end
        else
            echo "[DEBUG] not a git repo, falling back to find" >&2
            set files (find "$target" -type f | sort)
        end
    end

    set total 0
    set count 0
    set skipped_binary 0
    set skipped_large 0

    for file in $files
        test -f "$file"; or continue

        set relative (string replace "$base/" '' "$file")
        set size (wc -c < "$file")

        if test $size -gt 0
            if file --mime "$file" 2>/dev/null | string match -q '*charset=binary*'
                set skipped_binary (math $skipped_binary + 1)
                echo "[SKIP binary] $relative" >&2
                continue
            end
        end

        if test $size -gt $max_file_size
            set skipped_large (math $skipped_large + 1)
            echo "[SKIP large: $size B] $relative" >&2
            continue
        end

        if test (math $total + $size) -gt $max_total_size
            echo "[STOP] total limit $max_total_size reached" >&2
            break
        end

        set count (math $count + 1)
        set total (math $total + $size)
        echo "[$count] $relative ($size B)" >&2

        echo "===== FILE: $relative =====" >> "$tmp"

        set lines (wc -l < "$file")
        if test $lines -gt $max_lines
            head -n $max_lines "$file" >> "$tmp"
            echo "" >> "$tmp"
            echo "[TRUNCATED: $lines lines total, showing first $max_lines]" >> "$tmp"
        else
            cat "$file" >> "$tmp"
        end

        echo "" >> "$tmp"
        echo "===== END FILE =====" >> "$tmp"
        echo "" >> "$tmp"
    end

    if not test -s "$tmp"
        echo "[ERROR] nothing to share (all files filtered out?)" >&2
        exit 1
    end

    set final_size (wc -c < "$tmp")
    echo "[DEBUG] $count files, $final_size bytes (skipped: $skipped_binary binary, $skipped_large large)" >&2

    if not command -q wl-copy
        echo "[ERROR] wl-copy not found in PATH" >&2
        exit 1
    end

    wl-copy < "$tmp"
    or begin
        echo "[ERROR] wl-copy failed" >&2
        exit 1
    end

    echo "[DEBUG] copied to clipboard" >&2
