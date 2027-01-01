//! Wi-Fi and Bluetooth: which network, signal and switches.
use crate::world::{self, Topic};
use std::cell::RefCell;
use velvet_gfx::window::post;
use windows::Devices::Radios::*;
use windows::Networking::Connectivity::{NetworkConnectivityLevel, NetworkInformation, NetworkStatusChangedEventHandler};
use windows_core::Result;

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Net {
    pub online: bool,
    /// Connected through Wi-Fi: 0..5 bars.
    pub wifi: Option<u8>,
    pub name: String,
    /// The switches; None if the PC has no such radio.
    pub wifi_on: Option<bool>,
    pub bluetooth_on: Option<bool>,
}

thread_local! {
    static NET: RefCell<Net> = Default::default();
}

pub fn get() -> Net {
    NET.with(|n| n.borrow().clone())
}

/// An invented one, for previews and the pictures for review.
pub fn set_sample() {
    NET.with(|n| *n.borrow_mut() = Net { online: true, wifi: Some(4), name: "Casa".into(), wifi_on: Some(true), bluetooth_on: Some(true) });
}

pub fn start() {
    refresh();
    let _ = NetworkInformation::NetworkStatusChanged(&NetworkStatusChangedEventHandler::new(|_| {
        post(refresh);
        Ok(())
    }));
    velvet_gfx::window::timer(30_000, true, refresh);
}

pub fn refresh() {
    super::spawn(|| {
        let mut n = Net::default();
        if let Ok(p) = NetworkInformation::GetInternetConnectionProfile() {
            n.online = p.GetNetworkConnectivityLevel().is_ok_and(|l| l == NetworkConnectivityLevel::InternetAccess);
            n.name = p.ProfileName().unwrap_or_default().to_string_lossy();
            if p.IsWlanConnectionProfile().unwrap_or(false) {
                n.wifi = Some(p.GetSignalBars().and_then(|b| b.Value()).unwrap_or(4));
            }
        }
        n.wifi_on = state(RadioKind::WiFi);
        n.bluetooth_on = state(RadioKind::Bluetooth);
        post(move || {
            let changed = NET.with(|o| {
                let c = *o.borrow() != n;
                *o.borrow_mut() = n;
                c
            });
            if changed {
                world::notify(Topic::Status);
            }
        });
    });
}

fn radio(kind: RadioKind) -> Result<Radio> {
    let all = Radio::GetRadiosAsync()?.join()?;
    all.into_iter().find(|r| r.Kind() == Ok(kind)).ok_or_else(windows_core::Error::empty)
}

fn state(kind: RadioKind) -> Option<bool> {
    Some(radio(kind).ok()?.State().ok()? == RadioState::On)
}

fn toggle(kind: RadioKind, settings: &'static str) {
    super::spawn(move || {
        let r = || -> Result<bool> {
            if Radio::RequestAccessAsync()?.join()? != RadioAccessStatus::Allowed {
                return Ok(false);
            }
            let r = radio(kind)?;
            let want = if r.State()? == RadioState::On { RadioState::Off } else { RadioState::On };
            Ok(r.SetStateAsync(want)?.join()? == RadioAccessStatus::Allowed)
        };
        if !r().unwrap_or(false) {
            crate::open(settings);
        }
        std::thread::sleep(std::time::Duration::from_millis(600));
        post(refresh);
    });
}

pub fn toggle_wifi() {
    toggle(RadioKind::WiFi, "ms-settings:network-wifi");
}

pub fn toggle_bluetooth() {
    toggle(RadioKind::Bluetooth, "ms-settings:bluetooth");
}
