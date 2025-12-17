//#[cfg(all(feature = "chahor_v2"))]
//compile_error!("You must not enable more than one board type in Cargo features.");
#[cfg(not(any(feature = "chahor_v2")))]
compile_error!("You must enable one board type in Cargo features.");

use assign_resources::assign_resources;
use embassy_rp::Peri;
use embassy_rp::peripherals;


#[cfg(feature = "chahor_v2")]
pub const USB_PRODUCT: &str = "chahor_v2";
pub const USB_SERIAL: &str = "0001";
// applied for a PID at https://pid.codes
pub const USB_VID: u16 = 0x1209;
pub const USB_PID: u16 = 0xBBD0;

assign_resources! {
    screen: ScreenResources {
        peri: I2C0,
        scl: PIN_9,
        sda: PIN_8,
    }
    control_uart: UartResourses {
        pin_tx: PIN_4,
        pin_rx: PIN_5,
    }
}


