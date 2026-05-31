fn spawn_attacker(name, x, y) {
    let ship = new_ship();
    set_ship_kind(ship, "Ship1");
    set_team(ship, "Enemy");
    set_name(ship, name);
    set_position(ship, x, y);
    set_weapon(ship, "Laser");
    set_shield(ship, 30.0, 30.0, 0.5);
    set_health(ship, 10.0, 10.0);
    set_energy(ship, 100.0, 100.0, 0.6);
    set_movement(ship, 14.0, 1.0, 2.6179938);
    spawn_ship(ship);
}

spawn_attacker("Pirate1", -200.0, 100.0);
spawn_attacker("Pirate2", -205.0, 100.0);
spawn_attacker("Pirate3", -210.0, 100.0);
spawn_attacker("Pirate4", -215.0, 100.0);

order_attack("Pirate1", "Transport");
order_attack("Pirate2", "Transport");
order_attack("Pirate3", "Transport");
order_attack("Pirate4", "Transport");

next_script("test_mission1state3.rhai");
pause(5000);
