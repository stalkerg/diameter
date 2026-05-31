let pirates_left = object_count("Pirate", "Enemy");

if pirates_left > 0 {
    show_dialog(
        "Well done! You deliver it.\nSome pirates still escaped.",
        "lucas",
        true,
        false,
        false,
        "test_mission1d4_ok.rhai",
        "",
        ""
    );
} else if (object_hp("Transport") >= 0.0 && object_hp("Transport") < 10.0)
        || (object_shield("Transport") >= 0.0 && object_shield("Transport") < 25.0) {
    show_dialog(
        "Well done! You deliver it.\nThat transport barely survived.",
        "lucas",
        true,
        false,
        false,
        "test_mission1d4_ok.rhai",
        "",
        ""
    );
} else {
    show_dialog(
        "Well done! You deliver it.\nYou first mission end now.",
        "lucas",
        true,
        false,
        false,
        "test_mission1d4_ok.rhai",
        "",
        ""
    );
}
