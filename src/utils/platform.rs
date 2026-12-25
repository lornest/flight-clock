/// Whether this is a development machine rather than a clock: any non-Linux
/// system, or Linux with FLIGHT_CLOCK_DEV=1. WiFi control is then simulated,
/// the web server runs inside this process, and nothing touches the backlight.
pub fn is_dev_machine() -> bool {
    !cfg!(target_os = "linux") || std::env::var("FLIGHT_CLOCK_DEV").as_deref() == Ok("1")
}
