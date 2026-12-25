//! Portable policy: contains no passwords, secrets or folder paths.
use crate::security::{control, firewall, usb};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Policy {
    pub block_usb: bool,
    pub rules: Vec<String>,
    pub sites: Vec<String>,
    pub apps: Vec<String>,
    pub keywords: String,
    pub approved_usb: Vec<String>,
}
impl Policy {
    pub fn validate(&self) -> Result<(), String> {
        let ok = self.rules.iter().all(|r| firewall::parse(r).is_some())
            && self.sites.iter().all(|s| control::valid_site(s))
            && self.apps.iter().all(|a| control::valid_app(a))
            && self.approved_usb.iter().all(|d| usb::valid_id(d));
        if ok {
            Ok(())
        } else {
            Err("The policy contains an invalid entry".into())
        }
    }
}
