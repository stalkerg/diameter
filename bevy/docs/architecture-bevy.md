# Архитектура Bevy проекта (Diameter)

## Текущее состояние

- Корабли: GLB модели загружаемые через `SceneRoot` + `AssetServer`
  - Fighter -> `models/ships/fighter.glb#Scene0`
  - Interceptor -> `models/ships/interceptor.glb#Scene0`
  - Gunship -> `models/ships/gunship.glb#Scene0`
  - Freighter -> `models/ships/freighter.glb#Scene0`
- Снаряды: placeholder Sphere/Cuboid меши (временно)
- 2 типа оружия: Plasma, Laser
- Управление: мышь управляет направлением, правая кнопка — тяга пропорциональна расстоянию курсора от центра экрана (как в оригинале)
- Меню: image-based кнопки из оригинальных текстур (start.png, new.png, quit.png и т.д.)
- Пауза: image-based кнопки (resume.png, return.png)

## Планируемое

- `WeaponKind::Plasma` — quad-билборд с текстурой Cloud4.jpg, сферический коллайдер
- `WeaponKind::Laser` — quad-билборд с текстурой Liser1.jpg, линейный коллайдер
- `WeaponKind::Rocket` — SceneRoot GLB (rocket1/rocket2), самонаводящаяся, частицы выхлопа
- HUD курсор с кольцом энергии (как в оригинале)

## Структура модулей

- `src/ship/` — определение кораблей, spawn_ship(), ShipKind, ShipConfig
- `src/combat/` — оружие, снаряды, урон
- `src/movement/` — физика движения, коллизии
- `src/level/` — арена, миссия, скриптовый движок (Rhai)
- `src/ai/` — поведение AI (атака, следование)
- `src/player/` — ввод игрока (клавиатура + мышь с distance-based thrust)
- `src/ui/` — HUD, главное меню (image-based), пауза (image-based), диалоги
- `src/vfx/` — частицы, звёздное поле
- `src/audio.rs` — звук
- `src/camera.rs` — камера (3D перспектива, следование за игроком)

## Ассеты

- `assets/models/ships/` — GLB модели кораблей (fighter, interceptor, gunship, freighter)
- `assets/models/rockets/` — GLB модели ракет (rocket1, rocket2)
- `assets/textures/gui/logo.png` — логотип (500x128)
- `assets/textures/gui/menu/` — кнопки меню (400x50, с hover-вариантами суффикс `-`)
- `assets/textures/gui/portraits/` — портреты персонажей (lucas, magnaguard)
- `assets/audio/music/` — фоновая музыка
- `assets/audio/sfx/` — звуковые эффекты
- `assets/scripts/` — Rhai скрипты миссий
