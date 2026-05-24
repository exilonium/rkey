use evdev::*;
use std::thread;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Find all keyboard devices
    let keyboards: Vec<_> = enumerate()
        .filter_map(|(path, device)| {
            // Check if device has key capabilities (especially common keyboard keys)
            if device.supported_keys().map_or(false, |keys| {
                keys.contains(KeyCode::KEY_A) && keys.contains(KeyCode::KEY_ENTER)
            }) {
                Some(path)
            } else {
                None
            }
        })
        .collect();

    if keyboards.is_empty() {
        eprintln!("No keyboard devices found!");
        return Ok(());
    }

    println!("Found {} keyboard device(s)", keyboards.len());
    println!("Listening to all keyboards...\n");

    let mut handles = vec![];

    for path in keyboards {
        let handle = thread::spawn(move || {
            if let Ok(mut device) = Device::open(&path) {
                let device_name = device.name().unwrap_or("Unknown").to_string();
                println!("Started listening: {} ({})", path.display(), device_name);

                loop {
                    if let Ok(events) = device.fetch_events() {
                        for event in events {
                            match event.destructure() {
                                EventSummary::Key(_, key, value) => {
                                    let action = match value {
                                        0 => "released",
                                        1 => "pressed",
                                        2 => "repeated",
                                        _ => "unknown",
                                    };
                                    let key_str = format!("{:?}", key);
                                    let key_name = key_str
                                        .strip_prefix("KEY_")
                                        .or_else(|| key_str.strip_prefix("BTN_"))
                                        .unwrap_or(&key_str);
                                    println!("[{}] {} - {}", device_name, key_name, action);
                                }
                                EventSummary::Synchronization(_, _, _) => {
                                    // Skip sync events
                                }
                                _ => {
                                    // Skip other events
                                }
                            }
                        }
                    }
                }
            }
        });
        handles.push(handle);
    }

    // Wait for all threads
    for handle in handles {
        handle.join().unwrap();
    }

    Ok(())
}
