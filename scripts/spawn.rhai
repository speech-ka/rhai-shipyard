let e = world.spawn_entity();
world.add_component(e, "Name");
world.set_component(e, "Name", #{ name: "Spawned" });
world.add_component(e, "Position");
world.set_component(e, "Position", #{ x: 320.0, y: 120.0 });
world.add_component(e, "Health");
world.set_component(e, "Health", #{ hp: 3, max: 3 });
last_spawned = e;
log("spawn: created entity " + e.to_string());