if last_spawned >= 0 {
    if world.is_alive(last_spawned) {
        world.despawn(last_spawned);
        log("despawn: removed entity " + last_spawned.to_string());
    } else {
        log("despawn: entity already dead");
    }
    last_spawned = -1;
} else {
    log("despawn: no tracked entity");
}