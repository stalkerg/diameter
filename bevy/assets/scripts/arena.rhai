if !player_exists() {
    next_script("arena.rhai");
    pause(5000);
} else {
    let enemies = object_count_by_faction("Enemy");
    let nearest = nearest_hostile("Player");

    if enemies >= 4 {
        next_script("arena.rhai");
        pause(5000);
    } else if nearest != "" && distance_between("Player", nearest) >= 0.0
            && distance_between("Player", nearest) < 8.0 {
        next_script("arena.rhai");
        pause(8000);
    } else {
        let ship = new_ship();
        let roll = random(30);
        let hp = player_hp();
        let shield = player_shield();
        let kills = player_kills();
        let weapon = player_weapon_id();

        let low_status = (hp >= 0.0 && hp < 8.0) || (shield >= 0.0 && shield < 20.0);
        let high_threat = kills >= 6 || weapon == 3;

        set_faction(ship, "Enemy");

        if low_status {
            set_ship_kind(ship, "Ship1");
            let name = unique_name("DragonFly");
            set_name(ship, name);
            set_weapon(ship, "2");
            set_shield(ship, 20.0, 20.0, 0.5);
            set_health(ship, 8.0, 8.0);
            set_energy(ship, 100.0, 100.0, 0.6);
            set_movement(ship, 13.0, 1.0, 2.6179938);
            set_position(ship, random(200) - 100, random(200) - 100);
            spawn_ship(ship);
            order_attack(name, "Player");
        } else if high_threat && roll >= 12 {
            set_ship_kind(ship, "Ship4");
            let name = unique_name("DarkBomb");
            set_name(ship, name);
            set_weapon(ship, "1");
            set_shield(ship, 90.0, 90.0, 0.5);
            set_health(ship, 24.0, 24.0);
            set_energy(ship, 120.0, 120.0, 0.6);
            set_movement(ship, 26.0, 2.2, 1.2217305);
            set_position(ship, random(200) - 100, random(200) - 100);
            spawn_ship(ship);
            order_attack(name, "Player");
        } else if roll < 10 {
            set_ship_kind(ship, "Ship2");
            let name = unique_name("BlackWar");
            set_name(ship, name);
            set_weapon(ship, "1");
            set_shield(ship, 50.0, 50.0, 0.5);
            set_health(ship, 20.0, 20.0);
            set_energy(ship, 100.0, 100.0, 0.6);
            set_movement(ship, 20.0, 2.0, 0.9599311);
            set_position(ship, random(200) - 100, random(200) - 100);
            spawn_ship(ship);
            order_attack(name, "Player");
        } else if roll < 25 {
            set_ship_kind(ship, "Ship1");
            let name = unique_name("DragonFly");
            set_name(ship, name);
            set_weapon(ship, "2");
            set_shield(ship, 30.0, 30.0, 0.5);
            set_health(ship, 10.0, 10.0);
            set_energy(ship, 100.0, 100.0, 0.6);
            set_movement(ship, 14.0, 1.0, 2.6179938);
            set_position(ship, random(200) - 100, random(200) - 100);
            spawn_ship(ship);
            order_attack(name, "Player");
        } else {
            set_ship_kind(ship, "Ship4");
            let name = unique_name("DarkBomb");
            set_name(ship, name);
            set_weapon(ship, "1");
            set_shield(ship, 80.0, 80.0, 0.5);
            set_health(ship, 20.0, 20.0);
            set_energy(ship, 100.0, 100.0, 0.6);
            set_movement(ship, 25.0, 2.0, 1.2217305);
            set_position(ship, random(200) - 100, random(200) - 100);
            spawn_ship(ship);
            order_attack(name, "Player");
        }

        next_script("arena.rhai");
        pause(15000);
    }
}
