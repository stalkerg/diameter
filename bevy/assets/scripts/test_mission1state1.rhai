if (player_exists() && object_exists("Transport") && object_in_rect("Player", -260, -230, -20, -5)) {
    if (player_hp() >= 0.0 && player_hp() < 10.0) || (player_shield() >= 0.0 && player_shield() < 35.0) {
        show_dialog(
            "Following you. Consider i'm not fast.\nYou look damaged already, commander.",
            "noface",
            true,
            false,
            false,
            "test_mission1d2_ok.rhai",
            "",
            ""
        );
    } else {
        show_dialog(
            "Following you. Consider i'm not fast.",
            "noface",
            true,
            false,
            false,
            "test_mission1d2_ok.rhai",
            "",
            ""
        );
    }

    order_follow("Transport", "Player");
} else {
    next_script("test_mission1state1.rhai");
    pause(1000);
}
