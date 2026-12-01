for e in world.entities() {
    if world.has_component(e, "Position") {
        let p = world.get_component(e, "Position");
        p.x += 0.8;
        if p.x > 760.0 {
            p.x = 20.0;
        }
        world.set_component(e, "Position", p);
    }

    if world.has_component(e, "Health") {
        let h = world.get_component(e, "Health");
        if h.hp > 1 {
            h.hp -= 0;
        }
        world.set_component(e, "Health", h);
    }
}

let count = world.entities().len();
log("update: entities=" + count.to_string());