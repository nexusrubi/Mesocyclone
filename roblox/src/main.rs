//! Writes the tornado system as one .rbxm: scripts only, for any map.
use rbx_dom_weak::{types::Enum, InstanceBuilder, WeakDom};

fn script(class: &str, name: &str, source: &str) -> InstanceBuilder { InstanceBuilder::new(class).with_name(name).with_property("Source", source) }
fn main() {
    let out = std::env::args().nth(1).expect("where to write");
    let runs = |on: &str| Enum::from_u32(rbx_reflection_database::get_bundled().enums["RunContext"].items[on]);
    let root = InstanceBuilder::new("Folder").with_name("TornadoSystem").with_children([
        script("Script", "ReadMe", include_str!("../scripts/ReadMe.luau")).with_property("Disabled", true),
        script("ModuleScript", "Config", include_str!("../scripts/Config.luau")),
        script("Script", "Server", include_str!("../scripts/Server.server.luau")).with_property("RunContext", runs("Server")),
        script("Script", "Client", include_str!("../scripts/Client.client.luau")).with_property("RunContext", runs("Client")),
        script("ModuleScript", "Storm", include_str!("../scripts/Storm.luau")), script("ModuleScript", "Damage", include_str!("../scripts/Damage.luau")),
        InstanceBuilder::new("Configuration").with_name("Live"), InstanceBuilder::new("BindableEvent").with_name("Command"), InstanceBuilder::new("BindableEvent").with_name("SpikesBroke"),
    ]);
    let dom = WeakDom::new(InstanceBuilder::new("DataModel").with_child(root));
    let mut data = vec![];
    rbx_binary::to_writer(&mut data, &dom, dom.root().children()).unwrap();
    std::fs::write(&out, &data).unwrap();
    println!("{} KB, {} instances read back", data.len() / 1024, rbx_binary::from_reader(&data[..]).unwrap().descendants().count() - 1);
}
