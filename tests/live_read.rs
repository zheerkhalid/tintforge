//! Read-only look at this PC through the live system. Run by hand:
//! cargo test --test live_read -- --ignored --nocapture
use tintforge::{backend::System, catalog, engine, model::Kind, registry::RegistrySystem};
#[test]
#[ignore]
fn live_read() {
    let sys = RegistrySystem::live();
    let t = std::time::Instant::now();
    let cat = catalog::build(&sys);
    for s in cat.iter().filter(|s| engine::applies(s, sys.build())) {
        let t = std::time::Instant::now();
        let c = engine::current(&sys, s);
        let shown = if matches!(s.kind, Kind::Wallpaper | Kind::LockImage) { format!("path set: {}", !c.key.clone().unwrap_or_default().is_empty()) } else { format!("{:?} {}", c.key, c.label) };
        println!("{:<26} {:>6.1}ms {} {}", s.id, t.elapsed().as_secs_f32() * 1e3, shown, c.error.map(|_| "ERROR").unwrap_or(""));
        if c.key.is_none() { for (t, v) in c.raw { println!("      {} = {:?}", t.describe(), v); } }
        if let Kind::Choices(ch) = &s.kind { let bad = ch.iter().filter(|c| c.builds.ok(sys.build())).filter(|c| engine::plan(&sys, s, &c.key).is_err()).count(); if bad > 0 { println!("      {bad} choices cannot be planned"); } }
    }
    println!("all: {:?}", t.elapsed());
}
