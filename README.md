# Depgraph

Граф зависимостей пакетов Ubuntu (Rust, apt).
Практическая работа № 2 по конфигурационному управлению, вариант 10.

## Описание

Строит граф зависимостей пакетов Ubuntu или тестового репозитория,
сохраняет изображение PNG. Поддерживает обратные зависимости и ASCII-дерево.

Выполнены этапы 1–5.

## Функции

- Разбор коротких и длинных параметров; для длинных поддерживается `--name=value`.
- Сообщения об ошибках: неизвестный или повторный параметр, отсутствие значения,
  пустая строка, недопустимый режим, неверный URL или отсутствующий файл.
- Вывод всех параметров в формате `ключ=значение`.
- Чтение `Packages.gz` напрямую по HTTP, три попытки загрузки при ошибке.
- Разбор `Package`, `Depends`, `Pre-Depends` и строк продолжения.
- BFS без рекурсии; общие зависимости посещаются один раз, циклы допустимы.
- Фильтр исключает пакеты, содержащие подстроку, и пути через них.
  Регистр учитывается; исключение начального пакета считается ошибкой.
- Чтение тестового файла; неверная строка сопровождается её номером.
- `--reverse` выводит прямые и транзитивные обратные зависимости тем же BFS
  по инвертированным рёбрам. Сам выбранный пакет в список не включается.
- Сохранение PlantUML и PNG со всеми связями между посещёнными узлами.
- ASCII-дерево показывает первый путь BFS к каждому узлу, без повторов.
  Поэтому в дереве меньше связей, чем в графе с циклами и общими зависимостями.

## Настройки

Параметры командной строки:

- `-p`, `--package NAME` — имя пакета (обязательно)
- `-r`, `--repo URL_OR_PATH` — адрес репозитория или тестовый файл (обязательно)
- `-t`, `--test-mode MODE` — `url` или `file`, по умолчанию `url`
- `-o`, `--output PATH` — файл изображения, по умолчанию `graph.png`
- `-a`, `--ascii-tree MODE` — `on` или `off`, по умолчанию `off`
- `-f`, `--filter TEXT` — исключаемая подстрока; без параметра фильтра нет
- `-h`, `--help` — справка
- `--reverse` — вывод обратных зависимостей

## Репозиторий Ubuntu

Используются Ubuntu 24.04 (`noble`), архитектура `amd64`, компоненты `main`
и `universe`. URL должен вести на корень репозитория с этими индексами;
завершающий `/` необязателен. Другие дистрибутивы не настраиваются.

Информация берётся из файлов индекса. Менеджеры пакетов и библиотеки
получения зависимостей не вызываются. `ureq` отвечает за HTTP, `flate2` — за gzip.
Ограничения версий отбрасываются, альтернативы через `|` включаются все.
`Recommends`, `Suggests` и разрешение виртуальных пакетов через `Provides`
не поддерживаются. Результат описывает индекс, а не точный план установки apt.

## Тестовый репозиторий

Текстовый файл, по одному пакету в строке:

```text
# A зависит от B и C
A: B C
B: D
C: D
D:
```

Имена — заглавные латинские буквы. Пустые строки и строки с `#` в начале
пропускаются. Пакет, упомянутый только справа, считается узлом без зависимостей.

## Запуск

Требуется Rust с Cargo.

```sh
cargo build --release --locked
cargo test --locked
./run.sh
```

`run.sh` собирает проект и запускает пример. Справка:

```sh
./target/release/depgraph --help
```

Для визуализации и её тестов нужна команда `plantuml` в PATH и Java.
Для некоторых установок PlantUML требуется Graphviz. Можно установить
системный пакет или обёртку над `java -Djava.awt.headless=true -jar plantuml.jar`.
В имени изображения обязательно расширение `.png`. Рядом сохраняется `.puml`.
Ошибки запуска PlantUML, диаграммы и записи файла возвращают ненулевой код.
Режим `--reverse` выводит только список и изображение не создаёт.

## Примеры

Порядок пакетов после строк с параметрами:

```sh
./target/release/depgraph -p A -r tests/fixtures/diamond.txt -t file
# A, B, C, D — общая зависимость D посещена один раз
./target/release/depgraph -p A -r tests/fixtures/cycle.txt -t file
# A, B — цикл не зацикливает обход
./target/release/depgraph -p A -r tests/fixtures/filter.txt -t file -f AB
# A — пакеты с подстрокой AB исключены
```

Обратные зависимости:

```sh
./target/release/depgraph -p D -r tests/fixtures/diamond.txt -t file --reverse
# B, C, A
./target/release/depgraph -p A -r tests/fixtures/cycle.txt -t file --reverse
# B
./target/release/depgraph -p A -r tests/fixtures/diamond.txt -t file --reverse
# Обратных зависимостей нет; список пуст.
```

Визуализация трёх пакетов:

```sh
mkdir -p output
./target/release/depgraph -p curl -r https://archive.ubuntu.com/ubuntu/ -o output/curl.png -a on
./target/release/depgraph -p gzip -r https://archive.ubuntu.com/ubuntu/ -o output/gzip.png -a on
./target/release/depgraph -p zlib1g -r https://archive.ubuntu.com/ubuntu/ -o output/zlib1g.png -a on
```

Стрелка `A --> B` означает, что A зависит от B. Фильтр действует и на граф.
Исходники трёх диаграмм, вывод `apt-cache dotty` и объяснение различий находятся
в [examples/README.md](examples/README.md). Для штатного изображения в Ubuntu:

```sh
apt-get update
apt-cache dotty curl > curl.dot
dot -Tpng curl.dot -o curl-apt.png
```

Повторить для gzip и zlib1g. На другой ОС можно использовать контейнер Ubuntu.
PNG не хранятся в Git: по требованиям в репозитории не должно быть бинарных файлов.

Ошибки (сообщения выводятся в stderr, код выхода — 1):

```sh
# Не указан пакет
./target/release/depgraph --repo https://example.com/
# Неверный адрес репозитория
./target/release/depgraph -p curl -r ftp://example.com/
# Неверный тестовый режим
./target/release/depgraph -p curl -r https://example.com/ -t auto
# Пустое имя изображения
./target/release/depgraph -p curl -r https://example.com/ -o ''
# Неверный режим дерева
./target/release/depgraph -p curl -r https://example.com/ -a yes
# Пустой фильтр
./target/release/depgraph -p curl -r https://example.com/ -f ''
```

```sh
# Пакет отсутствует
./target/release/depgraph -p Z -r tests/fixtures/leaf.txt -t file
# Некорректная строка тестового файла
./target/release/depgraph -p A -r tests/fixtures/invalid.txt -t file
```


## Защита этапов 4 и 5

### Этап 4. Обратные зависимости

[Снимок этапа 4](https://github.com/Goshadze/ikbo-pr2-variant10/tree/88944772b21ab813d3e7a81d0d5c2ada2584f259)
содержит обратный обход и запускается без PlantUML и сети после сборки.
Распакуй его в отдельный каталог, чтобы оставить текущий checkout на `main`.
Команды ниже выполняются из корня репозитория в fish.

```fish
set stage4 (mktemp -d)
git archive 88944772b21ab813d3e7a81d0d5c2ada2584f259 | tar -x -C "$stage4"
pushd "$stage4"
cargo build --release --locked
cargo test --locked

./target/release/depgraph -p D -r tests/fixtures/diamond.txt -t file --reverse
./target/release/depgraph -p A -r tests/fixtures/cycle.txt -t file --reverse
./target/release/depgraph -p A -r tests/fixtures/diamond.txt -t file --reverse
./target/release/depgraph -p D -r tests/fixtures/diamond.txt -t file --reverse -f B
popd
```

1. В ромбе для `D` получишь `B, C, A` по одному пакету на строку после настроек.
   `B` и `C` зависят напрямую, `A` — через оба пакета.
2. В цикле `A ↔ B` запрос для `A` выводит только `B`. Обход завершается,
   исходный пакет исключён из списка.
3. Для `A` в ромбе после настроек список пуст, код выхода 0.
4. С фильтром `B` для `D` остаются `C, A`. Путь к `A` через `C` сохраняется.

В [src/graph.rs](src/graph.rs) покажи `reversed` и `traverse`.
Инверсия превращает ребро «пакет → зависимость» в «зависимость → пакет».
Далее работает тот же BFS с очередью `VecDeque` и множеством посещённых узлов.
[Исправленный этап 3](https://github.com/Goshadze/ikbo-pr2-variant10/tree/0619b8445626154be3ce4c3861ddee49e602ea4e)
можно открыть, если попросят показать исходный прямой обход.

### Этап 5. Визуализация

Вернись в корень проекта на `main`. Проверь PlantUML и запусти офлайн-пример.

```fish
plantuml -version
cargo test --locked
cargo build --release --locked
mkdir -p output
./target/release/depgraph -p A -r tests/fixtures/diamond.txt -t file -o output/diamond.png -a on
```

Открой `output/diamond.png` и покажи `output/diamond.puml`. В PNG должны быть
обе стрелки к `D`, из `B` и из `C`. В ASCII-дереве `D` появляется только
под `B`, первым найденным родителем. Затем запусти три команды визуализации
выше для `curl`, `gzip` и `zlib1g`. Для каждого пакета покажи PNG, PlantUML
и дерево в терминале. Эти три запуска требуют доступа к архиву Ubuntu.

Для сравнения построй штатные PNG из сохранённого вывода `apt-cache dotty`
(нужен именно Graphviz):

```fish
for package in curl gzip zlib1g
    dot -Tpng "examples/$package.dot" -o "output/$package-apt.png"
end
```

В [examples/README.md](examples/README.md) есть результаты сравнения и команды
для повторного получения DOT на Ubuntu. Покажи совпадение прямых обязательных
зависимостей и различие на `gzip → zutils`: штатный граф рисует конфликт,
а depgraph строит рёбра только из `Depends` и `Pre-Depends`. Для показа без сети
заранее подготовь шесть PNG или сгенерируй PNG depgraph из `examples/*.puml`.
