log("query: start");
log("query: count=" + world.entities().len().to_string());
for e in world.entities() {
    log("  loop e=" + e.to_string());
    let names = world.component_names(e);
    log("  names ok");
    let line = "entity " + e.to_string() + " components=" + names.to_string();
    log(line);

    if world.has_component(e, "Name") {
        let n = world.get_component(e, "Name");
        log("  name=" + n.name);
    }
    if world.has_component(e, "Health") {
        let h = world.get_component(e, "Health");
        log("  hp=" + h.hp.to_string() + "/" + h.max.to_string());
    }
    if world.has_component(e, "VeryLongComponentNameWithAGreatLengthAndLotsOfCharacters") {
        let v = world.get_component(e, "VeryLongComponentNameWithAGreatLengthAndLotsOfCharacters");
        log("  foobar=" + v.foobar.to_string());
    }
}
log("query: done");