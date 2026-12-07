use sigmaos_swap_manager::{SwapDevice, SwapDeviceType, SwapManager};
use std::path::PathBuf;
use std::process;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands:");
        eprintln!("  add <path> <type> <size_gb> - Add swap device");
        eprintln!("  remove <id> - Remove swap device");
        eprintln!("  list - List all swap devices");
        eprintln!("  list-active - List active swap devices");
        eprintln!("  enable <id> - Enable swap device");
        eprintln!("  disable <id> - Disable swap device");
        eprintln!("  set-priority <id> <priority> - Set device priority");
        eprintln!("  set-swappiness <value> - Set swappiness (0-200)");
        eprintln!("  set-vfs-cache-pressure <value> - Set VFS cache pressure (0-200)");
        eprintln!("  set-page-clustering <value> - Set page clustering (0-15)");
        eprintln!("  stats - Show swap statistics");
        eprintln!("  detect - Detect swap devices (live /proc/swaps + /etc/fstab)");
        eprintln!("  apply  - Apply swappiness/cache-pressure/page-cluster to /proc/sys");
        eprintln!("  optimize - Optimize swap configuration");
        process::exit(1);
    }

    let state_path = dirs::state_dir()
        .map(|p| p.join("sigmaos/swap.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/swap.json"));

    let mut manager = match SwapManager::new(state_path) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Failed to initialize swap manager: {}", e);
            process::exit(1);
        }
    };

    let result = match args[1].as_str() {
        "add" => {
            if args.len() < 5 {
                eprintln!("Usage: {} add <path> <type> <size_gb>", args[0]);
                process::exit(1);
            }
            let path = &args[2];
            let device_type = match args[3].as_str() {
                "partition" => SwapDeviceType::Partition,
                "file" => SwapDeviceType::File,
                "zram" => SwapDeviceType::Zram,
                "zswap" => SwapDeviceType::Zswap,
                _ => {
                    eprintln!("Invalid device type. Use: partition, file, zram, zswap");
                    process::exit(1);
                }
            };
            let size_gb: u64 = args[4].parse().unwrap_or(0);
            let size_bytes = size_gb * 1024 * 1024 * 1024;
            let device = SwapDevice::new(path.clone(), device_type, size_bytes);
            manager.add_device(device)?;
            manager.save()?;
            println!("Swap device added successfully");
            Ok(())
        }
        "remove" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove <id>", args[0]);
                process::exit(1);
            }
            let removed = manager.remove_device(&args[2])?;
            if removed {
                manager.save()?;
                println!("Swap device removed successfully");
            } else {
                eprintln!("Swap device not found");
                process::exit(1);
            }
            Ok(())
        }
        "list" => {
            let devices = manager.list_devices();
            println!("Swap Devices:");
            for device in devices {
                println!(
                    "  {}: {} ({:?}) - {:?} - {}GB - priority {} - usage {:.1}%",
                    device.id,
                    device.path,
                    device.device_type,
                    device.status,
                    device.size_bytes / (1024 * 1024 * 1024),
                    device.priority,
                    device.usage_percent()
                );
            }
            Ok(())
        }
        "list-active" => {
            let devices = manager.list_active_devices();
            println!("Active Swap Devices:");
            for device in devices {
                println!(
                    "  {}: {} ({:?}) - {}GB",
                    device.id,
                    device.path,
                    device.device_type,
                    device.size_bytes / (1024 * 1024 * 1024)
                );
            }
            Ok(())
        }
        "enable" => {
            if args.len() < 3 {
                eprintln!("Usage: {} enable <id>", args[0]);
                process::exit(1);
            }
            manager.enable_device(&args[2])?;
            manager.save()?;
            println!("Swap device enabled successfully");
            Ok(())
        }
        "disable" => {
            if args.len() < 3 {
                eprintln!("Usage: {} disable <id>", args[0]);
                process::exit(1);
            }
            manager.disable_device(&args[2])?;
            manager.save()?;
            println!("Swap device disabled successfully");
            Ok(())
        }
        "set-priority" => {
            if args.len() < 4 {
                eprintln!("Usage: {} set-priority <id> <priority>", args[0]);
                process::exit(1);
            }
            let priority: i32 = args[3].parse().unwrap_or(0);
            if let Some(device) = manager.get_device_mut(&args[2]) {
                device.set_priority(priority);
                manager.save()?;
                println!("Priority set successfully");
            } else {
                eprintln!("Swap device not found");
                process::exit(1);
            }
            Ok(())
        }
        "set-swappiness" => {
            if args.len() < 3 {
                eprintln!("Usage: {} set-swappiness <value>", args[0]);
                process::exit(1);
            }
            let swappiness: u8 = args[2].parse().unwrap_or(60);
            manager.set_swappiness(swappiness)?;
            manager.save()?;
            println!("Swappiness set to {}", swappiness);
            Ok(())
        }
        "set-vfs-cache-pressure" => {
            if args.len() < 3 {
                eprintln!("Usage: {} set-vfs-cache-pressure <value>", args[0]);
                process::exit(1);
            }
            let pressure: u8 = args[2].parse().unwrap_or(100);
            manager.set_vfs_cache_pressure(pressure)?;
            manager.save()?;
            println!("VFS cache pressure set to {}", pressure);
            Ok(())
        }
        "set-page-clustering" => {
            if args.len() < 3 {
                eprintln!("Usage: {} set-page-clustering <value>", args[0]);
                process::exit(1);
            }
            let clustering: u8 = args[2].parse().unwrap_or(3);
            manager.set_page_clustering(clustering)?;
            manager.save()?;
            println!("Page clustering set to {}", clustering);
            Ok(())
        }
        "stats" => {
            let stats = manager.get_stats();
            println!("Swap Statistics:");
            println!("  Total: {} GB", stats.total_bytes / (1024 * 1024 * 1024));
            println!("  Used: {} GB", stats.used_bytes / (1024 * 1024 * 1024));
            println!("  Free: {} GB", stats.free_bytes / (1024 * 1024 * 1024));
            println!("  Usage: {:.1}%", stats.usage_percent);
            println!("  Swappiness: {}", stats.swappiness);
            Ok(())
        }
        "detect" => {
            let devices = manager.detect_devices()?;
            println!("Detected swap devices:");
            for device in devices {
                println!(
                    "  {}: {} ({:?}) - {}GB",
                    device.id,
                    device.path,
                    device.device_type,
                    device.size_bytes / (1024 * 1024 * 1024)
                );
            }
            Ok(())
        }
        "apply" => {
            manager.apply_sysctls()?;
            println!("Applied swap sysctls to /proc/sys/vm");
            Ok(())
        }
        "optimize" => {
            manager.optimize()?;
            manager.save()?;
            println!("Swap configuration optimized successfully");
            Ok(())
        }
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    };

    result
}
