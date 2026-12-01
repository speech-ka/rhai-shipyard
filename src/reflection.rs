use std::ops::Deref;
use std::ops::DerefMut;

use quicksilver::Type;
use quicksilver::reflections::ValueReflection;
use rhai::{Array, Dynamic, Map};

pub fn refl_to_dynamic(vr: &mut ValueReflection) -> Dynamic {
    match vr {
        ValueReflection::I32(r) => Dynamic::from(**r as i64),
        ValueReflection::U32(r) => Dynamic::from(**r as i64),
        ValueReflection::F32(r) => Dynamic::from(**r as f64),
        ValueReflection::I64(r) => Dynamic::from(**r),
        ValueReflection::U64(r) => Dynamic::from(**r as i64),
        ValueReflection::F64(r) => Dynamic::from(**r),
        ValueReflection::ISize(r) => Dynamic::from(**r as i64),
        ValueReflection::USize(r) => Dynamic::from(**r as i64),
        ValueReflection::Bool(r) => Dynamic::from(**r),
        ValueReflection::String(r) => Dynamic::from((**r).clone()),
        ValueReflection::Struct(s) => {
            let mut map = Map::new();
            for field in &mut s.fields {
                map.insert(field.name.into(), refl_to_dynamic(&mut field.value));
            }
            Dynamic::from_map(map)
        }
        ValueReflection::Vec(v) => {
            let mut arr = Array::new();
            for i in 0..v.len() {
                let mut elem = v.get(i);
                arr.push(refl_to_dynamic(&mut elem));
            }
            Dynamic::from_array(arr)
        }
        ValueReflection::Option(o) => {
            if let Some(mut inner) = o.get() {
                refl_to_dynamic(&mut inner)
            } else {
                Dynamic::UNIT
            }
        }
        ValueReflection::HashMap(hm) => {
            let mut map = Map::new();
            for mut entry in hm.get_elements() {
                let mut key_str = String::new();
                let mut val_dyn = Dynamic::UNIT;
                for field in &mut entry.fields {
                    if field.name == "key" {
                        key_str = value_to_string(&mut field.value);
                    } else if field.name == "value" {
                        val_dyn = refl_to_dynamic(&mut field.value);
                    }
                }
                map.insert(key_str.into(), val_dyn);
            }
            Dynamic::from_map(map)
        }
        ValueReflection::HashSet(hs) => {
            let mut arr = Array::new();
            for mut elem in hs.get_elements_ref() {
                arr.push(refl_to_dynamic(&mut elem));
            }
            Dynamic::from_array(arr)
        }
        ValueReflection::CEnum(ce) => Dynamic::from(*ce.val.deref() as i64),
        ValueReflection::RustEnum(re) => {
            let mut map = Map::new();
            map.insert("variant".into(), Dynamic::from(re.variant_name.to_string()));
            let mut fields = Map::new();
            for field in &mut re.fields {
                fields.insert(field.name.into(), refl_to_dynamic(&mut field.value));
            }
            map.insert("fields".into(), Dynamic::from_map(fields));
            Dynamic::from_map(map)
        }
        ValueReflection::Box(b) => refl_to_dynamic(&mut b.inner),
    }
}

fn value_to_string(vr: &mut ValueReflection) -> String {
    match vr {
        ValueReflection::String(r) => (**r).clone(),
        ValueReflection::I32(r) => r.deref().to_string(),
        ValueReflection::U32(r) => r.deref().to_string(),
        ValueReflection::I64(r) => r.deref().to_string(),
        ValueReflection::U64(r) => r.deref().to_string(),
        ValueReflection::F32(r) => r.deref().to_string(),
        ValueReflection::F64(r) => r.deref().to_string(),
        ValueReflection::Bool(r) => r.deref().to_string(),
        ValueReflection::ISize(r) => r.deref().to_string(),
        ValueReflection::USize(r) => r.deref().to_string(),
        _ => String::new(),
    }
}

pub fn dynamic_to_refl(vr: &mut ValueReflection, d: Dynamic) {
    match vr {
        ValueReflection::I32(r) => {
            if let Ok(i) = d.as_int() {
                **r = i as i32;
            }
        }
        ValueReflection::U32(r) => {
            if let Ok(i) = d.as_int() {
                **r = i as u32;
            }
        }
        ValueReflection::F32(r) => {
            if let Ok(f) = d.as_float() {
                **r = f as f32;
            }
        }
        ValueReflection::I64(r) => {
            if let Ok(i) = d.as_int() {
                **r = i;
            }
        }
        ValueReflection::U64(r) => {
            if let Ok(i) = d.as_int() {
                **r = i as u64;
            }
        }
        ValueReflection::F64(r) => {
            if let Ok(f) = d.as_float() {
                **r = f;
            }
        }
        ValueReflection::ISize(r) => {
            if let Ok(i) = d.as_int() {
                **r = i as isize;
            }
        }
        ValueReflection::USize(r) => {
            if let Ok(i) = d.as_int() {
                **r = i as usize;
            }
        }
        ValueReflection::Bool(r) => {
            if let Ok(b) = d.as_bool() {
                **r = b;
            }
        }
        ValueReflection::String(r) => {
            if let Ok(s) = d.clone().into_string() {
                **r = s;
            }
        }
        ValueReflection::Struct(s) => {
            if let Ok(mapref) = d.as_map_ref() {
                for field in &mut s.fields {
                    if let Some(val) = mapref.get(field.name) {
                        dynamic_to_refl(&mut field.value, val.clone());
                    }
                }
            }
        }
        ValueReflection::Vec(v) => {
            if let Ok(arrref) = d.as_array_ref() {
                let n = arrref.len().min(v.len());
                for i in 0..n {
                    let mut elem = v.get(i);
                    dynamic_to_refl(&mut elem, arrref[i].clone());
                }
                if arrref.len() < v.len() {
                    unsafe {
                        (v.vtable.set_len)(v.ptr, arrref.len());
                    }
                }
            }
        }
        ValueReflection::Option(o) => {
            if d.is_unit() {
                unsafe {
                    (o.vtable.set)(o.ptr, None);
                }
            } else if let Some(mut inner) = o.get() {
                dynamic_to_refl(&mut inner, d.clone());
            } else {
                match o.element {
                    Type::Bool => {
                        let p = Box::into_raw(Box::new(false));
                        unsafe {
                            (o.vtable.set)(o.ptr, Some(p.cast()));
                        }
                        if let Some(mut inner) = o.get() {
                            dynamic_to_refl(&mut inner, d);
                        }
                    }
                    Type::I32 => {
                        let p = Box::into_raw(Box::new(0i32));
                        unsafe {
                            (o.vtable.set)(o.ptr, Some(p.cast()));
                        }
                        if let Some(mut inner) = o.get() {
                            dynamic_to_refl(&mut inner, d);
                        }
                    }
                    Type::String => {
                        let p = Box::into_raw(Box::new(String::new()));
                        unsafe {
                            (o.vtable.set)(o.ptr, Some(p.cast()));
                        }
                        if let Some(mut inner) = o.get() {
                            dynamic_to_refl(&mut inner, d);
                        }
                    }
                    Type::F32 => {
                        let p = Box::into_raw(Box::new(0f32));
                        unsafe {
                            (o.vtable.set)(o.ptr, Some(p.cast()));
                        }
                        if let Some(mut inner) = o.get() {
                            dynamic_to_refl(&mut inner, d);
                        }
                    }
                    Type::F64 => {
                        let p = Box::into_raw(Box::new(0f64));
                        unsafe {
                            (o.vtable.set)(o.ptr, Some(p.cast()));
                        }
                        if let Some(mut inner) = o.get() {
                            dynamic_to_refl(&mut inner, d);
                        }
                    }
                    _ => {}
                }
            }
        }
        ValueReflection::CEnum(ce) => {
            if let Ok(i) = d.as_int() {
                *ce.val.deref_mut() = i as i32;
            }
        }
        ValueReflection::Box(b) => {
            dynamic_to_refl(&mut b.inner, d);
        }
        _ => {}
    }
}