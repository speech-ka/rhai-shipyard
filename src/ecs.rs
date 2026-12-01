use std::cell::RefCell;
use std::rc::Rc;

use rhai::{Array, Dynamic, Engine};
use shipyard::{AllStoragesViewMut, Component, EntitiesView, EntityId, Get, ViewMut, World};

use crate::reflection::{dynamic_to_refl, refl_to_dynamic};
use crate::vtable::{ComponentVTable, find_vtable};

#[derive(Clone)]
pub struct EcsWorld {
    pub inner: Rc<RefCell<World>>,
}

pub fn register_ecs(engine: &mut Engine) {
    engine.register_fn("log", |msg: &str| {
        println!("{}", msg);
    });
    engine.register_type::<EcsWorld>();

    engine.register_fn("spawn_entity", |w: &mut EcsWorld| -> i64 {
        let mut world = w.inner.borrow_mut();
        let e = world.add_entity(());
        e.inner() as i64
    });

    engine.register_fn("despawn", |w: &mut EcsWorld, e: i64| -> bool {
        let mut world = w.inner.borrow_mut();
        let eid = EntityId::from_inner(e as u64).unwrap();
        world.delete_entity(eid)
    });

    engine.register_fn("is_alive", |w: &mut EcsWorld, e: i64| -> bool {
        let mut world = w.inner.borrow_mut();
        let eid = EntityId::from_inner(e as u64).unwrap();
        world.is_entity_alive(eid)
    });

    engine.register_fn("add_component", |w: &mut EcsWorld, e: i64, name: &str| {
        if let Some(vt) = find_vtable(name) {
            let mut world = w.inner.borrow_mut();
            let mut all = world.borrow::<AllStoragesViewMut>().unwrap();
            let eid = EntityId::from_inner(e as u64).unwrap();
            (vt.insert_default)(&mut all, eid);
        }
    });

    engine.register_fn("remove_component", |w: &mut EcsWorld, e: i64, name: &str| {
        if let Some(vt) = find_vtable(name) {
            let mut world = w.inner.borrow_mut();
            let mut all = world.borrow::<AllStoragesViewMut>().unwrap();
            let eid = EntityId::from_inner(e as u64).unwrap();
            (vt.remove)(&mut all, eid);
        }
    });

    engine.register_fn("has_component", |w: &mut EcsWorld, e: i64, name: &str| -> bool {
        if let Some(vt) = find_vtable(name) {
            let mut world = w.inner.borrow_mut();
            let mut all = world.borrow::<AllStoragesViewMut>().unwrap();
            let eid = EntityId::from_inner(e as u64).unwrap();
            (vt.has)(&all, eid)
        } else {
            false
        }
    });

    engine.register_fn("component_names", |w: &mut EcsWorld, e: i64| -> Array {
        let mut world = w.inner.borrow_mut();
        let mut all = world.borrow::<AllStoragesViewMut>().unwrap();
        let eid = EntityId::from_inner(e as u64).unwrap();
        let mut arr = Array::new();
        for vt in inventory::iter::<ComponentVTable>() {
            if (vt.has)(&all, eid) {
                arr.push(Dynamic::from(vt.name.to_string()));
            }
        }
        arr
    });

    engine.register_fn("get_component", |w: &mut EcsWorld, e: i64, name: &str| -> Dynamic {
        if let Some(vt) = find_vtable(name) {
            let mut world = w.inner.borrow_mut();
            let mut all = world.borrow::<AllStoragesViewMut>().unwrap();
            let eid = EntityId::from_inner(e as u64).unwrap();
            let mut result = Dynamic::UNIT;
            (vt.draw)(&mut all, eid, &mut |vr| {
                result = refl_to_dynamic(vr);
            });
            result
        } else {
            Dynamic::UNIT
        }
    });

    engine.register_fn("set_component", |w: &mut EcsWorld, e: i64, name: &str, value: Dynamic| {
        if let Some(vt) = find_vtable(name) {
            let mut world = w.inner.borrow_mut();
            let mut all = world.borrow::<AllStoragesViewMut>().unwrap();
            let eid = EntityId::from_inner(e as u64).unwrap();
            if (vt.has)(&all, eid) {
                (vt.draw)(&mut all, eid, &mut |vr| {
                    dynamic_to_refl(vr, value.clone());
                });
            } else {
                (vt.insert_default)(&mut all, eid);
                (vt.draw)(&mut all, eid, &mut |vr| {
                    dynamic_to_refl(vr, value.clone());
                });
            }
        }
    });

    engine.register_fn("entities", |w: &mut EcsWorld| -> Array {
        let mut world = w.inner.borrow_mut();
        let mut all = world.borrow::<AllStoragesViewMut>().unwrap();
        let ev = all.borrow::<EntitiesView>().unwrap();
        let mut arr = Array::new();
        for e in ev.iter() {
            arr.push(Dynamic::from(e.inner() as i64));
        }
        arr
    });
}