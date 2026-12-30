# TinyASR для Intel Mac

Ветка `feat/tinyasr-intel` содержит экспериментальную интеграцию. Для сборки на Intel с установленным Rust запустите `scripts/build.sh`. Cargo собирает статическую библиотеку с оптимизацией для Broadwell. Если библиотеки и Cargo нет, сборка использует облачное распознавание. На Apple silicon по умолчанию работает системный движок.

## Первый запуск

Выберите язык в меню Cicada и начните прослушивание. Для первой загрузки нужен интернет. Английский, русский и украинский используют пакет `en-ru-uk`, французский и немецкий используют `fr-de`. Для автоматического определения всех пяти языков сначала установите оба пакета, выбрав по языку из каждого. Для каждого сеанса TinyASR нужен один язык. При смене языка Cicada перезапускает распознавание с сохранённым фрагментом звука.

Модели хранятся в `~/Library/Application Support/LiveSubs Dev/models/tinyasr/` для dev-сборки и в `LiveSubs/models/tinyasr/` для релизной. В репозитории весов нет. Для диагностики используйте `lsctl state:listen`. Поле `recognizer` показывает базовый движок. Настроенный сервер транскрипции может получать аудио даже при значении `tinyasr`. Перевод, заметки и устный перевод зависят от настроек внешних сервисов.

## Реализация

`AudioRouter` передаёт моно PCM Float32 с частотой 16 кГц в `TinyASRStream`. Через `CCicadaASR` данные поступают в Rust. Для живых субтитров используются два потока, low_cpu и beam 1. Для обработки отдельных клипов используется beam 4. На Intel модуль распознавания говорящих использует CPU.

## Лицензии и версия

В Intel-сборку входит [TinyASR на ревизии c2e03f2](https://github.com/dkaraush/tinyasr/tree/c2e03f26442ab2e4b9e14c3919a85eede2f86d84). В каталоге `rust/vendor/tinyasr` сохранены без изменений `src/`, `include/`, `Cargo.toml`, `README.md` и [LICENSE](../rust/vendor/tinyasr/LICENSE) этой ревизии. При сборке текст лицензии попадает в `Contents/Resources/TinyASR-LICENSE.txt`.

Движок, [языковые модели Telegram](https://huggingface.co/TelegramMessenger/TinyASR#license) и [обёртка Cicada](../rust/cicada-asr/Cargo.toml) распространяются под Apache-2.0. Модели загружаются отдельно из ветки `main` репозитория TelegramMessenger/TinyASR.

## Источники

- [TinyASR README и benchmark](https://github.com/dkaraush/tinyasr)
- [C API: потоковое распознавание и ограничения языкового выбора](https://raw.githubusercontent.com/dkaraush/tinyasr/main/include/tinyasr.h)
- [C API tinylid](https://raw.githubusercontent.com/dkaraush/tinyasr/main/include/tinylid.h)
- [Карточка TinyASR и лицензия моделей](https://huggingface.co/TelegramMessenger/TinyASR)
