use std::time::{Duration, Instant};

use hidapi::{BusType, DeviceInfo, HidApi, HidDevice};

use crate::controller::input::RawInput;
use crate::controller::sony::{Bus, PadState, SONY_VENDOR, diff, parse, supported};

const SCAN_INTERVAL: Duration = Duration::from_secs(2);
const REPORT_LEN: usize = 128;
const GAMEPAD_USAGE_PAGE: u16 = 0x01;
const GAMEPAD_USAGE: u16 = 0x05;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PadChange {
    Opened(u16),
    Closed(u16),
}

struct OpenPad {
    device: HidDevice,
    product: u16,
    bus: Bus,
    last: PadState,
}

#[derive(Default)]
pub struct SonyReader {
    api: Option<HidApi>,
    unavailable: bool,
    pad: Option<OpenPad>,
    next_scan: Option<Instant>,
}

fn bus_of(info: &DeviceInfo) -> Bus {
    match info.bus_type() {
        BusType::Usb => Bus::Usb,
        BusType::Bluetooth => Bus::Bluetooth,
        _ => Bus::Unknown,
    }
}

fn preferred(info: &DeviceInfo) -> bool {
    info.usage_page() == GAMEPAD_USAGE_PAGE && info.usage() == GAMEPAD_USAGE
}

impl SonyReader {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn product(&self) -> Option<u16> {
        self.pad.as_ref().map(|pad| pad.product)
    }

    pub fn unavailable(&self) -> bool {
        self.unavailable
    }

    pub fn poll(
        &mut self,
        now: Instant,
        skip: bool,
        focused: bool,
        out: &mut Vec<RawInput>,
    ) -> Option<PadChange> {
        if skip {
            return self.close();
        }
        if self.pad.is_none() {
            return self.scan(now);
        }
        self.read(focused, out)
    }

    fn close(&mut self) -> Option<PadChange> {
        self.pad.take().map(|pad| PadChange::Closed(pad.product))
    }

    fn scan(&mut self, now: Instant) -> Option<PadChange> {
        if self.unavailable || self.next_scan.is_some_and(|next| now < next) {
            return None;
        }
        self.next_scan = Some(now + SCAN_INTERVAL);
        let api = match self.api.take() {
            Some(mut api) => {
                let _ = api
                    .reset_devices()
                    .and_then(|()| api.add_devices(SONY_VENDOR, 0));
                api
            }
            None => match HidApi::new() {
                Ok(api) => api,
                Err(_) => {
                    self.unavailable = true;
                    return None;
                }
            },
        };

        let mut candidates: Vec<&DeviceInfo> = api
            .device_list()
            .filter(|info| info.vendor_id() == SONY_VENDOR && supported(info.product_id()))
            .collect();
        candidates.sort_by_key(|info| !preferred(info));
        let opened = candidates.into_iter().find_map(|info| {
            let device = info.open_device(&api).ok()?;
            device.set_blocking_mode(false).ok()?;
            Some(OpenPad {
                device,
                product: info.product_id(),
                bus: bus_of(info),
                last: PadState::default(),
            })
        });
        self.api = Some(api);

        let pad = opened?;
        let product = pad.product;
        self.pad = Some(pad);
        Some(PadChange::Opened(product))
    }

    fn read(&mut self, focused: bool, out: &mut Vec<RawInput>) -> Option<PadChange> {
        let pad = self.pad.as_mut()?;
        let mut buffer = [0u8; REPORT_LEN];
        let mut latest = None;
        loop {
            match pad.device.read(&mut buffer) {
                Ok(0) => break,
                Ok(len) => {
                    if let Some(state) = parse(&buffer[..len], pad.product, pad.bus) {
                        latest = Some(state);
                    }
                }
                Err(_) => {
                    self.next_scan = None;
                    return self.close();
                }
            }
        }
        if let Some(state) = latest {
            if focused {
                diff(&pad.last, &state, out);
            }
            pad.last = state;
        }
        None
    }
}
