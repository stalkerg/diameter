if player_kills() > 0 {
    show_dialog(
        "Oh shit - they explode it!\nStill, you took some of them with you.",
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
        "Oh shit - they explode it!\nYour fucking sun of beach!",
        "lucas",
        true,
        false,
        false,
        "test_mission1d4_ok.rhai",
        "",
        ""
    );
}
