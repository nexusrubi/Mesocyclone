//! Loads the finished .rbxm into a small stand-in for Roblox and runs its real scripts, refusing any class, property or enum that Roblox does not have.
use mlua::{Lua, Table, Value};
use rbx_dom_weak::types::{Ref, Variant};
use std::collections::HashMap;

fn cf(lua: &Lua, c: &rbx_dom_weak::types::CFrame) -> mlua::Result<Table> {
    let (p, m) = (c.position, c.orientation);
    let t = lua.create_table()?; t.set("k", "CFrame")?;
    t.set("v", vec![p.x, p.y, p.z, m.x.x, m.x.y, m.x.z, m.y.x, m.y.y, m.y.z, m.z.x, m.z.y, m.z.z])?; Ok(t)
}
fn value(lua: &Lua, v: &Variant, ids: &HashMap<Ref, usize>) -> mlua::Result<Value> {
    let tag = |k: &str, v: Vec<f32>| -> mlua::Result<Value> { let t = lua.create_table()?; t.set("k", k)?; t.set("v", v)?; Ok(Value::Table(t)) };
    Ok(match v {
        Variant::Bool(b) => Value::Boolean(*b), Variant::String(s) => Value::String(lua.create_string(s)?), Variant::BinaryString(s) => Value::String(lua.create_string({ let b: &[u8] = s.as_ref(); b })?),
        Variant::Float32(f) => Value::Number(*f as f64), Variant::Float64(f) => Value::Number(*f), Variant::Int32(f) => Value::Number(*f as f64), Variant::Int64(f) => Value::Number(*f as f64),
        Variant::Vector3(v) => tag("Vector3", vec![v.x, v.y, v.z])?, Variant::CFrame(c) => Value::Table(cf(lua, c)?),
        Variant::Ref(r) => { let t = lua.create_table()?; t.set("k", "Ref")?; t.set("v", ids.get(r).copied().unwrap_or(0))?; Value::Table(t) }
        _ => Value::Nil,
    })
}
fn main() -> mlua::Result<()> {
    let data = std::fs::read(std::env::args().nth(1).unwrap())?;
    let dom = rbx_binary::from_reader(&data[..]).unwrap();
    let lua = Lua::new();
    let db = rbx_reflection_database::get_bundled();
    let classes = lua.create_table()?;
    for (n, c) in &db.classes { let t = lua.create_table()?; t.set("super", c.superclass.map(|s| s.to_string()))?; let p = lua.create_table()?; for k in c.properties.keys() { p.set(*k, true)?; } t.set("props", p)?; classes.set(*n, t)?; }
    let enums = lua.create_table()?;
    for (n, e) in &db.enums { let t = lua.create_table()?; for k in e.items.keys() { t.set(*k, true)?; } enums.set(*n, t)?; }
    let order: Vec<_> = dom.descendants().skip(1).collect();
    let ids: HashMap<Ref, usize> = order.iter().enumerate().map(|(i, x)| (x.referent(), i + 1)).collect();
    let nodes = lua.create_table()?;
    for i in &order {
        let t = lua.create_table()?; t.set("class", i.class.as_str())?; t.set("name", i.name.as_str())?; t.set("parent", ids.get(&i.parent()).copied().unwrap_or(0))?;
        let (p, a) = (lua.create_table()?, lua.create_table()?);
        for (k, v) in &i.properties { if let Variant::Attributes(l) = v { for (k, v) in l.iter() { a.set(k.as_str(), value(&lua, v, &ids)?)?; } } else { let v = value(&lua, v, &ids)?; if !v.is_nil() { p.set(k.as_str(), v)?; } } }
        t.set("props", p)?; t.set("attrs", a)?; nodes.push(t)?;
    }
    let g = lua.globals(); g.set("CLASSES", classes)?; g.set("ENUMS", enums)?; g.set("NODES", nodes)?;
    g.set("compile", lua.create_function(|lua, (s, name): (String, String)| lua.load(s).set_name(format!("={name}")).into_function())?)?;
    g.set("MODE", std::env::args().nth(2).unwrap_or_default())?;
    if let Err(e) = lua.load(include_str!("../../check.luau")).set_name("=check").exec() { eprintln!("{e}"); std::process::exit(1); }
    Ok(())
}
