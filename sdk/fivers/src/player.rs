//! Players by server ID, `Player(id)` in Lua. The natives of the server
//! name a player by its ID as text; a [`Player`] is taken by all of them,
//! through [`StrArg`]:
//!
//! ```ignore
//! use fivers::{Player, Source};
//!
//! #[fivers::net_event("shop:buy")]
//! fn buy(source: Source, item: String) -> fivers::Result<()> {
//!     let Some(player) = Player::from_source(&source) else { return Ok(()) };
//!     let license = player.identifier("license")?;
//!     player.state().set("lastItem", &item)?; // Player(source).state.lastItem = item
//!     if !player.is_ace_allowed("shop.buy")? {
//!         player.drop("not allowed")?;
//!     }
//!     Ok(())
//! }
//!
//! for player in Player::all()? {
//!     println!("{} {:?}", player.id(), player.name()?);
//! }
//! ```

use std::borrow::Cow;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::args::StrArg;
use crate::entity::Ped;
use crate::error::Result;
use crate::events::Source;
use crate::natives::server as natives;
use crate::state::StateBag;

/// A player, by server ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
#[repr(transparent)]
pub struct Player(i32);

impl Player {
    /// The player with this server ID.
    pub const fn new(id: i32) -> Self {
        Player(id)
    }

    /// The player that sent a network event, `None` for any other source.
    pub fn from_source(source: &Source) -> Option<Self> {
        source.player().map(Player)
    }

    /// The players connected, in the order of `GetPlayers` in Lua.
    pub fn all() -> Result<Vec<Player>> {
        let count = natives::try_get_num_player_indices()?;
        let mut players = Vec::with_capacity(count.max(0) as usize);
        for index in 0..count {
            let id = natives::try_get_player_from_index(index)?;
            if let Some(id) = id.and_then(|id| id.parse().ok()) {
                players.push(Player(id));
            }
        }
        Ok(players)
    }

    /// The player of a state bag name, `player:<id>`, `None` if there is
    /// none: `GetPlayerFromStateBagName`.
    pub fn from_state_bag(bag_name: &str) -> Result<Option<Self>> {
        let id = natives::try_get_player_from_state_bag_name(bag_name)?;
        Ok((id > 0).then_some(Player(id)))
    }

    /// The server ID.
    pub const fn id(self) -> i32 {
        self.0
    }

    /// Whether the player is connected, `DoesPlayerExist`.
    pub fn exists(self) -> Result<bool> {
        natives::try_does_player_exist(self)
    }

    /// `GetPlayerName`.
    pub fn name(self) -> Result<Option<String>> {
        natives::try_get_player_name(self)
    }

    /// The ped of the player, `GetPlayerPed`: `None` before it spawns.
    pub fn ped(self) -> Result<Option<Ped>> {
        let handle = natives::try_get_player_ped(self)?;
        Ok((handle != 0).then(|| Ped::from_handle(handle)))
    }

    /// All the identifiers, such as `license:…` and `discord:…`, as
    /// `GetPlayerIdentifiers` in Lua.
    pub fn identifiers(self) -> Result<Vec<String>> {
        let count = natives::try_get_num_player_identifiers(self)?;
        let mut identifiers = Vec::with_capacity(count.max(0) as usize);
        for index in 0..count {
            identifiers.extend(natives::try_get_player_identifier(self, index)?);
        }
        Ok(identifiers)
    }

    /// The identifier of a type, such as `license`,
    /// `GetPlayerIdentifierByType`.
    pub fn identifier(self, kind: &str) -> Result<Option<String>> {
        natives::try_get_player_identifier_by_type(self, kind)
    }

    /// All the hardware tokens, as `GetPlayerTokens` in Lua.
    pub fn tokens(self) -> Result<Vec<String>> {
        let count = natives::try_get_num_player_tokens(self)?;
        let mut tokens = Vec::with_capacity(count.max(0) as usize);
        for index in 0..count {
            tokens.extend(natives::try_get_player_token(self, index)?);
        }
        Ok(tokens)
    }

    /// The network address, `GetPlayerEndpoint`.
    pub fn endpoint(self) -> Result<Option<String>> {
        natives::try_get_player_endpoint(self)
    }

    /// `GetPlayerPing`.
    pub fn ping(self) -> Result<i32> {
        natives::try_get_player_ping(self)
    }

    /// The milliseconds since the last message of the player,
    /// `GetPlayerLastMsg`.
    pub fn last_msg(self) -> Result<i32> {
        natives::try_get_player_last_msg(self)
    }

    /// `GetPlayerRoutingBucket`.
    pub fn routing_bucket(self) -> Result<i32> {
        natives::try_get_player_routing_bucket(self)
    }

    /// `SetPlayerRoutingBucket`.
    pub fn set_routing_bucket(self, bucket: i32) -> Result<()> {
        natives::try_set_player_routing_bucket(self, bucket)
    }

    /// Whether the player has the ace `object`, `IsPlayerAceAllowed`.
    pub fn is_ace_allowed(self, object: &str) -> Result<bool> {
        natives::try_is_player_ace_allowed(self, object)
    }

    /// Disconnects the player with a reason, `DropPlayer`.
    pub fn drop(self, reason: &str) -> Result<()> {
        natives::try_drop_player(self, reason)
    }

    /// The state bag of the player, `Player(id).state`.
    pub fn state(self) -> StateBag {
        StateBag::player(self.0)
    }
}

impl StrArg for Player {
    fn to_str_arg(&self) -> Option<Cow<'_, str>> {
        self.0.to_str_arg()
    }
}

impl From<Player> for i32 {
    fn from(player: Player) -> i32 {
        player.0
    }
}

impl From<Player> for Source {
    fn from(player: Player) -> Source {
        Source::Player(player.0)
    }
}

impl fmt::Display for Player {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Error;

    #[test]
    fn ids() {
        let player = Player::new(3);
        assert_eq!(player.id(), 3);
        assert_eq!(player.to_str_arg().as_deref(), Some("3"));
        assert_eq!(player.to_string(), "3");
        assert_eq!(player.state().name(), "player:3");
        assert_eq!(Player::from_source(&Source::Player(3)), Some(player));
        assert_eq!(Player::from_source(&Source::None), None);
        assert_eq!(Player::from_source(&Source::Other("x".into())), None);
        assert_eq!(Source::from(player), Source::Player(3));
        assert_eq!(
            crate::msgpack::pack(&player).unwrap(),
            crate::msgpack::pack(&3).unwrap()
        );
    }

    #[test]
    fn needs_the_host() {
        assert!(matches!(Player::all(), Err(Error::Abi { .. })));
        assert!(matches!(Player::new(1).name(), Err(Error::Abi { .. })));
    }
}
