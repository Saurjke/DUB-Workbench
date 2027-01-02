# Rust review — DUB Workbench 0.2.2

Основа: собственный проект v0.2.1, [BeautifulRust](https://github.com/morganlinton/BeautifulRust), commit `355776404b0a115df476401f86e3cbe2bc9cd15d`. Применены **rust-review** и **rust-best-practices**. **rust-port** прочитан, но миграция не нужна: приложение уже на Rust. Это прикладной код Tauri, не универсальная библиотека.

Вердикт: прежде всего улучшены жизненный цикл очереди и дочерних процессов; формат IPC, правила сканирования и параметры мультимедийных утилит оставлены совместимыми с v0.2.1. До изменений в отдельной временной копии ядра прошли 8 прежних модульных тестов.

## Must fix — исправлено

1. **Резервирование очереди и освобождение ресурсов** — `src-tauri/src/lib.rs:90`, `src-tauri/src/runner.rs:13`. Правило: BeautifulRust §6, Drop guards; §7, concurrency. Два обработчика раньше управляли busy/cancelled вручную. Теперь reservation живёт ровно столько, сколько блокирующий worker, в том числе при раннем выходе или unwind:
   ```rust
   let guard = state.inner().try_start()?;
   // guard.cancellation() внутри spawn_blocking
   impl Drop for RunGuard {
       fn drop(&mut self) {
           self.0.busy.store(false, Ordering::SeqCst);
       }
   }
   ```
2. **Дублирование FFmpeg → QAAC и закрытие WAV pipe** — `engine.rs:204`, `operations.rs:494`. Правило: ресурсы через ownership и cleanup, §1/§6. Два одинаковых участка заменены одной функцией, оба процесса завершаются при ошибке и отмене; после spawn закрывается родительская копия читающего конца pipe, чтобы раннее завершение consumer не зависало.
   ```rust
   let spawned = qaac.spawn();
   drop(qaac);
   ```
3. **Ожидаемые ошибки без паники** — `engine.rs:86`, `operations.rs:231`, `operations.rs:613`, `model.rs:102`. Правило: C-FAILURE / BeautifulRust §5 — Result/Option вместо unwrap, check-then-unwrap и индексирования HashMap. Отсутствующие части пути возвращают ошибку; результат try_wait подбирается одним pattern match.
   ```rust
   if let Some(status) = statuses.iter().flatten().find(|s| !s.success()) {
       // остановить оставшиеся процессы, вернуть код завершения
   }
   ```

## Should fix — исправлено

4. **Регулярные выражения и предел задержки** — `model.rs:82`, `operations.rs:123`. Правило: BeautifulRust §6/§12, именованные константы и повторное использование. `LazyLock<Regex>` компилирует постоянное выражение один раз; общий `MAX_DELAY_MS` исключает расхождение лимитов. Математика отрицательного delay теперь целочисленная (секунды и три десятичных знака); CLI-строка для допустимого диапазона та же.
5. **Границы модулей и ownership** — `lib.rs`, `model.rs:36`, `operations.rs:450`. Правило: C-STRUCT-PRIVATE и BeautifulRust §3/§4. IPC-обработчики сосредоточены в lib.rs; ядро не импортирует Tauri; вычисление доступности утилит берёт Settings по ссылке без клонирования; Engine — Copy, Log клонирует Arc явно, приватные типы ограничены crate.
6. **Проверяемость CLI и форматирование** — `operations.rs:565`, `Tests/core/core.rs`. Правило: BeautifulRust §11; Google Rust Style Guide. Сборщик NVENC-аргументов выделен из длинной функции; тесты сравнивают полный набор аргументов каждого из четырёх пресетов. Все Rust-файлы отформатированы rustfmt. Добавлены адаптированные lint-настройки BeautifulRust без новых runtime-зависимостей.
   ```rust
   nvenc_args(&mut c, r);
   ```

## Consider — намеренно отложено

- `operations.rs`: длинные validate/scan/execute и большой smoke-тест отмечены pedantic-линтом too_many_lines. Следующим отдельным этапом можно разделить режимы на типизированные доменные модули. Сейчас сохранены существующие dispatch и все строковые поля JSON, чтобы не ломать UI/IPC.
- `lib.rs`: pedantic предлагает брать аргументы по ссылкам; сигнатуры Tauri-команд принимают принадлежащие им десериализованные данные. Оставлены как есть для совместимости; String-ошибки на IPC границе сохранены. Не добавлены библиотечные требования к публичным API, которых у приложения нет.
- Реальные инструменты Windows, особенности eac3to и аппаратный NVENC требуют проверки на компьютере пользователя. Сохранены исключение MKVToolNix exit 1, Windows raw_arg для eac3to, алгоритмы очереди, схему settings.json и правила публикации.
- У сторонних зависимостей не менялись версии. Отдельный аудит CVE и замеры производительности не проводились, поэтому не заявляется ускорение кодирования.

## Что уже хорошо

- Запуск утилит через Command без shell и с отдельными аргументами; сохранены особенности Windows.
- Временные каталоги и hardlink/create_new защищают исходники и запрещают случайную перезапись результата.
- Блокирующие операции выполняются через spawn_blocking; имеется проверка плана перед стартом, поддержка отмены и логов.
- Стабильная сортировка списка задач по входному пути; конфликты имён блокируются.

## Проверки

Rust 1.101.0, Linux, target Windows GNU x64 с настоящим MinGW windres.

| Проверка | Результат |
|---|---|
| rustfmt --check, основная программа и проверки ядра | успешно |
| cargo clippy --locked --all-targets --all-features -- -D warnings (Windows GNU target) | успешно, включая Tauri, Windows-ветки и тестовый код |
| cargo clippy для Tests/core с -D warnings | успешно |
| cargo test для Tests/core | 15 успешно, 3 ignored; один из ignored пройден отдельно с реальным FFmpeg |
| FFmpeg delay smoke (+200 ms, -100 ms) | успешно (1,2 с и 0,9 с, допуск кодека) |
| cargo doc --no-deps для Windows GNU | успешно |
| pedantic (дополнительный аудит) | предупреждения о длине функций и входных Tauri DTO оставлены намеренно |
| Vue/TypeScript production build | успешно |
| Chromium UI smoke с mock IPC | успешно, 9 пунктов меню, подсказки, 6 форматов, ширина 930–2560, сценарии проверки путей |

Две оставшиеся ignored-проверки требуют QAAC/набора Windows-утилит. Full Windows MSVC release EXE и реальный GUI на Windows **не собирались и не запускались в данной среде**. Linux GTK/WebKit отсутствуют; checked Windows GNU Rust code не равнозначен нативному тесту. Для повторной сборки на Windows — build-windows.cmd.

## Линты

Использована прикладная часть BeautifulRust (unwrap_used, clone_on_ref_ptr, redundant_clone, unsafe_op_in_unsafe_fn, cast_possible_truncation, cast_sign_loss и др.). Настройки в Cargo.toml и clippy.toml. Полный pedantic запущен как дополнительный аудит, а не как жёсткий gate. Лицензия BeautifulRust: [THIRD-PARTY-BeautifulRust-LICENSE.txt](../../docs/licenses/THIRD-PARTY-BeautifulRust-LICENSE.txt).
