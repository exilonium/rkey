//use evdev::Device;
fn main() {
    for i in evdev::enumerate() {
        println!("{} {:?}", i.0.display(), i.1.name());
    }
}
