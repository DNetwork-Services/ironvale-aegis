use super::{control, firewall, usb};

pub fn restore() -> Result<(), String> {
    if !usb::elevated() {
        return Err("Run as administrator to restore OS defaults".into());
    }
    control::sites(&[])?;
    firewall::apply(&[])?;
    usb::apply(false).map(|_| ())
}
