use std::any::{Any, TypeId};

use inventory;
use quicksilver::Quicksilver;
use quicksilver::reflections::{ValueReflection, reflect};
use shipyard::{AllStoragesViewMut, Component, EntityId, Get, View, ViewMut};

use crate::components::{Health, Name, Position, VeryLongComponentNameWithAGreatLengthAndLotsOfCharacters};

pub struct ComponentVTable {
    pub type_id: TypeId,
    pub name: &'static str,
    pub insert_default: fn(&mut AllStoragesViewMut, EntityId),
    pub insert: fn(&mut AllStoragesViewMut, EntityId, Box<dyn Any>),
    pub remove: fn(&mut AllStoragesViewMut, EntityId),
    pub has: fn(&AllStoragesViewMut, EntityId) -> bool,
    pub draw: fn(&mut AllStoragesViewMut, EntityId, &mut dyn FnMut(&mut ValueReflection)),
}

impl std::fmt::Debug for ComponentVTable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ComponentVTable")
            .field("type_id", &self.type_id)
            .field("name", &self.name)
            .finish()
    }
}

const fn make_vtable<T: Component + Quicksilver + Default + Send + Sync + 'static>() -> ComponentVTable {
    ComponentVTable {
        type_id: TypeId::of::<T>(),
        name: std::any::type_name::<T>(),
        insert: |all, e, c| {
            let c = *c.downcast::<T>().expect("Wrong type");
            all.add_component(e, c);
        },
        insert_default: |all, e| {
            all.add_component(e, T::default());
        },
        remove: |all, e| {
            all.delete_component::<T>(e);
        },
        has: |all, e| {
            if let Ok(v) = all.borrow::<View<T>>() {
                v.get(e).is_ok()
            } else {
                false
            }
        },
        draw: |all, e, draw_fn| {
            if let Ok(mut vm) = all.borrow::<ViewMut<T>>()
                && let Ok(mut c) = (&mut vm).get(e)
            {
                draw_fn(&mut reflect(&mut *c));
            }
        },
    }
}

pub fn find_vtable(name: &str) -> Option<&'static ComponentVTable> {
    if let Some(vt) = inventory::iter::<ComponentVTable>()
        .find(|v| v.name == name || v.name.rsplit("::").next() == Some(name))
    {
        return Some(vt);
    }
    inventory::iter::<ComponentVTable>().find(|v| v.name.contains(name))
}

pub fn search_vtables(query: &str) -> Vec<&'static ComponentVTable> {
    let query = query.to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }
    inventory::iter::<ComponentVTable>()
        .filter(|vtable| vtable.name.to_lowercase().contains(&query))
        .collect()
}

inventory::collect!(ComponentVTable);

inventory::submit!(make_vtable::<Name>());
inventory::submit!(make_vtable::<Health>());
inventory::submit!(make_vtable::<Position>());
inventory::submit!(make_vtable::<VeryLongComponentNameWithAGreatLengthAndLotsOfCharacters>());