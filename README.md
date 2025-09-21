# rockpin
rockpin is a thin abstraction layer for the Rockchip GRF to enable biasing for GPIOs.

Currently only supports RK3566/RK3568

# Example
```toml
[dependencies]
rockpin = { git = "https://github.com/PugzAreCute/rockpin.git" }
```

```rust
use std::thread::sleep;
use std::time::Duration;
use rockpin::{RkGpio, BankPin, PullMode, InputMode};

fn main() {
    let gpio = RkGpio::new().expect("unsupported SoC");
    let pin = BankPin::parse("3B0").unwrap(); // Pin 15 on Radxa Zero 3W/3E

    gpio.set_input(pin, InputMode::Schmitt).unwrap(); 
    gpio.set_pull(pin, PullMode::PullUp).unwrap();

    sleep(Duration::from_millis(5000));

    gpio.set_pull(pin, PullMode::PullDown).unwrap();

    println!("Toggled {}{} biasing", pin.name(), pin.pin);
}
```

If you are using it with a third party library, you can skip setting the pin as an input and directly start biasing