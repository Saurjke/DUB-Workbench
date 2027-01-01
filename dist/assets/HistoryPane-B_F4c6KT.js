import{c as b,d as w,e as d,f as c,g as o,j as g,u as t,k as h,t as i,h as a,F as m,s as A,n as M,an as F,i as y,D as V,at as k,_ as T}from"./index-CL0LPpXO.js";/**
 * @license lucide-vue-next v0.468.0 - ISC
 *
 * This source code is licensed under the ISC license.
 * See the LICENSE file in the root directory of this source tree.
 */const D=b("HistoryIcon",[["path",{d:"M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8",key:"1357e3"}],["path",{d:"M3 3v5h5",key:"1xhq8a"}],["path",{d:"M12 7v5l4 2",key:"1fdv2h"}]]),x={"0.3.75":["FPS Audio: bitrate control",["Preserve each source bitrate by default, select encoder defaults or set a target bitrate manually.","AC3 speed changes no longer silently increase bitrate in source mode.","The same bitrate modes are available in the exported BAT; lossless formats do not use bitrate controls.","Aligned FPS form controls; _fps results are saved one folder level above the source without overwriting existing files."]],"0.3.74":["Consistent queue and form spacing",["No notification for empty Audio Sync queues; counters and analysis method below headings, consistent spacing across sync forms and track flags.","Rescan the batch delay folder without reselecting it; sources with -new suffixes in delay folders are included, and existing parent outputs are protected.","Consistent Sync control sizes and source positioning; updated eac3to forum link.","Correct Cyrillic tool logs and collapse or expand execution logs without interrupting processing.","Verify FPS changes with distributed spectral measurements, including 24 to 23.976, and show the delay after speed correction.","Show offset and tempo models, plus local discrepancies on a separate chart scale.","Instant hover details on the local discrepancy chart; zero delays are omitted from the folder creation list.","Consistent source/output tooltips, engine badges and right-aligned engine/status columns in processing queues."]],"0.3.73":["Processing start sound",["A short start cue for operations still running after three seconds; fast operations retain only the completion cue."]],"0.3.72":["MKV Merge: output folder selection",["Select the output folder with the picker or drop it onto the Mux tab."]],"0.3.71":["Audio Sync: drag and drop zones",["Explicit left reference and right comparison drop zones with cursor highlighting, independent of input focus."]],"0.3.70":["Sync source selection",["Batch modes in Audio Sync, Subtitle Sync and Chapter Sync use the folder picker only; single mode retains the file picker."]],"0.3.69":["Audio Sync: large delays and controls",["Spectral analysis searches around an established offset and uses actual audio durations. Small local discrepancies show an approximate correction without automatic application. Rearranged controls, hover hints and instant navigation."]],"0.3.68":["Audio Sync: ambiguous match verification",["Distant matches are verified using neighbouring windows; unconfirmed peaks are not counted as real shifts. Spectral analysis retries inconclusive windows. Results are cached only for the current session."]],"0.3.67":["Audio Sync: dominant offset and local shifts",["Show the dominant offset for strongly clustered but nonconstant delays, without automatic transfer. Equal toolbar button heights and more compact method controls."]],"0.3.66":["Audio Sync: spectral confirmation and method controls",["Unconfirmed selection toggles both ways. Inline analysis method buttons. Spectral constant offset is confirmed from consistent shared-timeline measurements despite small differences in total duration; spectral results are cached only for the current session."]],"0.3.65":["Audio Sync: spectral analysis",["Automatic fallback only for unconfirmed standard results. Independent standard and spectral methods, select unconfirmed rows, report method and session-only caching. Spectral constant offset search within ±2 seconds."]],"0.3.64":["Consistent tab icons",["Every tab icon inherits its button label color, including MKV Merge settings and attachments. Action icon colors remain unchanged."]],"0.3.63":["Audio codecs, containers and custom presets",["Separate codec, encoder and output selection; LC-AAC, HE-AAC, ALAC, AC3 and stream copy. QAAC ADTS/CAF and manual parameters, custom audio presets, updated contextual guidance and BAT scripts. CAF decoding compatibility warning."]],"0.3.62":["Navigation, tabs and audio encoding guidance",["Editing sidebar group; Tools moved below correction; Remove audio moved to Audio tracks. Consistent 42 px icon tabs and descriptions of all audio containers, codecs and quality modes."]],"0.3.61":["Delay queue and Audio Sync transfer",["Compact build-queue icon, wider filename column, symmetric action spacing and structured path tooltips. New Audio Sync transfers replace the delay list and reset old folder queue selections."]],"0.3.60":["Preview files before configuring operations",["All shared queue tools discover files independently from operation validation. Missing or invalid settings show neutral guidance and disable Start without hiding files. Strict execution validation remains."]],"0.3.59":["Preserve metadata batch status",["Rename and Default keep completed items when mappings change or the same source is refreshed. Select all excludes completed files; subsequent runs retain previous results. Clear queue or select another source to start over."]],"0.3.58":["Inspect tracks before entering mappings",["Rename and Default preview the file queue even with empty or incomplete parameters. Neutral guidance and disabled Start until valid; editing mappings keeps the queue and selection. Centered track IDs."]],"0.3.57":["Consistent track IDs",["Track dialog shows only mkvmerge ID. Rename and default flags accept the same ID starting at zero; both direct and copy modes resolve the real Matroska track number and verify the result. Presets must be checked against each file."]],"0.3.56":["Faster MKV refresh and direct track editing",["Session identification cache with file fingerprint checks; refresh preserves matching lists and removes missing video.","Deleting external files shifts following entries and their overrides.","Direct rename and default flag editing with post-write verification; optional safe copy. Unified queue controls, track dialogs and completion chime."]],"0.3.55":["Dolby audio control",["Separate metadata preservation, decode attenuation and dynamic range compression.","FFmpeg detects actual codecs with FFprobe; fresh AC3 output uses neutral DialNorm.","Settings retained; stream copying and Audio Sync unchanged. Standalone BAT recipes updated."]],"0.3.54":["Modern standalone BAT exports",["44 originals retained separately; 18 standalone scripts replace duplicate recipes.","No overwriting existing results, safer metadata copies, tool checks and correct FFmpeg remux and CRC commands.","Rust processing is unchanged; BAT packet mode has documented limits."]],"0.3.53":["Navigation polish and original BAT files",["Brand stays neutral on Home and shares the navigation hover style.","Save confirmation appears only as a toast; page blocks fade in from top to bottom without blocking interaction.","Original BAT files can be selected by operation and format and are saved byte-for-byte; the processing engine is unchanged."]],"0.3.52":["Navigation and heading alignment",["Section heading icons follow the current accent color.","Symmetric sidebar insets and topbar divider flush with the sidebar, including when scrolling."]],"0.3.51":["Setup wizard polish",["Connected numbered steps, shared dropdowns and sliders, fixed-size theme thumbnails.","Live appearance preview without saving; cancellation restores the previous appearance.","Centered completion screen with animated SVG and MIT license documentation."]],"0.3.50":["Tool availability and smooth navigation",["Home and operation warnings identify missing executables and link to Settings.","Unavailable jobs cannot run; available alternatives and tool-independent operations remain usable.","Lazy-loaded history and sync sections, smooth page entry and cached navigation without blocking clicks."]],"0.3.49":["First-run setup wizard",["Animated welcome, tool paths, interface and audio preferences, plus review. Reopen from the header.","Settings remain in a draft until Finish; cancelling preserves existing settings.","Full-width sidebar brand and consistent accent-colored active navigation."]],"0.3.48":["Mux controls and notifications",["Matching start, pause and stop states in both queue toolbars.","Icon-only queue creation and clearing, with pause and stop in the header. Removed queue reordering and deletion controls.","Application-wide action and completion notifications; mux controls unlock after processing."]],"0.3.47":["Visible sync output files",["Remove hidden and temporary Windows attributes from Chapter Sync and Subtitle Sync results while preserving no-overwrite protection.","Fix Chapter Sync compatibility with quick-xml 0.42 text tag names."]],"0.3.46":["Chapter Sync",["Simple and batch timing shifts for Matroska XML chapters, manual offsets and Audio Sync episode matching.","Shift all start and end timestamps, including nested chapters; clamp negative timestamps to zero and preserve XML metadata. Save safe -new copies one folder above the source.","Windows build script reads the release version from Tauri configuration."]],"0.3.45":["MKV Merge optimization",["Queue preview no longer invokes mkvmerge; each selected job is validated just before processing.","Separate external audio/subtitle counts and settings, consistent count buttons and selection outline.","Start in queue header, preparation and Windows taskbar activity indicators; settings unlock after completion."]],"0.3.44":["Subtitle output and spacing",["Added spacing between Audio Sync transfer buttons in both modes.","Subtitle outputs are saved one folder above the source folder with the -new suffix and without overwriting.","Improved episode and remove-button spacing; source and result paths have separate tooltip headings."]],"0.3.43":["Audio Sync cache",["Repeat analysis reuses verified reports within the current session. Changed input files or restarting the app require fresh analysis."]],"0.3.42":["Subtitle Sync queue",["Unified queue header and spacing in both modes with Batch Delay.","Removed the Audio Sync data column; matched audio is shown with subtitles. Status indicates processing only, with a dash before processing."]],"0.3.41":["Correction section",["Subtitle Sync now has its own Correction sidebar group.","Verified uniform positive and negative timing shifts across all ASS and SRT cues."]],"0.3.40":["Subtitle Sync",["Simple and batch timing shifts for ASS, SSA and SRT.","Import Audio Sync delays by episode, review preliminary values and save non-overwriting -new copies."]],"0.3.39":["Independent dialog folders",["Remember separate folders per tool and dialog purpose, with a home-directory fallback.","Show batch scan warnings in an expanded yellow notice with comma-separated folder names."]],"0.3.38":["MP3 batch delay and start controls",["Negative MP3 shifts fall back to FFmpeg stream copy when frame trimming cannot find a suitable boundary.","Start and stop in the queue header, square clear button and right chevrons for start actions."]],"0.3.37":["History and delay transfer",["Corrected duplicate changelog labels and added a pulsing current-release marker.","Transfer every Audio Sync row, including preliminary estimates and dashes; deduplicate only when creating folders.","Aligned engine and status text in processing queues."]],"0.3.36":["Rust build fix",["Restored the original versions of the futures dependencies and pkg-config in Cargo.lock."]],"0.3.35":["Pointer-following tooltips",["Shared cursor positioning and viewport bounds for tooltips, including Audio Sync charts."]],"0.3.34":["Checkbox help",["Contextual checkbox tooltips in Russian and English."]],"0.3.33":["Contextual notices",["Full-width insert/cut guidance and consistent contextual notices in simple and batch Audio Sync."]],"0.3.32":["Audio Sync folders and form consistency",["Separate persistent reference and comparison directories in both modes.","Shared contextual notices and disabled fields, full-width filename help and corrected settings divider."]],"0.3.31":["Delay processing modes and interface",["Separate no-re-encoding and re-encoding methods with incompatible files blocked.","MP3 frame shifting, with bit-reservoir boundary checks.","MKV title and video layout, checkbox spacing, removed track presets.","Delay editor focus and spacing; Default flags reset; larger deviation map and simplified transfer."]],"0.3.30":["Batch delay, Audio Sync and MKV Merge",["Transfer every comparison row, rebuild and clear folder queue, numbered editor and unique folder count.","Common delay recommendation and a measured deviation map for simple comparison.","AAC/MKA/OGG/Opus routing, QAAC and AC3 conversion, frame-aligned ADTS AAC-LC packet mode.","MKV job statistics, CRC behavior, track presets, video and MKV titles, safe filename templates, audio guard.","Video preset actions and timed success feedback."]],"0.3.29":["Analysis cancellation and keyboard controls",["Audio Sync discards late results after cancellation. Batch comparison preserves filenames and localizes copied delay values.","Video details receive focus in both languages and empty dropdowns handle arrow keys."]],"0.3.28":["Russian and English interface, video encoding",["Persistent RU/EN language selection in General settings.","Test custom presets before saving; CPU x264/x265 and Vulkan Video support where available.","Consistent help spacing, QAAC layout, disabled MKV labels, compact Audio Sync controls and rename reset."]],"0.3.27":["Modern eac3to and QAAC compatibility",["True-peak normalization and loudness measurement for eac3to 4.05+.","Separate Dolby DRC and DialNorm decoding options (4.01+), disabled by default.","Version checks and an updated QAAC streaming example."]],"0.3.26":["Dropdowns and batch Delay export",["Dropdowns adapt to available space. Batch queue actions fit the normal window width.","Copy Delay includes every row, and confirmed delays can be sent to the folder creation list."]],"0.3.25":["Settings and repository link",["Switches no longer select the surrounding row; keyboard focus remains accessible.","Consistent switch descriptions and a working GitHub link."]],"0.3.24":["Batch Audio Sync controls",["Queue actions and total progress moved to the header; compact matching and analysis controls."]],"0.3.23":["Audio Sync matching modeled on MKV Merge",["Independent reference and comparison columns with reordering and deletion.","Automatic episode matching preserves empty slots; compact mode controls."]],"0.3.22":["Settings switches",["A shared accessible switch for expert mode, DialNorm and normalization."]],"0.3.21":["Batch Audio Sync detailed reports",["Open complete reports with charts, measurements and correction commands in a scrollable dialog."]],"0.3.20":["Batch Audio Sync and video loading",["Automatic and manual pairing, analysis queue with progress, status, delay and correlation.","Per-video track loading in MKV Merge; improved settings and fixed sidebar width."]],"0.3.19":["Sidebar and update history",["Consistent version navigation, divider spacing and meaningful release headings."]],"0.3.18":["Audio Sync stereo features and waveform",["Stereo difference and independent waveform verification improve matching across dubbed releases.","Unresolved contradictions remain preliminary rather than producing an unsafe automatic correction."]],"0.3.17":["Audio Sync and update history",["Independent outlier checks, chart markers and preliminary delay when evidence is insufficient.","Unified headers and release history accessible from the sidebar."]],"0.3.16":["Audio Sync measurement consistency",["Separate constant and drift models, coverage checks and refined point agreement.","Distinct outcomes for insufficient data, editing differences and small drift."]],"0.3.15":["Audio Sync speed detection",["Nonstandard tempo detection, up to 13–15 control points, linearity checks and protection against editing jumps."]],"0.3.14":["Audio Sync chart and editable video presets",["Independent source folders, interactive chart, explanations and compact options.","Editable encoder parameters, preset testing and unsaved-change protection."]],"0.3.13":["Transfer delay to the working list",["Compact delay transfer control next to correction command copying."]],"0.3.12":["Rust build dependency fixes",["Corrected unavailable Cargo lockfile versions; no feature changes."]],"0.3.11":["Interactive chart and Audio Sync precision",["Interactive chart, multi-window precision estimates, correction commands and delay transfer."]],"0.3.10":["Audio Sync and window geometry",["Two-source analysis, signed delay, speed estimates and correction commands.","Remember window size, position and maximized state."]],"0.3.9":["Instant navigation without losing clicks",["Synchronous tab selection, independent content animation and removal of artificial queue delays."]],"0.3.8":["Stable transitions and consistent layout",["Motion preferences, consistent gaps and modal geometry, interruption-safe navigation."]],"0.3.7":["Smooth tabs, advanced attachments and lighter startup",["Independent per-video and shared attachments, lazy-loaded modules and lightweight queue data."]],"0.3.6":["Light theme, advanced attachments and audio settings",["Consistent action buttons, usage instructions, delay modes, expert attachments, FPS and audio preferences."]],"0.3.5":["Animations, custom presets and FFmpeg modes",["Custom video presets, more audio encoding modes and calmer transitions."]],"0.3.4":["Unified scrolling, settings and NVENC testing",["Unified scrolling, video information and encoder preset testing."]],"0.3.3":["Animations, preferences, attachments and queue locking",["Improved settings, attachment controls and safe queue locking."]],"0.3.2":["MKV Merge matching, queue and expert mode",["File matching, individual queue settings and advanced MKV options."]],"0.3.1":["MKV Merge interface and profiles",["Matching columns, profiles, preferred languages, format filtering and compact merge queue."]],"0.3.0":["MKV Merge, themes and BAT export",["Matroska merging, eight color themes, reference BAT exports and audio removal."]],"0.2.4":["Home page and consistent interface",["Home shortcuts, tool documentation, shared dropdowns and uniform form geometry."]],"0.2.3":["Automatic queues and independent operations",["Auto-scan, drag and drop, independent operation state and queue exclusion."]],"0.2.2":["Rust audit",["Safer queue and cancellation handling, FFmpeg-to-QAAC piping and reduced redundant work."]],"0.2.1":["Interface and path verification",["Windows icon, tool path feedback, contextual help and local Windows build script."]],"0.2.0":["Media processing tools",["Audio and video encoding, FPS conversion, metadata, track names, flags, imports and batch delay operations."]],"0.1.0":["Initial prototype",["Initial DUB Workbench workflow."]]},I=`## 0.3.75 - FPS Audio: управление битрейтом\r
- [Улучшение] Режимы битрейта: как в оригинале (по умолчанию), автоматический, вручную. Исходный битрейт определяется для каждого файла; при невозможности сохранить его выводится предупреждение.\r
- [Исправление] При перетяжке AC3 исходный битрейт больше не повышается автоматически, если выбран режим «Как в оригинале».\r
- [Улучшение] Выбор битрейта доступен в FPS Audio и экспортируемом BAT; для форматов без потерь параметр не применяется.\r
- [Улучшение] Ровная сетка настроек FPS Audio; результаты с суффиксом _fps сохраняются на уровень выше исходной папки, без перезаписи файлов.\r
\r
## 0.3.74 - Единообразие интерфейса и очередей\r
- [Исправление] Audio Sync не уведомляет о формировании пустой очереди проверки.\r
- [Интерфейс] Счётчики очередей и метод анализа вынесены под заголовки; выровнены отступы панели проверки Audio Sync, полей Subtitle Sync и Chapter Sync, редактора флагов звуковых дорожек.\r
- [Интерфейс] Добавлена повторная проверка рабочей папки пакетной задержки без повторного выбора источника.\r
- [Исправление] Файлы с суффиксом -new в папках задержек обрабатываются как любые другие источники; результаты в родительской папке защищены от перезаписи.\r
- [Интерфейс] Унифицированы заголовки очередей, размеры кнопок и расположение полей Sync; обновлена ссылка на форум eac3to.\r
- [Исправление] Кириллица в журнале внешних утилит сохраняется при выводе в UTF-8 и системных кодировках Windows.\r
- [Интерфейс] Журнал выполнения можно свернуть и развернуть без потери сообщений и хода обработки.\r
- [Улучшение] Audio Sync распознаёт изменение скорости, в том числе 24 → 23.976, по согласованному дрейфу и дополнительным спектральным замерам. Указывается задержка после изменения скорости; постоянная задержка и монтажные различия не смешиваются с изменением FPS.\r
- [Интерфейс] На графике Audio Sync отображаются модели постоянного сдвига и изменения скорости, а локальные расхождения вынесены на отдельную шкалу. Исходные замеры и подозрительные точки сохранены.\r
- [Интерфейс] Мгновенные подсказки на графике локальных отклонений; при передаче в список создания папок нулевые задержки пропускаются.\r
- [Интерфейс] В очередях инструментов, включая FPS аудио, пути источника и результата отображаются в единой структурированной подсказке; движок выделен подложкой, столбцы движка и статуса закреплены справа.\r
\r
## 0.3.73 - Звуковой сигнал начала обработки\r
- [Интерфейс] Короткий сигнал старта длительных операций во всех разделах. Если обработка завершается в течение 3 секунд, звучит только существующее уведомление о завершении.\r
\r
## 0.3.72 - MKV Merge: выбор папки результата\r
- [Интерфейс] В разделе «Объединение» папку результата можно выбрать кнопкой или перетащить в окно.\r
\r
## 0.3.71 - Audio Sync: зоны перетаскивания\r
- [Интерфейс] При перетаскивании в Audio Sync окно разделено на две зоны: оригинал слева, сравниваемая дорожка справа. Активная зона подсвечивается, выбор не зависит от фокуса поля.\r
\r
## 0.3.70 - Выбор источников в Sync\r
- [Интерфейс] В пакетных режимах Audio Sync, Subtitle Sync и Chapter Sync оставлен выбор папки; выбор отдельного файла доступен в простом режиме.\r
\r
## 0.3.69 — Audio Sync: большие задержки и удобное управление\r
- [Улучшение] Спектральный анализ учитывает найденный общий сдвиг, включая задержки более двух секунд, и реальную длительность аудиодорожек.\r
- [Улучшение] Небольшие локальные расхождения получают ориентировочную задержку без автоматического применения; подсказка графика показывает остаточную коррекцию после общего сдвига.\r
- [Интерфейс] Переставлены кнопки управления и выбор метода; пояснения доступны при наведении.\r
- [Интерфейс] Разделы и вкладки открываются без анимации появления.\r
\r
## 0.3.68 — Audio Sync: проверка сомнительных совпадений\r
- [Улучшение] Далёкие совпадения дополнительно проверяются по соседним участкам. Неподтверждённые выбросы не считаются реальным сдвигом.\r
- [Улучшение] Спектральный анализ повторяет замер в соседних окнах, если исходный участок не дал надёжного результата.\r
- [Улучшение] Результаты анализа сохраняются только до закрытия программы. После перезапуска файлы анализируются заново.\r
\r
## 0.3.67 — Audio Sync: основной сдвиг и локальные расхождения\r
- [Улучшение] При непостоянном сдвиге отображается медиана доминирующей согласованной группы (не менее 80% принятых замеров, достаточный охват). Значение диагностическое: не передаётся автоматически в список задержек, Subtitle Sync или Chapter Sync.\r
- [Интерфейс] Одинаковая высота кнопок очереди, уменьшен вертикальный промежуток, удалён разделитель рядом с переключателем метода.\r
\r
## 0.3.66 — Audio Sync: подтверждение спектральной задержки\r
- [Исправление] Убрано ограничение разницы полной длительности в 2 с. При ≥95% общей длительности и согласованных независимых замерах задержка подтверждается; неперекрывающийся конец требует отдельной проверки.\r
- [Улучшение] Кэш спектральных замеров используется только в текущей сессии. После перезапуска выполняется новый анализ.\r
- [Интерфейс] Три компактных переключателя метода в обоих режимах, подсказка через разделитель. Кнопка выбора сомнительных меняется на снятие сомнительных.\r
\r
## 0.3.65 — Audio Sync: спектральный анализ\r
- Автоматический режим сохраняет подтверждённый стандартный результат; только предварительные, переменные и неподтверждённые результаты проверяются дополнительно.\r
- Стандартный и спектральный режимы можно запускать независимо. В пакетной очереди доступен выбор сомнительных строк; остальные результаты сохраняются.\r
- Спектральный анализ FFT: изменения частотных полос в стереоразности L−R и резервный анализ общего сигнала; до 17 окон, поиск постоянного сдвига ±2 с. При недостаточном согласии задержка не подтверждается.\r
- Раздельный кэш методов в рамках текущей сессии. В результате отображается использованный метод; корреляции двух методов напрямую не сравниваются.\r
\r
## 0.3.64 - Единый цвет иконок вкладок\r
- Иконки всех вкладок, включая настройки и вложения MKV Merge, наследуют цвет текста кнопки. Неактивные нейтральные, активные сохраняют контрастный цвет выбранной вкладки. Цвета рабочих кнопок не изменены.\r
\r
## 0.3.63 — кодеки, контейнеры и пользовательские аудиопресеты\r
- Независимый выбор кодека LC-AAC, HE-AAC, ALAC, AC3 или Copy, совместимого кодировщика и выходного формата; параметры обновляются динамически.\r
- QAAC: AAC LC/HE в M4A, ADTS AAC или CAF; ALAC в M4A или CAF. FFmpeg AAC в ADTS/M4A, AC3 в AC3. Copy сохраняет прежний MKV/MKA/MP4 и добавляет AAC/M4A без перекодирования первой совместимой дорожки.\r
- Ручные параметры: битрейт, качество, частота дискретизации, качество QAAC; режимы ABR/CBR QAAC. HE-AAC не предлагает TVBR и прежние Smart-профили LC.\r
- Пользовательские пресеты с проверкой допустимых аргументов Rust и локальным сохранением. Обновлены информеры, самостоятельные BAT и переводы.\r
- CAF: обнаружено усечение хвоста при декодировании ALAC установленным FFmpeg; QAAC декодирует полностью. Для Audio Sync и сборки рекомендуется M4A; CAF не добавлен как входной формат.\r
\r
## 0.3.62 — навигация, вкладки и пояснения кодирования аудио\r
- Сайдбар: новый раздел «РЕДАКТИРОВАНИЕ» включает метаданные, звуковые дорожки и кодирование аудио/видео. Инструменты перенесены ниже исправления.\r
- Удаление аудио перенесено в последнюю вкладку звуковых дорожек. Вкладки операций с тематическими иконками и общей высотой 42 px.\r
- Кодирование аудио: информер второго стиля для всех шести форматов, включая различия контейнеров и кодеков, назначение и фактические параметры всех режимов QAAC, AAC и AC3. Алгоритмы кодирования не изменены.\r
\r
## 0.3.61 — очередь задержек и передача результатов Audio Sync\r
- Создание папок: квадратная кнопка формирования очереди с подсказкой, одинаковая по размеру с очисткой.\r
- Пакетная задержка: имя файла занимает свободную ширину; задержка, движок и статус сдвинуты вправо; симметричные крайние ячейки. Убрана дублирующая строка с именем папки задержки.\r
- Поповеры файлов: в пакетной задержке исходный/результат, в Audio Sync оригинал/сравниваемая дорожка — отдельные подписанные блоки.\r
- Новая передача из Audio Sync полностью заменяет список задержек, сохраняет порядок и прочерки и сбрасывает исключения и выбор старой очереди папок. Ручное редактирование и обычная навигация не очищают данные; выбранный путь сохраняется.\r
\r
## 0.3.60 — просмотр файлов независимо от параметров операции\r
- Все инструменты с общей очередью сначала находят файлы, затем отдельно проверяют параметры. Пустые или незавершённые настройки не скрывают файлы; нейтральная подсказка и статус ожидания, запуск доступен только после проверки. Реальные ошибки источника остаются ошибками.\r
- Порядок дорожек, теги, внешнее аудио, FPS, ручная задержка, вставка/вырезка, кодирование и список папок используют единый механизм. Для списка папок видны корректные значения даже при незавершённой строке; создание заблокировано до исправления.\r
- Subtitle Sync и Chapter Sync показывают нейтральную подсказку для файлов без задержки.\r
- Переименование и Default сохраняют ранее выполненные задания и выбор, как в 0.3.59. Проверки перед выполнением не отключены.\r
\r
## 0.3.59 — сохранение состояния пакетной очереди метаданных\r
- Переименование и Default сохраняют ранее завершённые задания, ручной выбор и исключения при изменении ID и при обновлении того же источника. Следующий запуск не сбрасывает статусы других файлов; «Выделить все» исключает уже готовые. Уведомление подсчитывает только задания текущего запуска. Очистка очереди или другой источник начинают новую очередь.\r
\r
## 0.3.58 — предварительный просмотр дорожек без параметров\r
- Переименование и Default формируют очередь и позволяют просмотреть ID даже при пустом или незавершённом вводе. Нейтральная подсказка, запуск заблокирован до корректного ввода; изменение ID не сбрасывает очередь и выбор файлов. Проверка обязательных параметров перед реальным запуском сохранена.\r
- ID в заголовке и строках модального окна выровнены по центру.\r
\r
## 0.3.57 — единые ID дорожек\r
- В модальном окне только ID из mkvmerge. Переименование и Default принимают тот же ID (с 0) в обоих режимах, включая автономные BAT. Backend определяет фактический номер Matroska по ID и проверяет тип аудио, повторы и наличие перед записью. Пресеты необходимо сверять с конкретным составом дорожек.\r
\r
## 0.3.56 - Обновление MKV Merge и быстрое редактирование дорожек\r
- [Производительность] Кэш идентификации MKVToolNix в рамках сеанса (до 512 записей): путь, размер, время изменения/создания, контрольные SHA-256 выборки начала, середины и конца файла и утилиты. Изменённые и новые файлы идентифицируются повторно. При обновлении списка сохраняются внешние группы, ручной порядок оставшихся видео и индивидуальные параметры неизменённых дорожек.\r
- [Исправление] Удаление внешнего файла сдвигает следующие соответствия и их индивидуальные параметры. Хвостовые пустые строки удаляются; намеренные пропуски внутри списка сохраняются.\r
- [Исправление] Переименование перенесено во второй таб «Метаданные». Переименование и default-флаги по умолчанию редактируют исходный MKV через mkvpropedit без создания многогигабайтной копии. Можно выключить прямое редактирование. Проверяются номера дорожек и результат записи через mkvmerge; вывод ошибки mkvpropedit в журнал и статус; остановка между файлами. Автономные BAT предлагают direct/copy, по умолчанию copy.\r
- [Интерфейс] Счётчики аудио/субтитров с тематическими иконками, модальные окна дорожек, симметричные поля таблиц, дублирующие кнопки запуска и остановки. Неактивный запуск нейтральный, обработка сохраняет акцент. Счётчик уведомления в строку; короткий звуковой сигнал при завершении обработки, отдельный низкий сигнал при ошибке/остановке.\r
- [Проверки] Production Vue/TypeScript, тест удаления RECAP и хвостов, уведомления и Web Audio с mock, i18n, доступность инструментов, 18 экспортов BAT/44 оригинала, реальные FFmpeg тесты DialNorm. Rust/Cargo, Windows, MKVToolNix и PowerShell здесь недоступны; добавлены Rust-тесты и отдельный интеграционный тест с реальными утилитами. Визуальный Chromium-тест не выполнен из-за отсутствия исполняемого Chromium.\r
\r
## 0.3.55 - DialNorm и динамика Dolby\r
- [Улучшение] Разделены сохранение метаданных DialNorm и применение ослабления к декодированному сигналу; существующие настройки и значения по умолчанию сохранены.\r
- [Исправление] FFmpeg и вход QAAC: параметры DRC и DialNorm применяются только к реальным AC3/E-AC3 потокам по данным FFprobe. Новые AC3-файлы кодируются с нейтральным DialNorm −31 dB. TrueHD с применением DialNorm требует eac3to; не игнорируется молча.\r
- [Улучшение] eac3to использует определённый FFprobe кодек, когда доступна однозначная идентификация; иначе расширение. Версионные проверки сохранены. Автономные BAT получили отдельный выбор Dolby-параметров; исходные 44 BAT не изменены.\r
- [Важно] Audio Sync, MKV Merge, простое копирование потоков и исходные файлы не изменяются. Нейтральная метка не гарантирует одинаковую громкость разных озвучек.\r
- [Проверки] Production Vue/TypeScript, инвентарь и экспорт BAT, локальный FFmpeg CLI с синтетическими AC3/E-AC3: измеренное ослабление −4.014 dB для DialNorm −27, нейтральный новый AC3, неизменный соседний поток и побайтовое копирование. Rust/Cargo, Windows, eac3to/QAAC и PowerShell здесь не запускались; Chromium недоступен.\r
\r
\r
## 0.3.54 - Актуальные автономные BAT\r
\r
- [Улучшение] Проанализированы 44 оригинальных BAT, объединены в 18 самостоятельных сценариев без дубликатов; исходники сохранены в docs/original-bat.\r
- [Исправление] Безопасное сохранение результатов, корректные команды FFmpeg/MKVToolNix, числовая дедупликация задержек, выбор параметров FPS/QAAC/NVENC, проверка дорожек, понятные ошибки.\r
- [Важно] BAT используют Windows PowerShell 5.1 и внешние утилиты. Строгий покадровый сдвиг AAC/MP3 и расширенные функции остаются в приложении; отрицательный пакетный BAT — stream copy. Rust-обработка не менялась.\r
- [Документация] BAT-AUDIT-v0.3.54.md: сопоставление оригиналов, исправления и ограничения.\r
\r
## 0.3.53 - Полировка навигации и оригинальные BAT\r
\r
- [Исправление] Логотип не подсвечивается на главной; фон и рамка при наведении совпадают с пунктами навигации.\r
- [Исправление] Сохранение настроек и BAT подтверждается только уведомлением, без дублирующей подписи рядом с кнопкой.\r
- [Улучшение] Блоки раздела проявляются последовательно сверху вниз с короткими задержками; клики и изменение состояния выполняются сразу.\r
- [Исправление] Подключены оригинальные BAT из архива пользователя (43 файла) и ранее полученный FFmpeg.bat. Выбор вариантов по операции и формату, побайтовое сохранение, без справочных заглушек. Внутренние алгоритмы не изменены. Cache.bat сохранён в исходниках, но не привязан к медиаоперациям.\r
\r
## 0.3.52 - Единое оформление навигации и шапки\r
\r
- [Исправление] Иконки заголовков всех инструментов используют текущий акцентный цвет вместо фиксированных старых цветов.\r
- [Исправление] Горизонтальная линия шапки примыкает к сайдбару; отступы активных пунктов слева и справа одинаковы, в том числе при прокрутке.\r
\r
## 0.3.51 - Оформление мастера настройки\r
\r
- [Исправление] Нумерованные шаги с соединительными линиями, фиксированные размеры миниатюр тем, общие компоненты выпадающих списков и ползунков без серой рамки.\r
- [Улучшение] Мгновенный предпросмотр светлой и тёмной темы и акцентного цвета, отмена восстанавливает прежнее оформление. Настройки сохраняются только после завершения.\r
- [Улучшение] Центрированный финальный экран с анимированной SVG-иллюстрацией.\r
- [Новое] Лицензия MIT для собственного кода, бейджи в README; сторонние лицензии сохранены.\r
\r
## 0.3.50 - Доступность инструментов и плавная навигация\r
\r
- [Исправление] Главная показывает полностью и частично недоступные разделы по результатам проверки внешних утилит; внутри отображаются предупреждения с переходом к настройкам.\r
- [Исправление] Запуск и выбор несовместимых заданий блокируются по реальным зависимостям движка. Доступные альтернативы и операции без внешних утилит продолжают работать.\r
- [Улучшение] Отложенная загрузка разделов, включая историю, Subtitle Sync и Chapter Sync, плавное появление контента без блокировки навигации. Уже загруженные компоненты переиспользуются.\r
\r
## 0.3.49 - Мастер первоначальной настройки\r
\r
- [Новое] Приветственный экран с анимированной SVG-иллюстрацией и мастер основных настроек: пути к утилитам, интерфейс, аудио и подтверждение. Повторный запуск доступен из шапки приложения.\r
- [Исправление] Настройки мастера редактируются в отдельном черновике; отмена не меняет параметры. Сохранение выполняется только по кнопке «Приступить».\r
- [Улучшение] Шапка логотипа занимает всю ширину сайдбара; неактивные иконки нейтральные, выбранный раздел окрашивается текущим акцентным цветом.\r
\r
## 0.3.48 - Управление объединением и уведомления\r
\r
- [Исправление] Верхняя и нижняя панели управления MKV Merge показывают одинаковые состояния запуска, обработки, паузы и остановки.\r
- [Улучшение] Пауза и остановка доступны в шапке; формирование и очистка очереди — кнопки с иконками и подсказками. Удалены кнопки перемещения и удаления заданий из шапки.\r
- [Улучшение] Общие уведомления о выполнении действий и результатах обработки во всех основных инструментах, включая сохранение настроек и завершение объединения. Интерфейс разблокируется после окончания обработки.\r
\r
## 0.3.47 - Видимость файлов Chapter Sync и Subtitle Sync\r
\r
- [Исправление] После записи результата снимаются атрибуты скрытого и временного файла Windows, в том числе при сохранении на сетевые диски. Исходники и существующие результаты не перезаписываются.\r
- [Исправление] Совместимость модуля Chapter Sync с текстовыми именами тегов quick-xml 0.42.\r
\r
## 0.3.46 - Chapter Sync\r
\r
- [Новое] Простое и пакетное исправление глав Matroska XML, ручной сдвиг и передача задержек Audio Sync по сериям.\r
- [Новое] Сдвиг всех начальных и конечных меток, включая вложенные главы; отрицательные метки ограничиваются нулём. XML сохраняется с исходными названиями, UID и структурой, без перекодирования, в копию -new на уровень выше.\r
- [Исправление] Скрипт сборки автоматически получает номер версии из конфигурации Tauri.\r
\r
## 0.3.45 - Оптимизация MKV Merge\r
\r
- [Исправление] Формирование очереди без запуска mkvmerge -J; полная проверка дорожек проводится перед обработкой каждого выбранного задания.\r
- [Улучшение] Отдельные счётчики добавленных аудио и субтитров, раздельные параметры, единое оформление счётчиков и полный контур выделения.\r
- [Улучшение] Кнопка запуска в шапке; индикация подготовки и работы на панели задач Windows; после завершения настройки доступны без очистки очереди.\r
\r
## 0.3.44 - Отступы и сохранение Subtitle Sync\r
\r
- [Исправление] Добавлен интервал между кнопками передачи результатов в обоих режимах Audio Sync.\r
- [Улучшение] Результаты Subtitle Sync сохраняются на один уровень выше папки исходного файла с суффиксом -new, без перезаписи.\r
- [Исправление] Увеличены отступы столбца серии и кнопки удаления; подсказка разделена на подписанные исходный путь и результат.\r
\r
## 0.3.43 - Кэш Audio Sync\r
\r
- [Новое] Повторное использование результатов Audio Sync для неизменённых файлов в рамках сессии.\r
- [Улучшение] В простом и пакетном сравнении восстановленные результаты помечены «Из кэша». При изменении файлов, FFmpeg или перезапуске программы выполняется новый анализ.\r
\r
## 0.3.42 - Очередь Subtitle Sync\r
\r
- [Улучшение] Единая шапка и отступы очереди простого и пакетного исправления, как в пакетной задержке.\r
- [Улучшение] Убран столбец данных Audio Sync; название сопоставленной дорожки показано рядом с субтитрами. Статусы отражают только обработку, до запуска — прочерк.\r
\r
## 0.3.41 - Раздел исправления\r
\r
- [Улучшение] Subtitle Sync вынесен в отдельную группу «ИСПРАВЛЕНИЕ» бокового меню.\r
\r
## 0.3.40 - Subtitle Sync\r
\r
- [Новое] Простое и пакетное исправление тайминга ASS, SSA и SRT.\r
- [Новое] Передача результатов Audio Sync с сопоставлением по номеру серии, ручной проверкой предварительных задержек и сохранением результата -new без перезаписи.\r
\r
## 0.3.39 - Независимые папки диалогов\r
\r
- [Исправление] Диалоги выбора и сохранения запоминают отдельные каталоги каждого инструмента и назначения; при первом открытии или отсутствии папки используется домашний каталог.\r
- [Улучшение] Предупреждения пакетной задержки показываются сразу в жёлтом информере, пропущенные папки перечислены через запятую.\r
\r
## 0.3.38 - Пакетная задержка MP3 и кнопки запуска\r
\r
- [Исправление] При невозможности кадровой обрезки MP3 отрицательный сдвиг выполняется FFmpeg с копированием потока без перекодирования.\r
- [Улучшение] Запуск и остановка доступны в шапке очереди; очистка — квадратная кнопка с подсказкой.\r
- [Улучшение] Все кнопки запуска и продолжения используют чеврон вправо.\r
\r
## 0.3.37 - История и передача задержек\r
\r
- [Исправление] Убраны дублирующие метки истории; тип изменения отображается в бейдже.\r
- [Улучшение] Пульсирующий маркер актуальной версии.\r
- [Исправление] Передаются все строки Audio Sync, включая предварительные задержки и прочерки; папки формируются по уникальным значениям.\r
- [Исправление] Движок и статус в очереди выровнены по вертикали.\r
\r
## 0.3.36 - Исправление сборки Rust\r
\r
- [Исправлено] Восстановлены оригинальные версии восьми зависимостей futures и pkg-config в Cargo.lock. Версия приложения изменена отдельно от зависимостей.\r
\r
## 0.3.35 — Положение всплывающих подсказок\r
\r
- [Исправлено] Подсказки следуют за указателем мыши, размещаются над ним с учётом границ окна; клавиатурный фокус сохраняет доступность.\r
- [Исправлено] Подсказки графика Audio Sync также следуют за указателем.\r
\r
## 0.3.34 — Подсказки к настройкам\r
\r
- [Улучшено] Всплывающие пояснения к чекбоксам MKV Merge, параметрам профилей и другим операциям на русском и английском языках.\r
\r
## 0.3.33 — Контекстные подсказки\r
\r
- [Исправлено] Подсказка вставки и вырезки занимает всю ширину блока.\r
- [Улучшено] Три текстовые подсказки Audio Sync используют единый стиль информеров в простом и пакетном сравнении.\r
\r
## 0.3.32 — Папки Audio Sync и единый стиль интерфейса\r
\r
- [Исправлено] Независимое сохранение последних папок оригинала и сравниваемой дорожки в простом и пакетном Audio Sync между запусками.\r
- [Улучшено] Единый стиль информеров с цветной полосой; подсказка шаблона MKV занимает всю ширину блока.\r
- [Исправлено] Единое приглушение отключённых полей и заголовков; разделитель аудионастроек больше не выходит за границы панели.\r
\r
## 0.3.31 — Режимы обработки задержки и интерфейс\r
\r
- [Новое] Раздельный выбор обработки без перекодирования и с перекодированием, совместимые методы, пояснения и блокировка несовместимых файлов.\r
- [Новое] Физический сдвиг исходных кадров MP3 без перекодирования; проверка границы bit reservoir и фактического смещения.\r
- [Исправление] MKV Merge: название видео в первой строке, всегда видимый новый заголовок MKV, отступы флажков 16 px; временно убраны пресеты аудио/субтитров.\r
- [Исправление] Список задержек: счётчик под заголовком, отступы и граница нумерации при фокусе; сброс флагов Default.\r
- [Улучшение] Увеличена карта расхождений в Audio Sync; передача Delay слева без выбора команды исправления.\r
\r
## 0.3.30 — Пакетные задержки, Audio Sync и MKV Merge\r
\r
- [Исправление] Все позиции пакетного сравнения передаются в список задержек; неподтверждённые строки обозначаются прочерком. Повторяющиеся значения создают одну папку; добавлены нумерация, очистка и повторное формирование очереди.\r
- [Новое] Рекомендация среднего Delay при согласованных подтверждённых результатах; цветовая карта контрольных замеров в простом сравнении.\r
- [Новое] Пакетная задержка AAC, MKA, Opus и OGG через FFmpeg, режимы QAAC и AC3, отдельный покадровый режим ADTS AAC-LC без перекодирования исходных пакетов.\r
- [Улучшение] MKV Merge: статистика очереди, автоматическое удаление старого CRC при расчёте нового, пресеты дорожек, название видео и заголовок MKV, безопасный шаблон имени результата, проверка наличия аудио.\r
- [Улучшение] Порядок кнопок видеопресета, автоматическое скрытие результата тестирования, единый разделитель настроек eac3to.\r
\r
## 0.3.29 — Отмена анализа и управление с клавиатуры\r
\r
- [Исправление] Audio Sync отбрасывает запоздавший результат после остановки анализа.\r
- [Исправление] В пакетном сравнении сохраняются исходные имена файлов, единицы Delay при копировании учитывают язык интерфейса.\r
- [Исправление] В MKV Merge фокус при открытии сведений о видео работает на обоих языках. Исправлена навигация стрелками в пустом списке.\r
\r
## 0.3.28 — Русский и английский интерфейс, кодирование видео\r
\r
- [Новое] Переключение языка интерфейса RU / EN в общих настройках с сохранением выбора.\r
- [Новое] Проверка пользовательского видеопресета до сохранения, включая тест на синтетическом видео при отсутствии источника.\r
- [Новое] Пользовательские пресеты CPU (x264/x265) и Vulkan Video (H.264, HEVC, AV1 при поддержке FFmpeg, драйвера и GPU). Для Vulkan используется NV12 (8 бит).\r
- [Улучшение] Единый отступ до подсказок, вертикальное размещение параметров QAAC, приглушение неактивных подписей MKV Merge.\r
- [Улучшение] Компактные действия Audio Sync с подсказками и кнопка сброса переименования; вкладка метаданных «Параметры энкода».\r
\r
## 0.3.27 — Совместимость с современными eac3to и QAAC\r
\r
- [Новое] Нормализация истинного пика (dBTP) и измерение громкости LUFS / True Peak в eac3to 4.05+.\r
- [Новое] Отдельные настройки применения Dolby DRC и DialNorm при декодировании в PCM/FLAC (eac3to 4.01+), выключены по умолчанию.\r
- [Улучшение] Проверка версии перед использованием новых опций, сохранение прежних настроек и пояснения о применимости.\r
- [Исправление] Добавлен --ignorelength в примеры команд QAAC с потоком WAV; рекомендация обновить QAAC исправляет известные проблемы длинных путей и декодирования.\r
\r
## 0.3.26 — Выпадающие списки и пакетный экспорт Delay\r
\r
- [Исправление] Выпадающие списки открываются поверх прокручиваемых областей и подстраиваются под доступное место.\r
- [Исправление] Таблица пакетного Audio Sync не выходит за отведённую ширину; кнопки действий целиком видны при обычном размере окна.\r
- [Улучшение] Копирование Delay включает все строки, предварительные оценки и прочерки для отсутствующих значений.\r
- [Новое] Передача подтверждённых постоянных задержек из всей очереди в список создания папок.\r
\r
## 0.3.25 — Настройки и ссылка на проект\r
\r
- [Исправление] Устранено выделение строки при клике на переключатель; фокус клавиатуры остаётся на самом переключателе.\r
- [Улучшение] Все переключатели настроек сопровождаются отдельным заголовком и описанием.\r
- [Исправление] GitHub в боковом меню открывает репозиторий DUB Workbench в системном браузере.\r
\r
## 0.3.24 — Управление пакетной проверкой Audio Sync\r
\r
- [Улучшение] Кнопки запуска, остановки, копирования Delay и общий прогресс перенесены в шапку очереди.\r
- [Улучшение] Сегмент-контрол сопоставления и проверки размещён в строке основной навигации.\r
- [Исправление] Кнопка «К проверке» перенесена к стрелкам сопоставления и использует нейтральное оформление.\r
\r
## 0.3.23 — Сопоставление Audio Sync по образцу MKV Merge\r
\r
- [Исправление] Две независимые колонки оригиналов и сравниваемых дорожек. Выбор строки, стрелки перемещения, начало/конец списка и удаление вместо выпадающего списка файлов.\r
- [Улучшение] Однозначные серии выравниваются автоматически; пропуски остаются пустыми, вручную перемещённые строки определяют пары для очереди.\r
- [Улучшение] Компактные кнопки режимов и сегмент-контрол «Сопоставление / Проверка».\r
- [Изменение] В «Других операциях» вкладка переименована в «Собрать файлы».\r
\r
## 0.3.22 — Переключатели настроек\r
\r
- [Исправление] Единый компонент переключателя для экспертного режима, DialNorm и нормализации. Стили обычных чекбоксов больше не влияют на размеры дорожки и положение бегунка.\r
- [Улучшение] Переключатели работают с клавиатуры, в светлой и тёмной темах и сохраняют прежнюю логику настроек.\r
\r
## 0.3.21 — Детальный отчёт пакетного Audio Sync\r
\r
- [Новое] Кнопка просмотра полного результата каждой проверенной пары в отдельном прокручиваемом окне: график, статистика, контрольные замеры и команда исправления.\r
- [Улучшение] Простое и пакетное сравнение используют общий компонент отчёта, повторный анализ для просмотра не требуется.\r
\r
## 0.3.20 — Пакетное сравнение Audio Sync и загрузка видео\r
\r
- [Новое] Пакетное сравнение: автоматическое и ручное сопоставление оригиналов с озвучкой, выбор дорожек, очередь проверки с прогрессом, Delay, статусом и корреляцией.\r
- [Улучшение] MKV Merge отображает чтение дорожек отдельно для каждого видео; готовые результаты доступны сразу, ошибки отдельных файлов не скрывают результаты остальных.\r
- [Улучшение] Настройки: переключатели экспертного режима, DialNorm и нормализации, обновлённая подсказка FPS.\r
- [Исправление] Фиксированная ширина бокового меню и центрирование маркеров истории обновлений.\r
\r
## 0.3.19 — Сайдбар и история обновлений\r
\r
- [Улучшение] Кнопка версии использует общую геометрию меню, сохраняет выравнивание при наведении и выборе; перед ней добавлен разделитель с равными отступами.\r
- [Изменение] Индикатор доступных утилит убран из сайдбара; подробные статусы сохранены на главной странице и в настройках.\r
- [Улучшение] Заголовки всех выпусков начинаются с заглавной буквы, вместо заголовков-дат сформированы содержательные названия.\r
\r
## 0.3.18 — Audio Sync: стереопризнаки и форма волны\r
\r
- [Улучшение] При неоднозначном основном анализе Audio Sync сверяет общий сигнал с разностью стереоканалов L−R, ослабляющей центральную закадровую озвучку.\r
- [Улучшение] Оставшиеся спорные точки перепроверяются по локальной форме волны с нормализованной корреляцией. Для подтверждения нужны три согласованных неперекрывающихся окна; исходный замер доступен при наведении.\r
- [Исправление] Несколько ложных совпадений больше не блокируют результат, если независимые звуковые признаки подтверждают общую задержку; нерешённые противоречия оставляют результат предварительным.\r
- [Улучшение] Уточнение совпадений по общим акустическим признакам и повторная проверка сомнительных замеров.\r
\r
## 0.3.17 — Audio Sync и история обновлений\r
\r
- [Исправление] Одиночный грубый выброс при согласованных точных замерах перепроверяется в нескольких независимых окнах; при недостаточном подтверждении видна предварительная задержка без автоматической команды.\r
- [Улучшение] Подозрительная точка выделена жёлтым ромбом, не искажает масштаб основной группы; исходное значение доступно в таблице и подсказке.\r
- [Исправление] Единая геометрия заголовков MKV Merge, Audio Sync и инструментов.\r
- [Новое] История обновлений по клику на версию в сайдбаре, на основе общего CHANGELOG.\r
- [Улучшение] Одиночные грубые выбросы перепроверяются; уточнённые и повторные противоречия не исключаются автоматически.\r
\r
## 0.3.16 — Audio Sync: согласованность замеров\r
\r
- Постоянный сдвиг проверяется отдельно от наклонной модели; неоднозначные замеры не считаются противоречием.\r
- Для неполных замеров проверяются доля, корреляция, покрытие по времени, отсутствие больших провалов и согласие уточнённых точек.\r
- Различаются недостаток данных, монтажные противоречия и малый подтверждённый дрейф.\r
- Результат показывает количество подтверждённых замеров и охват; добавлен тест на реальные значения −995 мс (9 из 13).\r
\r
## 0.3.15 — Audio Sync\r
\r
- Распознавание нестандартного темпа по контрольным замерам и независимой проверке.\r
- До 13–15 контрольных точек; поиск задержки в пределах ±5–10 минут.\r
- Проверка линейности R², защита от монтажных скачков, пояснение VFR.\r
- Добавлены регрессионные тесты для нестандартного темпа в обе стороны и разных интро.\r
\r
## v0.3.14 — Audio Sync, график и редактируемые пресеты видео\r
- Audio Sync: независимое запоминание каталогов выбора обеих дорожек в текущей сессии, в том числе после очистки.\r
- График с нулевой синей линией и измеренной коррекцией, масштаб по замерам, пояснение алгоритма и причин неопределённой скорости; кнопка анализа сохраняет цвет во время работы.\r
- Вставка/вырезка и кодирование видео: параметры в одной строке; переносы справки FPS.\r
- Редактирование параметров видеокодека в команде FFmpeg; тестирование изменённых параметров, сохранение в выбранном пресете с подтверждением. Вход, выход, карта потоков и аппаратное декодирование остаются контролируемыми программой.\r
- Создание пользовательского пресета: собственное состояние выпадающего списка, скрытие команды, предупреждение перед выходом с несохранёнными изменениями.\r
\r
## v0.3.13 — Передача задержки в рабочий список\r
- Audio Sync: кнопка передачи задержки расположена справа от кнопки копирования команды, в одной строке; нейтральное оформление без акцентной заливки.\r
\r
## v0.3.12 — Исправление зависимостей Rust для сборки\r
- Исправлен Cargo.lock: js-sys и web-sys 0.3.108 вместо недоступной 0.3.118, simd-adler32 0.3.10 вместо недоступной 0.3.11. Остальные версии зависимостей без изменений.\r
- Проверено разрешение графа зависимостей для x86_64-pc-windows-msvc через cargo metadata --offline --locked.\r
- Без функциональных изменений относительно v0.3.11.\r
 \r
## v0.3.11 — Интерактивный график и точность Audio Sync\r
- Audio Sync: очистка входов, равная высота элементов, убрана кнопка перестановки.\r
- Интерактивный график с осями, подписанными единицами и подсказками контрольных замеров.\r
- Уточнение Delay по нескольким окнам; оценка точности зависит от согласованности измерений.\r
- Команда исправления и передача подтверждённой задержки в список создания папок. Список накапливается в памяти текущей сессии.\r
- Примеры в списке задержек и переименовании теперь являются подсказками.\r
\r
# v0.3.10 — Audio Sync и геометрия окна\r
- Новый раздел «Сравнение → Audio Sync»: два источника, выбор аудиодорожек, drag-and-drop, анализ и отмена.\r
- Приоритет — постоянный Delay со знаком; оценка скорости/FPS, график и контрольные замеры, отказ от единого сдвига при противоречивых данных. Компактная потоковая обработка FFmpeg + Rust без сторонней среды выполнения.\r
- Копирование задержки и команд исправления для FFmpeg, FFmpeg + QAAC, eac3to и MKVToolNix (последние два для подходящих отдельных файлов).\r
- Сохранение размеров, положения и развёрнутого состояния основного окна в AppData; восстановление с учётом монитора и DPI.\r
- Новые тесты аудиосинхронизации, включая реальное декодирование WAV/MKA при настроенном FFmpeg; тесты геометрии и UI.\r
\r
\r
# v0.3.9 — Мгновенная навигация без потери быстрых кликов\r
- Убрали document-wide View Transition: при реальном быстром вводе слой снимка перехватывал клики. Теперь выбор вкладки/раздела синхронный; плавность — независимая анимация прозрачности содержимого (260 мс). Последний ввод отменяет устаревшие эффекты и навигацию, включая ленивую загрузку модулей.\r
- Сброс искусственной задержки блокировки после сканирования/формирования MKV-очереди. Реальная блокировка операций с файлами и выполняющихся задач сохранена.\r
- Экспертные вкладки вложений закреплены сразу под основными вкладками, окно настроек MKV стабилизировано по высоте: переключатель не меняет положение при смене содержимого.\r
- Добавлен стресс-тест доверенных мышью событий, а не программных DOM-кликов. Проверяет фактическую цель каждого события и выбор вкладки, повторные клики, обе темы, три режима анимации, сайдбар, модули, диалоги и отложенную загрузку.\r
\r
# v0.3.8 — Стабильные переходы и единая геометрия интерфейса\r
- Переходы сайдбара, всех рабочих вкладок, настроек MKV и экспертных вложений: старый экран сохраняется до готовности нового, плавное наложение 300 мс. При первом входе ленивый чанк загружается до замены содержимого.\r
- Отмена устаревших переходов, запасной механизм для старых WebView. Внешний вид: выбор «Включены / Как в системе / Выключены», по умолчанию включены.\r
- Единые отступы: 8 px подпись–поле, 12 px между столбцами, 16 px секции, 32 px по краям модальных окон. В MKV одинаковая геометрия первой строки всех шести вкладок. Исправлено выравнивание знака и величины задержки.\r
- Повторная сверка требований v0.3.5–0.3.7, результаты и ограничения в UI-AUDIT.md. Добавлен тест реальных кадров анимации, а не только наличия CSS-эффекта.\r
\r
# v0.3.7 — Плавные вкладки, экспертные вложения и облегчённый запуск\r
- «Пакетная задержка»: возвращён значок часов, одинаковый на трёх вкладках; в заголовке и сайдбаре нейтральный серый цвет темы.\r
- Переходы между вкладками инструментов, настроек, MKV Merge и модальных настроек MKV: короткое появление видимых панелей за 180 мс. Нет полного исчезновения, смещения или анимации каждой строки. Учитывается reduced motion.\r
- Экспертные вложения MKV: две равные вкладки в ширину рабочей области, с иконками и количеством файлов. В индивидуальной вкладке сохранены выбор видео и список файлов; drag-and-drop направляется к выбранному видео. Общие вложения и назначения по видео сохраняются независимо.\r
- Оптимизация запуска: MKV Merge и инструменты загружаются отдельными JS-чанками при первом открытии. Запрос версий внешних утилит отложен до настроек; наличие файлов по-прежнему проверяется при запуске. Неизменяемые строки очередей хранятся без глубокой Vue-реактивности.\r
- WebView2 остаётся единственным системным рендерером интерфейса Tauri. Не отключаем GPU, защиту и служебные процессы; не переписываем GUI на другой фреймворк. Сравнение измерений и ограничения — MEMORY-AUDIT.md.\r
- Проверены production Vue/TypeScript, регрессия UI, новые вкладки/анимация/reduced motion, drag-and-drop и 23 сценария диапазонов вложений. Нативная Windows-сборка не запускалась.\r
\r
# v0.3.6 — Светлая тема, экспертные вложения, настройки аудио и стабильные вкладки\r
- Единые квадратные кнопки действий в таблицах; выравнивание строк информации о дорожках по вертикали. «Величина, мс» теперь «Задержка / Ускорение, мс»; новые названия четырёх фильтров объединения.\r
- Подсказки «Как пользоваться» внизу всех инструментов. Убрана повторная анимация целых панелей при переключении вкладок; эффекты кнопок, модальных окон и подсказок сохранены.\r
- «Пакетная задержка» содержит пакетный режим, ручную задержку и создание папок из списка. В «Других операциях» остаются вставка/вырезка, сбор файлов и удаление аудио. Сброс звуковых дорожек доступен при непустых параметрах.\r
- Вложения: экспертный режим с подтверждением и возможностью больше не показывать сообщение. Выбор конкретного видео, загрузка отдельных файлов/папок, счётчики, удаление; соответствие по пути видео сохраняется при перестановке. Общие вложения могут сочетаться с индивидуальными. Отключение экспертного режима исключает индивидуальные назначения из очереди, не стирая их. «Разрешить дубликаты» отключает фильтр одноимённых вложений.\r
- FPS аудио: автоматический формат на основе каждого файла. WAV/W64, FLAC, AC3, DTS сохраняют формат; AAC/E-AC3/TrueHD/DTS-HD используют FLAC для исключения дополнительного сжатия с потерями. Ручной формат имеет приоритет.\r
- Глобальное аудио: eac3to DialNorm при поддерживаемом входе, опциональная нормализация PCM/FLAC (выключена по умолчанию); QAAC TVBR и качество алгоритма; FFmpeg MP3 VBR, OGG Vorbis, начальные битрейт AAC/AC3 и качество AAC VBR. Ручные значения в инструменте имеют приоритет. Параметры не применяются к простому копированию потоков.\r
- Светлая и тёмная темы, отдельные палитры по восемь акцентов, сохранение выбора, тёмная по умолчанию; запрос темы нативной рамки через Tauri. GitHub в боковом меню пока заглушка.\r
- Аудит памяти: отписка неактивных инструментов от событий IPC, обработчики выпадающих меню только при открытии, очистка метаданных удалённых видео, освобождение цели подсказки. Сохранён ограниченный кэш вкладок, чтобы не терять очереди.\r
- Проверки: production Vue/TypeScript, 23 теста диапазонов, Chromium regression и тест новых функций с mock IPC, реальные команды FFmpeg на синтетической тишине. Измерения в MEMORY-AUDIT.md. Нативная Windows/WebView2, Rust/Cargo, eac3to и QAAC здесь не запускались.\r
\r
# v0.3.5 — Спокойная анимация, пользовательские пресеты и режимы FFmpeg\r
- Прогресс MKV Merge без блика: плавное заполнение, фиксированное место для процентов и единые отступы столбцов. Рамки подсказок, выпадающих меню и уведомлений нейтральные.\r
- Убраны кратковременные панели загрузки и чтения метаданных MKV Merge; состояние загрузки сохраняется на кнопках. Убраны заголовок и пояснение в параметрах объединения. Блокировка очереди и предупреждения об ошибках сохранены.\r
- Во всех мультивыборах, включая «Сохранить все» и «Удалить все», одинаковые чекбоксы. Подсказки для пустых полей, отдельное название субтитров. Новые цветовые акценты иконок; выбранный цвет темы остаётся основным.\r
- Настройки MKV Merge: четыре вкладки с иконками — Общее, Папки, Форматы, Звуковые дорожки; 32 px горизонтальных отступов модальных окон. Уведомления о применении/сохранении с плавным появлением и исчезновением через 5 секунд.\r
- Видео: создание, изменение и удаление именованных пользовательских NVENC-пресетов (локальное хранение). Поддерживаются H.264/HEVC и пары параметров кодера; вход, выход, отображение потоков и политика сохранения исходников остаются под контролем программы. Реальная проверка выполняется существующей кнопкой тестирования пресета.\r
- Аудио: AAC FFmpeg — целевой битрейт, VBR (качество 1–5), Smart и Smart HQ; AC3 — допустимые фиксированные битрейты, Smart и Smart HQ. Smart подбирает битрейт по количеству каналов через FFprobe, без автоматического сведения каналов. Для AC3 VBR не предлагается.\r
- Звуковые дорожки: сброс всех параметров пресета, три поля внешнего аудио в одном ряду. FPS: формат первым, остальные параметры и компактная кнопка обмена FPS в одной строке.\r
- Проверки: production Vue/TypeScript, 23 теста диапазонов, Chromium с моками IPC; проверены реальные команды AAC VBR и AC3 5.1/640 кбит/с на синтетической тишине. Rust/Cargo и нативная Windows/NVIDIA-сборка в данном окружении недоступны; новые Rust unit-тесты включены в исходники.\r
\r
# v0.3.4 — Единый скролл, настройки и проверка NVENC\r
- Положительные статусы проверки путей и сохранения используют текущий акцент темы. Слайдер QAAC без рамки.\r
- Все основные списки, сопоставления, очереди, вложения и журналы раскрываются по высоте; прокрутка рабочей области единая. Выпадающие меню и модальные окна сохраняют собственную прокрутку при нехватке места. Убрана двойная линия под последней строкой видео.\r
- Главы: чекбокс удаления старых глав перенесён под формат. В объединении четыре фильтра в один ряд, чекбоксы под ними с отступом 32 px; исправлено отображение галочек. При недостатке места мультивыбор показывает «Выбрано: N», полный список остаётся в подсказке.\r
- Информация о видео и редактор исходных дорожек открываются в модальном окне; голубой значок «Инфо» расположен рядом с удалением. Информационный значок в очереди также голубой.\r
- Другие операции: загрузка TXT через кнопку «Файл» у источника; подсказки drag-and-drop перенесены в четвёртый шаг информера.\r
- Кодирование видео: GPU Decode (none/auto/cuda/vaapi/dxva2/qsv/d3d11va/opencl/vulkan/d3d12va), MKV или MP4, полный предпросмотр аргументов из общего Rust-генератора. MP4 сохраняет видео и аудио, не переносит субтитры и вложения. Поддержка ускорения зависит от FFmpeg и драйверов.\r
- Проверка пресета запускает FFmpeg на одну секунду выбранного видео или на синтетическом тестовом сигнале (без проверки декодирования источника). Временный выход удаляется, ожидание ограничено 45 с, ошибка выводится в модальном окне и доступна повторно. Параметры не являются произвольной командой оболочки.\r
- Проверки: production Vue/TypeScript, 23 теста диапазонов вложений, Chromium regression с mock IPC; отдельный локальный вызов FFmpeg дошёл до инициализации NVENC и завершился ожидаемой ошибкой отсутствия CUDA-драйвера. Rust/Cargo и нативный Windows/WebView2 в окружении недоступны, новый Rust unit-тест включён для сборки Windows, но здесь не запускался.\r
\r
# v0.3.3 — Анимации, настройки, вложения и фиксация очереди\r
- Единые реакции наведения, нажатия, загрузки и смены состояний; плавное открытие меню и диалогов, уведомления при добавлении файлов и создании/удалении групп. Поддержка prefers-reduced-motion.\r
- Общие настройки разделены на «Общее», «Аудио», «Внешний вид»; информер удалён. Версии пяти локальных утилит определяются параллельно с тайм-аутом, кнопки обновления открывают страницы загрузок.\r
- MKV Merge: до 12 строк видео без прокрутки списка; дальше отдельный скролл. Вложения задаются одним списком — все видео или конкретные номера и диапазоны. Повторы исключаются, неверный диапазон не допускается.\r
- Обе опции вложений перенесены под источник, расстояние между ними 32 px. После формирования очереди общие параметры заблокированы до очистки очереди, индивидуальный редактор дорожек сохранён.\r
- Диалог дорожек 620 px, длинные имена сокращаются многоточием; убраны дополнительные глобальные переключатели Forced, индивидуальные флаги сохранены. Прогресс без рамки, плавное заполнение цветом темы и блик во время обработки.\r
- Независимая прокрутка рабочей области, фиксированные размеры элементов навигации.\r
- Проверено: production Vue/TypeScript, 23 проверки диапазонов и адресного назначения вложений, Chromium UI regression с моками IPC. Rust/Cargo, rustfmt, Clippy, нативные Windows/Tauri и реальный запуск внешних утилит в этой версии не проверены: компилятор отсутствует в окружении. Скрипт Windows запускает Rust-тесты перед сборкой EXE.\r
\r
# v0.3.2 — MKV Merge: сопоставление, очередь и экспертный режим\r
- Компактные поля видео, аудио и субтитров, перенос инструкций вниз, группы рядом с источником, позиции «Первым», «После N-й» и «В конец». Перемещение внешних файлов на край списка; удаление сохраняет пустой слот.\r
- Выпадающие фильтры исходных дорожек заполняются по результатам реального определения дорожек mkvmerge: ID, язык и точное название, включая пробелы и запятые. «Удалить все» в меню; Default или Default + Forced.\r
- Редактирование индивидуальных параметров внешнего аудио и субтитров в диалоге из очереди, без сброса остальных заданий. Скрыты лишние поля объединения, сжатие исходных субтитров и дата доступны в настройках MKV Merge.\r
- Настройки профиля применяются к полям по умолчанию; ручные изменения имеют приоритет. Цветные иконки групп настроек. Единые всплывающие подсказки.\r
- Процент mkvmerge передаётся отдельным IPC-событием в реальном времени, 100% — после завершения задания. Глобальный экспертный режим показывает журналы; по умолчанию скрыт.\r
- Исходники и существующие результаты не перезаписываются. Проверено: production Vue/TypeScript, Chromium UI regression (моки IPC, ширины 930–2560), 24 Rust unit-теста, rustfmt, Clippy -D warnings, 4 реальных smoke-теста (MKVToolNix 92.0 с GUI-прогрессом и проверкой сохранности источника; FFmpeg AAC 200 кбит/с, удаление аудио, задержка). Два теста с прочими внешними утилитами не запущены; нативная Windows-сборка и IPC в реальном Tauri/WebView2 не проверены.\r
\r
# v0.3.1 — Интерфейс MKV Merge и профили модуля\r
- Убраны BAT из шапки MKV Merge и подсказки с остальных вкладок. Инструкция перенесена вниз вкладки «Видео».\r
- Источник и параметры видео/аудио/субтитров объединены; мультивыбор расширений и языков, FPS с p/i и точными дробями, список групп с созданием новой группы. Пресеты дорожек убраны с рабочих вкладок.\r
- Синхронные колонки видео и внешнего файла; перемещение, замена, удаление и индивидуальные параметры выбранной строки в верхней панели. Удаление оставляет пустой слот.\r
- Компактная вкладка объединения, выпадающие фильтры сохранения и Default/Forced по языку или ID, CRC, сохранение журнала в папке результата, колонки количества аудио, размеров и прогресса.\r
- Отдельный диалог настроек MKV Merge: профили, основной, запрос при запуске, шесть папок, расширения, избранные языки, язык по умолчанию, сжатие субтитров, no-date, путь к собственной установке mkvmerge.\r
- ffmpeg_200Kbps.bat — дубликат AAC FFmpeg 200 кбит/с. Доступная операция расширена на WMA, AIFF/AIF, APE; перезапись оригиналов по-прежнему запрещена.\r
- Проверено: production Vue/TypeScript, Chromium UI regression с моками IPC и ширинами 930–2560 px, 23 Rust unit-теста, rustfmt, Clippy -D warnings, реальные отдельные smoke-тесты MKVToolNix 92.0 (в т. ч. дробный FPS), FFmpeg AAC 200 кбит/с, удаление звука и задержка. 2 мультимедийных теста с прочими локальными инструментами не запускались; нативная Windows-сборка и интеграция Tauri IPC на Windows не проверены.\r
\r
# v0.3.0 — MKV Merge, темы и экспорт BAT\r
- 8 цветовых тем с сохранением, компактные кнопки +/− (42 px), центральные SVG-знаки, тёмные чекбоксы.\r
- Экспорт справочных BAT для операций. Удаление аудио перенесено в «Другие операции», добавлен выбор контейнера, FFprobe и пропуск файлов без звука. Исправлен предоставленный BAT.\r
- Новая группа «Объединение» и MKV Merge: 6 вкладок, позиционное сопоставление, несколько групп дорожек, флаги и индивидуальные параметры, редактирование исходных дорожек, главы, вложения, пресеты, фильтры, название MKV, no-date, CRC, очередь, журнал и JSON параметров.\r
- Backend MKV Merge полностью Rust, без Python. Используется установленный MKVToolNix. Исходники не перезаписываются; пакетная оптимизация in-place не реализована. Карта переноса и оставшиеся различия — MKV-MERGE-AUDIT.md.\r
- Проверки: production Vue/TypeScript, Chromium UI regression с mock IPC и геометрией элементов, 20 тестов Rust, Clippy -D warnings и rustfmt. Отдельные реальные smoke-тесты FFmpeg (задержка и удаление аудио) и MKVToolNix 92.0 (мультиплексирование) пройдены. Нативная Windows-сборка и BAT на cmd.exe не проверены.\r
\r
# v0.2.4 — Главная страница и унификация интерфейса\r
- Главная при запуске, восемь быстрых переходов, кликабельный логотип, справочник пяти утилит с индикацией состояния и ссылками на руководства.\r
- Единые тёмные выпадающие меню, клавиатурная навигация, высота полей и симметричные отступы. FPS: пресеты частот, ручной ввод, список исходных форматов и выбора результата.\r
- Настройки центрируются как другие разделы; удалена стрелка в навигации, «Дорожки» → «Звуковые дорожки».\r
- Центрированы чекбоксы очереди, ручная задержка в одну строку, выровнены вставка/вырезка, полноширинные формат аудио и кнопка TXT.\r
- Механизм обработки, форматы и аргументы Rust-движка не менялись; добавлена только IPC-команда для открытия разрешённых ссылок документации.\r
- Проверено: production Vue/TypeScript, Chromium UI regression с имитацией IPC на ширинах 930–2560 px, 16 тестов Rust, отдельный FFmpeg smoke, rustfmt и Clippy ядра с -D warnings. Нативная Windows-сборка, системное открытие браузера и реальные QAAC/eac3to/MKVToolNix/NVENC не проверены.\r
\r
# v0.2.3 — Автоматические очереди и независимые операции\r
- «Задержка» → «Другие операции». Явный переключатель знака для ручной задержки и вставки / вырезки.\r
- Нативные Tauri drag & drop события для одного файла или папки в текущей операции; видимая подсказка при перетаскивании.\r
- Автоматическая постановка в очередь после выбора или ввода пути и изменения параметров. Убраны отдельные кнопки «Предпросмотр» и «Сканировать».\r
- Независимый источник, параметризация, очередь и журнал по каждой операции и подоперации в течение сеанса приложения.\r
- Удаление отдельных строк, полная очистка, сброс источника после последней строки; исключения не восстанавливаются при пересчёте текущего источника. Запоздавшие ответы сканирования игнорируются.\r
- Обновлены подсказки. Скрипт Windows поддерживает сборку с готовым dist даже без Node.js/npm.\r
- Проверено: Vue production build, Chromium UI regression (mock IPC и события drag & drop), 15 тестов Rust, отдельный FFmpeg smoke, rustfmt, строгий Clippy ядра. Нативный Windows GUI/EXE и Explorer drag & drop не проверены; Rust-движок не изменён.\r
\r
# v0.2.2 — Аудит Rust по BeautifulRust\r
- Рефакторинг Rust без изменений UI (кроме номера версии), формата настроек, IPC-команд, форматов, пресетов и обычного рабочего процесса.\r
- Единый RAII-guard очереди и отмены, единый безопасный FFmpeg → QAAC pipe; устранена возможность удержания родительского конца pipe при раннем завершении QAAC.\r
- Устранены unwrap на рабочих путях, повторная компиляция regex, лишние клоны; общий предел задержки, предсказуемый целочисленный формат отрицательного delay.\r
- IPC отделён от ядра; NVENC-аргументы выделены в тестируемую функцию. Добавлены rustfmt/clippy-конфигурации и checks/core без новых runtime-зависимостей.\r
- Проверено: 15 тестов ядра + отдельный FFmpeg smoke (оба направления), Clippy с -D warnings для ядра и полной Windows GNU цели, Rustdoc, Vue production build и Chromium UI smoke. Две проверки с установленными Windows-утилитами остались ignored. Windows MSVC release и нативный GUI не проверены.\r
- Подробности и намеренно отложенные изменения — RUST-REVIEW.md.\r
\r
# v0.2.1 — Интерфейс и проверка путей\r
- Многоразмерная иконка Windows: 16, 20, 24, 32, 40, 48, 64, 96, 128 и 256 px; сглаженные углы и звуковой символ.\r
- Исправлена подсказка пути в пакетной задержке: один обратный слеш между каталогами.\r
- «Задержка: доп. операции» → «Задержка»; «Конвертация» → «Кодирование аудио», рядом с «Кодирование видео». Все прежние форматы сохранены.\r
- Контекстная информационная плашка «Как пользоваться» для всех страниц и подопераций.\r
- Плашки настроек на всю ширину рабочей области.\r
- Проверка путей: анимация, блокировка повторного запуска, отдельный результат успеха/предупреждения/ошибки, сброс статуса при изменении пути.\r
- Проверено: Vue/TypeScript production build; Chromium UI smoke-тест с имитацией IPC Tauri, включая ширину окна 930–2560 px. Нативная Windows/Rust-сборка этой версии в облачной Linux-среде не запускалась.\r
- Добавлена локальная сборка Windows с проверками через build-windows.cmd.\r
\r
# v0.2.0 — Инструменты мультимедийной обработки\r
- Новые разделы: конвертация MKV/MKA/MP4/AAC/AC3/QAAC, FPS аудио, метаданные, переименование, дорожки, H.264/HEVC NVENC.\r
- Дополнительные режимы пакетной задержки: ручная, вставка/вырезка, сбор -new, папки из списка TXT.\r
- Общая схема: предпросмотр, выбор заданий, очередь, лог, остановка, защита от перезаписи.\r
- Предпросмотр дорожек через mkvmerge -J; редактируемые пресеты.\r
- Порядок, языки, default, размеры, имя дорожки, импорт внешнего аудио, удаление аудио/вложений/тегов/CRC.\r
- Полное сопоставление BAT-скриптов в SCRIPT-AUDIT.md.\r
\r
# Changelog\r
\r
## 0.1.0 — Исходный прототип\r
\r
- Пакетная задержка, предпросмотр, выбор задач, журнал и отмена.\r
- Автоматический выбор eac3to, FFmpeg, FFmpeg → QAAC или копирования.\r
- Защита от перезаписи исходников и конфликтов имён.\r
- Настройки путей, QAAC TVBR и DialNorm.\r
- Vue production build и typecheck: OK.\r
- Добавлена поддержка встроенного frontend в release-сборке Tauri (custom-protocol), создан Cargo.lock.\r
- Rust release: OK; 5 модульных и 2 интеграционных теста прошли.\r
- Нативный GUI: проверены запуск, сканирование, запуск очереди и результат 4/4 на тестовых WAV, MP3, M4A и FLAC; без ошибок.\r
- QAAC: 43200 PCM-сэмплов после сдвига -100 мс при 48 кГц; продолжительность контейнера включает служебные AAC-сэмплы.\r
\r
`,R={class:"heading"},P={class:"heading-icon"},K={class:"history-summary"},N={class:"history-timeline"},B={class:"history-badges"},U={class:"history-version"},W={key:0,class:"history-current"},E={key:0},q=["data-kind"],Q=w({__name:"HistoryPane",props:{current:{}},setup(f){const p=f;function S(e){const r=e.match(/^\[([^\]]+)\]\s*/),n={Новое:"Новое",Исправление:"Исправление",Исправлено:"Исправление",Улучшение:"Улучшение",Улучшено:"Улучшение",Проверка:"Проверка",Проверки:"Проверка",Важно:"Изменение",Документация:"Изменение",Интерфейс:"Улучшение",Производительность:"Улучшение",Изменение:"Изменение"};return r&&Object.hasOwn(n,r[1])?{kind:n[r[1]],text:e.slice(r[0].length)}:{kind:/^(исправ|убран|устран|возвращ)/i.test(e)?"Исправление":/^(новый|новая|новое|добавлен)/i.test(e)?"Новое":/^(провер|тест)/i.test(e)?"Проверка":/^(улучш|оптимиз|обновл)/i.test(e)?"Улучшение":"Изменение",text:e}}const l=[];let u;for(const e of I.split(/\r?\n/)){const r=e.match(/^#{1,2}\s+v?(\d+\.\d+\.\d+)\s*(?:[—–-]\s*)?(.*)$/);r?(u={version:r[1],title:r[2].trim().replace(/^./u,n=>n.toLocaleUpperCase("ru")),items:[]},l.push(u)):u&&/^\s*[-*]\s+/.test(e)&&u.items.push(S(e.replace(/^\s*[-*]\s+/,"")))}l.sort((e,r)=>{const n=e.version.split(".").map(Number),s=r.version.split(".").map(Number);return s[0]-n[0]||s[1]-n[1]||s[2]-n[2]});const C=V(()=>k.value==="ru"?l:l.map(e=>{const r=x[e.version];return r?{...e,title:r[0],items:r[1].map(n=>({kind:"Изменение",text:n}))}:e}));return(e,r)=>(d(),c(m,null,[o("div",R,[o("h1",P,[g(t(D),{size:26}),h(" "+i(t(a)("История обновлений")),1)]),o("p",null,i(t(a)("Новые возможности, улучшения и исправления. Самая свежая версия — наверху.")),1)]),o("div",K,[o("span",null,i(t(a)(l.length))+" "+i(t(a)("выпусков")),1),r[0]||(r[0]=o("span",null,"·",-1)),o("span",null,"v"+i(t(a)(p.current))+" "+i(t(a)("актуальная")),1)]),o("div",N,[(d(!0),c(m,null,A(C.value,n=>(d(),c("article",{key:n.version,class:M(["panel history-release",{current:n.version===p.current}])},[o("div",B,[o("span",U,"v"+i(t(a)(n.version)),1),n.version===p.current?(d(),c("span",W,[g(t(F),{size:14}),h(" "+i(t(a)("Актуальная версия")),1)])):y("",!0)]),n.title?(d(),c("h2",E,i(t(a)(n.title)),1)):y("",!0),(d(!0),c(m,null,A(n.items,(s,v)=>(d(),c("div",{key:v,class:"history-item"},[o("span",{class:"history-kind","data-kind":s.kind},i(t(a)(s.kind)),9,q),o("span",null,i(t(a)(s.text)),1)]))),128))],2))),128))])],64))}}),_=T(Q,[["__scopeId","data-v-3e7b794e"]]);export{_ as default};
