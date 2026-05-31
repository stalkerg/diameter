if player_weapon() == "Rocket" {
    show_dialog(
        "Fly to little gas cloud to find transport\ntractor and deliver it safe and sound\nto coords 100,50. Save your rockets for\npirate zondes when they close in.",
        "lucas",
        true,
        false,
        false,
        "test_mission1d1_ok.rhai",
        "",
        ""
    );
} else if player_weapon() == "Laser" {
    show_dialog(
        "Fly to little gas cloud to find transport\ntractor and deliver it safe and sound\nto coords 100,50. Your laser is fast,\nso keep the pirates at range.",
        "lucas",
        true,
        false,
        false,
        "test_mission1d1_ok.rhai",
        "",
        ""
    );
} else {
    show_dialog(
        "Fly to little gas cloud to find transport\ntractor and deliver it safe and sound\nto coords 100,50. Be careful - pirate\nzondes could attack you",
        "lucas",
        true,
        false,
        false,
        "test_mission1d1_ok.rhai",
        "",
        ""
    );
}
