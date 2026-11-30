use std::env; use std::fs; use std::path::PathBuf;
fn state_path() -> PathBuf { dirs::state_dir().map(|p| p.join("sigmaos/swap.json")).unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/swap.json")) }
fn load() -> sigmaos_swap_manager::SwapConfig {
    let path = state_path();
    if path.exists() { sigmaos_swap_manager::SwapConfig::from_json(&fs::read_to_string(&path).unwrap()).unwrap_or_else(|_| sigmaos_swap_manager::SwapConfig::new()) }
    else { sigmaos_swap_manager::SwapConfig::new() }
}
fn save(cfg: &sigmaos_swap_manager::SwapConfig) -> Result<(), Box<dyn std::error::Error>> {
    let path = state_path();
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    fs::write(&path, cfg.to_json()?)?;
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() { eprintln!("usage: sigmaos-swap-manager <command>\ncommands: add list remove set-swappiness path"); return Ok(()); }
    match args[0].as_str() {
        "add" => {
            if args.len() < 5 { return Err("usage: sigmaos-swap-manager add <id> <path> <size_gb> <priority>".into()); }
            let mut cfg = load();
            cfg.add_device(sigmaos_swap_manager::SwapDevice { id: args[1].clone(), path: args[2].clone(), size_gb: args[3].parse()?, priority: args[4].parse()? })?;
            save(&cfg)?;
            println!("swap device '{}' added", args[1]);
        }
        "list" => { for dev in load().list_devices() { println!("{}: {} ({}GB, pri:{})", dev.id, dev.path, dev.size_gb, dev.priority); } }
        "remove" => {
            if args.len() != 2 { return Err("usage: sigmaos-swap-manager remove <id>".into()); }
            let mut cfg = load();
            cfg.devices.remove(&args[1]);
            save(&cfg)?;
            println!("swap device '{}' removed", args[1]);
        }
        "set-swappiness" => {
            if args.len() != 2 { return Err("usage: sigmaos-swap-manager set-swappiness <value>".into()); }
            let mut cfg = load();
            cfg.swappiness = args[1].parse()?;
            save(&cfg)?;
            println!("swappiness set to {}", args[1]);
        }
        "path" => println!("{}", state_path().display()),
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }
    Ok(())
}
