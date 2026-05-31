if !object_exists("Transport") {
    next_script("test_mission1state4_fail.rhai");
} else if distance_to_point("Transport", 100.0, 50.0) >= 0.0
        && distance_to_point("Transport", 100.0, 50.0) < 15.0 {
    next_script("test_mission1state4_success.rhai");
} else {
    let nearest = nearest_hostile("Transport");

    next_script("test_mission1state4.rhai");
    if nearest != "" && distance_between("Transport", nearest) >= 0.0
            && distance_between("Transport", nearest) < 12.0 {
        pause(1000);
    } else {
        pause(4000);
    }
}
