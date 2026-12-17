//! Calls that differ between Sunrise builds. This is the Nightly version; `src/compat_dev.rs`
//! replaces it for Dev builds (see `.github/workflows/build.yml`).
use mod_api::prelude::*;
use mod_api::{ClientHost, ItemKey, ItemStack, PlayerRef};

pub fn jump_down(host: &dyn ClientHost) -> bool {
    matches!(host.mapping("key.jump"), Ok(Some(key)) if key.down)
}

pub fn toggle_clicked(host: &mut dyn ClientHost) -> bool {
    host.consume_click("auto_elytra", "toggle")
}

pub fn inventory(host: &dyn ClientHost, player: PlayerRef) -> Vec<(u32, ItemStack)> {
    player.inventory_slots(host).unwrap_or_default()
}

pub fn item_id(host: &dyn ClientHost, item: ItemKey) -> String {
    item.id(host)
}
