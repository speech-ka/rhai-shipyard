#![feature(const_type_name)]

mod components;
mod ecs;
mod reflection;
mod vtable;

use macroquad::prelude::*;
use rhai::{Engine, Scope};
use shipyard::World;
use std::cell::RefCell;
use std::rc::Rc;

use crate::ecs::{EcsWorld, register_ecs};
use crate::vtable::find_vtable;

#[macroquad::main("PoC")]
async fn main() {
    let world = Rc::new(RefCell::new(World::new()));

    let mut engine = Engine::new();
    register_ecs(&mut engine);

    let ecs = EcsWorld {
        inner: world.clone(),
    };
    let mut scope = Scope::new();
    scope.push("world", ecs.clone());
    scope.push("last_spawned", -1_i64);

    let init_script = std::fs::read_to_string("scripts/init.rhai").unwrap_or_default();
    let update_script = std::fs::read_to_string("scripts/update.rhai").unwrap_or_default();
    let query_script = std::fs::read_to_string("scripts/query.rhai").unwrap_or_default();
    let spawn_script = std::fs::read_to_string("scripts/spawn.rhai").unwrap_or_default();
    let despawn_script = std::fs::read_to_string("scripts/despawn.rhai").unwrap_or_default();

    if let Err(e) = engine.run_with_scope(&mut scope, &init_script) {
        println!("init script error: {}", e);
    }
    if let Err(e) = engine.run_with_scope(&mut scope, &query_script) {
        println!("query script error: {}", e);
    }
    if let Err(e) = engine.run_with_scope(&mut scope, &spawn_script) {
        println!("spawn script error: {}", e);
    }
    if let Err(e) = engine.run_with_scope(&mut scope, &despawn_script) {
        println!("despawn script error: {}", e);
    }

    loop {
        if is_key_pressed(KeyCode::Space) {
            if let Err(e) = engine.run_with_scope(&mut scope, &query_script) {
                println!("query script error: {}", e);
            }
        }
        if is_key_pressed(KeyCode::S) {
            if let Err(e) = engine.run_with_scope(&mut scope, &spawn_script) {
                println!("spawn script error: {}", e);
            }
        }
        if is_key_pressed(KeyCode::D) {
            if let Err(e) = engine.run_with_scope(&mut scope, &despawn_script) {
                println!("despawn script error: {}", e);
            }
        }

        if let Err(e) = engine.run_with_scope(&mut scope, &update_script) {
            println!("update script error: {}", e);
        }

        clear_background(BLACK);

        {
            let w = world.borrow();
            let mut all = w.borrow::<shipyard::AllStoragesViewMut>().unwrap();
            let entities: Vec<shipyard::EntityId> = {
                let ev = all.borrow::<shipyard::EntitiesView>().unwrap();
                ev.iter().collect()
            };
            for e in entities {
                let mut px = 0.0f32;
                let mut py = 0.0f32;
                let mut name = String::new();
                let mut hp = 0i32;
                let mut max = 1i32;

                if let Some(vt) = find_vtable("Position") {
                    let mut r = rhai::Dynamic::UNIT;
                    (vt.draw)(&mut all, e, &mut |vr| {
                        r = crate::reflection::refl_to_dynamic(vr);
                    });
                    if let Ok(m) = r.as_map_ref() {
                        if let Some(v) = m.get("x") {
                            if let Ok(f) = v.as_float() {
                                px = f as f32;
                            }
                        }
                        if let Some(v) = m.get("y") {
                            if let Ok(f) = v.as_float() {
                                py = f as f32;
                            }
                        }
                    }
                }

                if let Some(vt) = find_vtable("Name") {
                    let mut r = rhai::Dynamic::UNIT;
                    (vt.draw)(&mut all, e, &mut |vr| {
                        r = crate::reflection::refl_to_dynamic(vr);
                    });
                    if let Ok(m) = r.as_map_ref() {
                        if let Some(v) = m.get("name") {
                            if let Ok(s) = v.clone().into_string() {
                                name = s;
                            }
                        }
                    }
                }

                if let Some(vt) = find_vtable("Health") {
                    let mut r = rhai::Dynamic::UNIT;
                    (vt.draw)(&mut all, e, &mut |vr| {
                        r = crate::reflection::refl_to_dynamic(vr);
                    });
                    if let Ok(m) = r.as_map_ref() {
                        if let Some(v) = m.get("hp") {
                            if let Ok(i) = v.as_int() {
                                hp = i as i32;
                            }
                        }
                        if let Some(v) = m.get("max") {
                            if let Ok(i) = v.as_int() {
                                max = i as i32;
                            }
                        }
                    }
                }

                let ratio = if max > 0 { hp as f32 / max as f32 } else { 0.0 };
                let color = Color::new(1.0 - ratio, ratio, 0.2, 1.0);
                draw_circle(px, py, 12.0, color);
                draw_text(&name, px + 15.0, py, 20.0, WHITE);
            }
        }

        draw_text("Space: query log | S: spawn | D: despawn", 20.0, 20.0, 20.0, WHITE);
        draw_text("Entities move right and wrap around", 20.0, 45.0, 20.0, GRAY);

        next_frame().await;
    }
}