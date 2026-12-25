//! Prints the open windows as COSMIC reports them (read-only).
//! Usage: cargo run --no-default-features --features cosmic --example list-windows

fn main() -> linux_desktop_engine::Result<()> {
    for window in linux_desktop_engine::platform::toplevels::watch()?.list() {
        println!(
            "{:<40} active={} minimized={} fullscreen={}",
            window.app_id, window.activated, window.minimized, window.fullscreen
        );
    }
    Ok(())
}
