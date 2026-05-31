# Архитектура оригинального C++ проекта (Diameter)

## Структура кода

- `src/gra/` — графика: `model.cpp` (рендер моделей), `model_init.cpp` (парсинг models.xml)
- `src/gra/2d/` — 2D GUI: `gui.cpp` / `gui.h` (меню на Guichan)
- `src/res/` — ресурсы: `3ds.cpp` (загрузка .3DS), `texture.cpp` (текстуры через SDL_image)
- `src/ai/` — ИИ: `gao.cpp` (основная логика кораблей и оружия)
- `src/phisic/` — физика: `pul.cpp` (снаряды), `roc.cpp` (ракеты), `ColObject.cpp` (столкновения)
- `src/wor/` — мир и физика игрока: `fiz.cpp` / `fiz.h` (PlayFizState — управление, тяга, вращение)
- `src/gui/` — UI
- `data/` — ассеты: `models/`, `texture/`, `sprites/`, `music/`

## Управление (src/wor/fiz.cpp + src/main.cpp)

**PlayFizState** (`fiz.h`) — структура состояния игрока:
- `rotation` / `to_rotation` — текущий и целевой угол поворота
- `now_power` — текущая тяга (0.0 .. 1.0)
- `speed` / `direction` — вектор скорости
- `send_only_cord` — флаг: если true, мышь только поворачивает (тяга = 0)

**SetToRot(inx, iny, options)** — ключевая функция:
```cpp
to_direction.x = (2.0 * inx) / winW - 1;  // нормализация к [-1, 1]
to_direction.y = (2.0 * iny) / winH - 1;
temp_d = to_direction.length();             // расстояние от центра экрана
to_rotation = acosf(to_direction.x / temp_d) * 180 / PI;
if (temp_d > 1) temp_d = 1;                // clamp к 1.0
if (send_only_cord)
    now_power = 0;
else
    now_power = temp_d;                     // тяга = расстояние от центра
```

**Ввод мыши (main.cpp):**
- Правая кнопка зажата: `send_only_cord = false`, мышь управляет и поворотом, и тягой
- Правая кнопка отпущена: `send_only_cord = true`, мышь управляет только поворотом
- Левая кнопка: стрельба
- Движение мыши: всегда обновляет направление и тягу

**Ввод клавиатуры (main.cpp):**
- W/UP: `now_power = 1.0` (полная тяга)
- A/LEFT, D/RIGHT: вращение
- Q/E: стрейф
- CTRL: стрельба
- 1/2: выбор оружия
- ESC: меню

## Меню (src/gra/2d/gui.cpp)

Используется **Guichan** — лёгкая GUI-библиотека для SDL.

**Кнопки главного меню:**
- "Start Arena" (`b_StartGame`)
- "Start Mission" (`b_StartMission`)
- "Options" (`b_Option`)
- "Credits" (`b_Credits`)
- "Exit Game" (`b_ExitGame`)

**Ассеты кнопок** (`data/texture/gui/eng/main/`):
- `start.png` / `start-.png` (hover) — 400x50
- `new.png` / `new-.png` — 400x50
- `quit.png` / `quit-.png` — 400x50
- `options.png` / `options-.png` — 400x50
- `credits.png` / `credits-.png` — 400x50
- `resume.png` / `resume-.png` — 400x50
- `return.png` / `return-.png` — 400x50
- `logo.png` / `logo-.png` — 500x500 (логотип с анимацией)

**Шрифты** (`data/fonts/`):
- `rpgfont_thinner_noshadow.png` — основной шрифт
- `font-blue-test.png` — синий шрифт
- `font-gold-test.png` — золотой шрифт (кнопки)

**Курсор/HUD** (`data/texture/gui/curs/`):
- `center2.png` — курсор прицела
- `ring.png` — кольцо энергии
- `weapons/laser.png`, `weapons/plasma.png`, `weapons/rocket.png` — индикаторы оружия

## 3 типа оружия (TypeGun)

1. **Plasma Gun (PulsGun)** — спрайт-билборд `Cloud5` (оранжевый шар), сферический коллайдер, cooldown 0.4с, урон 10, скорость 15
2. **Laser (Liser)** — спрайт-билборд `Liser1` (зелёный стержень), линейный коллайдер, cooldown 0.2с, урон 4, скорость 25
3. **Rocket** — 3D модель (rocket1/rocket2), самонаводящаяся, выхлоп-частицы, cooldown 1.0с, урон 15, скорость 5+

## Рендер снарядов (слои)

1. 3D модель (если есть)
2. Спрайт с аддитивным блендингом + fade
3. Частицы

## Текстурный конвейер

SDL_image (top-to-bottom) -> gluBuild2DMipmaps (bottom-to-top) = неявный V-flip

## Конфигурация моделей

`models.xml` задаёт:
- RT — rotation
- ScaleRadius
- CD — offset
- Материалы

## Конфигурация игры

`~/.diameter.xml`:
- Разрешение, полный экран
- Звук (буфер)
- Язык (eng/rus)
- Ввод (мышь вкл/выкл)
