log("init: start");

let player = world.spawn_entity();
world.add_component(player, "Name");
world.set_component(player, "Name", #{ name: "Player" });
world.add_component(player, "Position");
world.set_component(player, "Position", #{ x: 120.0, y: 180.0 });
world.add_component(player, "Health");
world.set_component(player, "Health", #{ hp: 10, max: 10 });
world.add_component(player, "VeryLongComponentNameWithAGreatLengthAndLotsOfCharacters");
world.set_component(player, "VeryLongComponentNameWithAGreatLengthAndLotsOfCharacters", #{ foobar: true });

let enemy = world.spawn_entity();
world.add_component(enemy, "Name");
world.set_component(enemy, "Name", #{ name: "Enemy" });
world.add_component(enemy, "Position");
world.set_component(enemy, "Position", #{ x: 520.0, y: 260.0 });
world.add_component(enemy, "Health");
world.set_component(enemy, "Health", #{ hp: 6, max: 6 });

log("init: spawned " + (world.entities().len()).to_string() + " entities");
