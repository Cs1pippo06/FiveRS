//! State bags: keyed values that the server keeps for the game, for each
//! player and for each networked entity, and that it can replicate to the
//! clients. These are `GlobalState`, `Player(id).state` and
//! `Entity(entity).state` in Lua, with the same names and encoding, so
//! Lua, JS and Rust scripts share them:
//!
//! ```ignore
//! use fivers::state::{self, StateBag};
//!
//! let global = StateBag::global();
//! global.set("weather", "rain")?; // GlobalState.weather = 'rain'
//! let weather: Option<String> = global.get("weather")?;
//!
//! let player = StateBag::player(source);
//! player.set_replicated("job", "police", false)?; // :set('job', 'police', false)
//!
//! let handler = state::on_change(Some("job"), None, |bag: String, key: String, value: Option<String>| {
//!     println!("{bag} {key} = {value:?}");
//! })?;
//! handler.remove();
//! ```
//!
//! Values are MessagePack: anything that implements `Serialize` is set and
//! anything that implements `Deserialize` is read, as with event arguments.

use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::args::EntityArg;
use crate::error::Result;
use crate::handler::{Handler, IntoReturn};
use crate::msgpack;
use crate::natives::server as natives;
use crate::refs::Callback;

/// The name of the state bag of the game, `GlobalState` in Lua.
pub const GLOBAL: &str = "global";

/// A state bag, by name.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct StateBag {
    name: String,
}

impl StateBag {
    /// The state bag with this name, such as `global`, `player:1` or
    /// `entity:42`.
    pub fn new(name: impl Into<String>) -> Self {
        StateBag { name: name.into() }
    }

    /// The state bag of the game, `GlobalState` in Lua.
    pub fn global() -> Self {
        StateBag::new(GLOBAL)
    }

    /// The state bag of a player, by server ID: `Player(id).state`.
    pub fn player(id: i32) -> Self {
        StateBag::new(format!("player:{id}"))
    }

    /// The state bag of a networked entity, `Entity(entity).state`: it is
    /// named after the network ID and made if the entity has none yet.
    /// `entity` is a handle or an [`Entity`](crate::Entity) of any kind.
    pub fn entity(entity: impl EntityArg) -> Result<Self> {
        let handle = entity.to_handle();
        let net_id = natives::try_network_get_network_id_from_entity(handle)?;
        natives::try_ensure_entity_state_bag(handle)?;
        Ok(StateBag::new(format!("entity:{net_id}")))
    }

    /// The name of the state bag.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The server ID of the player whose bag this is, if it is one.
    pub fn player_id(&self) -> Option<i32> {
        self.name.strip_prefix("player:")?.parse().ok()
    }

    /// The value of `key`, `None` if the bag or the key is missing, as
    /// `bag.key` in Lua.
    pub fn get<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>> {
        natives::try_get_state_bag_value::<Option<T>>(self.name.as_str(), key)
    }

    /// Sets `key`, replicated to the clients, as `bag.key = value` on the
    /// server. Setting `None` removes the key.
    ///
    /// While any resource has a change handler, the server calls the
    /// handlers and stores the value on its main thread, at a later tick,
    /// as for Lua: a `get` right after a `set` may give the old value.
    pub fn set<T: Serialize + ?Sized>(&self, key: &str, value: &T) -> Result<()> {
        self.set_replicated(key, value, true)
    }

    /// Sets `key` and says whether the clients receive it, as
    /// `bag:set(key, value, replicated)` in Lua.
    pub fn set_replicated<T: Serialize + ?Sized>(
        &self,
        key: &str,
        value: &T,
        replicated: bool,
    ) -> Result<()> {
        let payload = msgpack::pack(value)?;
        natives::try_set_state_bag_value(self.name.as_str(), key, payload, replicated)
    }

    /// Removes `key`, as `bag.key = nil`.
    pub fn remove(&self, key: &str) -> Result<()> {
        self.set(key, &())
    }

    /// Whether the bag has `key`.
    pub fn has(&self, key: &str) -> Result<bool> {
        natives::try_state_bag_has_key(self.name.as_str(), key)
    }

    /// The keys of the bag, empty if it is missing.
    pub fn keys(&self) -> Result<Vec<String>> {
        let keys: Option<Vec<String>> = natives::try_get_state_bag_keys(self.name.as_str())?;
        Ok(keys.unwrap_or_default())
    }

    /// Calls `handler` when a key of this bag changes, `None` for every key.
    /// See [`on_change`].
    pub fn on_change<Args, R, H>(&self, key: Option<&str>, handler: H) -> Result<ChangeHandler>
    where
        H: Handler<Args, R>,
        R: IntoReturn,
    {
        on_change(key, Some(&self.name), handler)
    }
}

/// A handler of [`on_change`], to remove it later.
#[derive(Debug)]
pub struct ChangeHandler {
    cookie: i32,
    callback: Callback,
}

impl ChangeHandler {
    /// The cookie of `AddStateBagChangeHandler`.
    pub fn cookie(&self) -> i32 {
        self.cookie
    }

    /// The callback that the server calls.
    pub fn callback(&self) -> &Callback {
        &self.callback
    }

    /// Removes the handler, as `RemoveStateBagChangeHandler`. The server
    /// then releases the callback.
    pub fn remove(&self) {
        let _ = natives::try_remove_state_bag_change_handler(self.cookie);
    }
}

/// Calls `handler` when a key changes, as `AddStateBagChangeHandler`:
/// `key` and `bag` filter by key and bag name, `None` for any.
///
/// The handler receives, as in Lua, the bag name, the key, the new value,
/// the source of the change (0 for the server) and whether it is
/// replicated; it may take fewer parameters. It runs before the value is
/// stored, so the bag still has the old one, and for a change made by a
/// script it runs at a later tick. The handler stays until
/// [`ChangeHandler::remove`] or the resource stops.
#[doc(alias = "AddStateBagChangeHandler")]
pub fn on_change<Args, R, H>(
    key: Option<&str>,
    bag: Option<&str>,
    handler: H,
) -> Result<ChangeHandler>
where
    H: Handler<Args, R>,
    R: IntoReturn,
{
    let callback = Callback::new(handler);
    // The server takes a reference, which it releases when the handler is
    // removed: the entry of the callback goes with it.
    match natives::try_add_state_bag_change_handler(key, bag, &callback) {
        Ok(cookie) => Ok(ChangeHandler { cookie, callback }),
        Err(error) => {
            callback.release_if_unused();
            Err(error)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::refs::ref_count;
    use crate::Error;

    #[test]
    fn names() {
        assert_eq!(StateBag::global().name(), "global");
        assert_eq!(StateBag::player(3).name(), "player:3");
        assert_eq!(StateBag::player(3).player_id(), Some(3));
        assert_eq!(StateBag::global().player_id(), None);
        assert_eq!(StateBag::new("entity:7").name(), "entity:7");
    }

    #[test]
    fn needs_the_host() {
        let bag = StateBag::global();
        assert!(matches!(bag.get::<i32>("x"), Err(Error::Abi { .. })));
        assert!(matches!(bag.set("x", &1), Err(Error::Abi { .. })));
        assert!(matches!(bag.keys(), Err(Error::Abi { .. })));
        assert!(matches!(StateBag::entity(1), Err(Error::Abi { .. })));
    }

    #[test]
    fn failed_handler_releases_the_callback() {
        let before = ref_count();
        let result = on_change(None, Some("global"), |_: String| ());
        assert!(matches!(result, Err(Error::Abi { .. })));
        assert_eq!(ref_count(), before);
    }
}
