//! Typed entity handles: [`Entity`], and the kinds of entity [`Ped`],
//! [`Vehicle`] and [`Object`]. Each wraps the script handle that the
//! natives take and return, the number that Lua scripts keep, so a handle
//! goes from one to the other unchanged:
//!
//! ```ignore
//! use fivers::{vector3, Vehicle};
//!
//! let car = Vehicle::create("adder", "automobile", vector3(10.0, 20.0, 30.0), 90.0)?
//!     .expect("no vehicle");
//! car.set_plate("FIVERS")?;
//! car.state()?.set("owner", &source)?; // Entity(car).state.owner = source
//! let net_id = car.net_id()?;           // what clients know it by
//! car.delete()?;
//! ```
//!
//! Every native that takes an entity also takes these types, through
//! [`EntityArg`]; [`handle`](Entity::handle) gives the number. The methods
//! return the error of the native as the `try_` natives do.
//!
//! Entities exist on the server with OneSync. Without clients connected,
//! `CreateVehicle` and `CreateObject` give no entity:
//! [`Vehicle::create`], with `CreateVehicleServerSetter`, and
//! [`Ped::create`] do.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::args::{EntityArg, HashArg, StrArg};
use crate::error::Result;
use crate::natives::server as natives;
use crate::player::Player;
use crate::state::StateBag;
use crate::types::Vector3;

/// What an entity is, `GetEntityType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EntityKind {
    /// No entity, or one of no known kind.
    None,
    Ped,
    Vehicle,
    Object,
}

impl EntityKind {
    /// The kind for the value of `GetEntityType`.
    pub fn from_type(value: i32) -> Self {
        match value {
            1 => EntityKind::Ped,
            2 => EntityKind::Vehicle,
            3 => EntityKind::Object,
            _ => EntityKind::None,
        }
    }
}

/// `Some(f(handle))`, or `None` for the null handle 0.
fn non_null<T>(handle: i32, f: impl FnOnce(i32) -> T) -> Option<T> {
    (handle != 0).then(|| f(handle))
}

macro_rules! handle_type {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(
            Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        #[repr(transparent)]
        pub struct $name(i32);

        impl $name {
            /// The entity of a script handle, such as one a Lua script
            /// gave. 0 is the null handle.
            pub const fn from_handle(handle: i32) -> Self {
                $name(handle)
            }

            /// The script handle, the number of Lua.
            pub const fn handle(self) -> i32 {
                self.0
            }

            /// The entity with this network ID, `None` if there is none:
            /// `NetworkGetEntityFromNetworkId`.
            pub fn from_net_id(net_id: i32) -> Result<Option<Self>> {
                let handle = natives::try_network_get_entity_from_network_id(net_id)?;
                Ok(non_null(handle, $name))
            }

            /// The entity of a state bag name, `entity:<net id>`, `None`
            /// if there is none: `GetEntityFromStateBagName`.
            pub fn from_state_bag(bag_name: &str) -> Result<Option<Self>> {
                let handle = natives::try_get_entity_from_state_bag_name(bag_name)?;
                Ok(non_null(handle, $name))
            }

            /// Whether the entity exists, `DoesEntityExist`.
            pub fn exists(self) -> Result<bool> {
                natives::try_does_entity_exist(self)
            }

            /// `GetEntityType`.
            pub fn kind(self) -> Result<EntityKind> {
                Ok(EntityKind::from_type(natives::try_get_entity_type(self)?))
            }

            /// `GetEntityCoords`.
            pub fn coords(self) -> Result<Vector3> {
                natives::try_get_entity_coords(self)
            }

            /// Moves the entity, `SetEntityCoords` with no flags.
            pub fn set_coords(self, coords: Vector3) -> Result<()> {
                natives::try_set_entity_coords(
                    self, coords.x, coords.y, coords.z, false, false, false, false,
                )
            }

            /// The heading in degrees, `GetEntityHeading`.
            pub fn heading(self) -> Result<f32> {
                natives::try_get_entity_heading(self)
            }

            /// `SetEntityHeading`.
            pub fn set_heading(self, heading: f32) -> Result<()> {
                natives::try_set_entity_heading(self, heading)
            }

            /// The rotation in degrees, `GetEntityRotation`.
            pub fn rotation(self) -> Result<Vector3> {
                natives::try_get_entity_rotation(self)
            }

            /// `GetEntityVelocity`.
            pub fn velocity(self) -> Result<Vector3> {
                natives::try_get_entity_velocity(self)
            }

            /// `SetEntityVelocity`.
            pub fn set_velocity(self, velocity: Vector3) -> Result<()> {
                natives::try_set_entity_velocity(self, velocity.x, velocity.y, velocity.z)
            }

            /// The model hash, `GetEntityModel`.
            pub fn model(self) -> Result<u32> {
                natives::try_get_entity_model(self)
            }

            /// `GetEntityHealth`.
            pub fn health(self) -> Result<i32> {
                natives::try_get_entity_health(self)
            }

            /// `GetEntityMaxHealth`.
            pub fn max_health(self) -> Result<i32> {
                natives::try_get_entity_max_health(self)
            }

            /// `GetEntityPopulationType`.
            pub fn population_type(self) -> Result<i32> {
                natives::try_get_entity_population_type(self)
            }

            /// `GetEntityRoutingBucket`.
            pub fn routing_bucket(self) -> Result<i32> {
                natives::try_get_entity_routing_bucket(self)
            }

            /// `SetEntityRoutingBucket`.
            pub fn set_routing_bucket(self, bucket: i32) -> Result<()> {
                natives::try_set_entity_routing_bucket(self, bucket)
            }

            /// `FreezeEntityPosition`.
            pub fn freeze(self, frozen: bool) -> Result<()> {
                natives::try_freeze_entity_position(self, frozen)
            }

            /// The entity this one is attached to, `GetEntityAttachedTo`.
            pub fn attached_to(self) -> Result<Option<Entity>> {
                let handle = natives::try_get_entity_attached_to(self)?;
                Ok(non_null(handle, Entity))
            }

            /// The network ID, `NetworkGetNetworkIdFromEntity`.
            pub fn net_id(self) -> Result<i32> {
                natives::try_network_get_network_id_from_entity(self)
            }

            /// The player whose game simulates the entity,
            /// `NetworkGetEntityOwner`: `None` while the server owns it.
            pub fn owner(self) -> Result<Option<Player>> {
                let id = natives::try_network_get_entity_owner(self)?;
                Ok((id > 0).then(|| Player::new(id)))
            }

            /// The state bag of the entity, `Entity(entity).state`: see
            /// [`StateBag::entity`].
            pub fn state(self) -> Result<StateBag> {
                StateBag::entity(self)
            }

            /// Deletes the entity, `DeleteEntity`.
            pub fn delete(self) -> Result<()> {
                natives::try_delete_entity(self)
            }
        }

        impl EntityArg for $name {
            fn to_handle(&self) -> i32 {
                self.0
            }
        }

        impl From<$name> for i32 {
            fn from(entity: $name) -> i32 {
                entity.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Display::fmt(&self.0, f)
            }
        }
    };
}

handle_type! {
    /// An entity of any kind, by script handle: `Entity(handle)` in Lua.
    Entity
}

handle_type! {
    /// A ped, by script handle.
    Ped
}

handle_type! {
    /// A vehicle, by script handle.
    Vehicle
}

handle_type! {
    /// An object (a prop), by script handle.
    Object
}

macro_rules! kind_of_entity {
    ($name:ident, $kind:ident, $as:ident) => {
        impl From<$name> for Entity {
            fn from(entity: $name) -> Entity {
                Entity(entity.0)
            }
        }

        impl Entity {
            #[doc = concat!("The entity as a [`", stringify!($name), "`], `None` if it is not one.")]
            pub fn $as(self) -> Result<Option<$name>> {
                Ok((self.kind()? == EntityKind::$kind).then_some($name(self.0)))
            }
        }
    };
}

kind_of_entity!(Ped, Ped, as_ped);
kind_of_entity!(Vehicle, Vehicle, as_vehicle);
kind_of_entity!(Object, Object, as_object);

impl Ped {
    /// Creates a networked ped, `CreatePed`; `None` if the server made
    /// none. `ped_type` is that of the native, such as 4 for a civilian.
    pub fn create(
        ped_type: i32,
        model: impl HashArg,
        coords: Vector3,
        heading: f32,
    ) -> Result<Option<Ped>> {
        let handle = natives::try_create_ped(
            ped_type, model, coords.x, coords.y, coords.z, heading, true, true,
        )?;
        Ok(non_null(handle, Ped))
    }

    /// The vehicle the ped is in, or was in last if `last`,
    /// `GetVehiclePedIsIn`.
    pub fn vehicle(self, last: bool) -> Result<Option<Vehicle>> {
        let handle = natives::try_get_vehicle_ped_is_in(self, last)?;
        Ok(non_null(handle, Vehicle))
    }

    /// `IsPedInAnyVehicle`.
    pub fn is_in_any_vehicle(self) -> Result<bool> {
        natives::try_is_ped_in_any_vehicle(self)
    }

    /// Puts the ped in a seat, `SetPedIntoVehicle`: -1 is the driver.
    pub fn put_into(self, vehicle: Vehicle, seat: i32) -> Result<()> {
        natives::try_set_ped_into_vehicle(self, vehicle, seat)
    }

    /// Whether a player controls the ped, `IsPedAPlayer`.
    pub fn is_player(self) -> Result<bool> {
        natives::try_is_ped_a_player(self)
    }

    /// `GetPedArmour`.
    pub fn armour(self) -> Result<i32> {
        natives::try_get_ped_armour(self)
    }

    /// `SetPedArmour`.
    pub fn set_armour(self, amount: i32) -> Result<()> {
        natives::try_set_ped_armour(self, amount)
    }
}

impl Vehicle {
    /// Creates a networked vehicle with its type, `CreateVehicleServerSetter`:
    /// `kind` is `automobile`, `bike`, `boat`, `heli`, `plane`, `submarine`,
    /// `trailer` or `train`. `None` if the server made none.
    pub fn create(
        model: impl HashArg,
        kind: impl StrArg,
        coords: Vector3,
        heading: f32,
    ) -> Result<Option<Vehicle>> {
        let handle = natives::try_create_vehicle_server_setter(
            model, kind, coords.x, coords.y, coords.z, heading,
        )?;
        Ok(non_null(handle, Vehicle))
    }

    /// The ped in a seat, `GetPedInVehicleSeat`: -1 is the driver.
    pub fn ped_in_seat(self, seat: i32) -> Result<Option<Ped>> {
        let handle = natives::try_get_ped_in_vehicle_seat(self, seat)?;
        Ok(non_null(handle, Ped))
    }

    /// The type given at creation, such as `automobile`, `GetVehicleType`.
    pub fn vehicle_type(self) -> Result<Option<String>> {
        natives::try_get_vehicle_type(self)
    }

    /// `GetVehicleNumberPlateText`.
    pub fn plate(self) -> Result<Option<String>> {
        natives::try_get_vehicle_number_plate_text(self)
    }

    /// `SetVehicleNumberPlateText`.
    pub fn set_plate(self, text: impl StrArg) -> Result<()> {
        natives::try_set_vehicle_number_plate_text(self, text)
    }

    /// `GetVehicleDoorLockStatus`.
    pub fn door_lock_status(self) -> Result<i32> {
        natives::try_get_vehicle_door_lock_status(self)
    }

    /// `SetVehicleDoorsLocked`.
    pub fn set_doors_locked(self, status: i32) -> Result<()> {
        natives::try_set_vehicle_doors_locked(self, status)
    }

    /// `GetVehicleEngineHealth`.
    pub fn engine_health(self) -> Result<f32> {
        natives::try_get_vehicle_engine_health(self)
    }

    /// `GetVehicleBodyHealth`.
    pub fn body_health(self) -> Result<f32> {
        natives::try_get_vehicle_body_health(self)
    }

    /// The primary and secondary colours, `GetVehicleColours`.
    pub fn colours(self) -> Result<(i32, i32)> {
        natives::try_get_vehicle_colours(self)
    }
}

impl Object {
    /// Creates a networked object, `CreateObject`; `None` if the server
    /// made none, as with no clients connected.
    pub fn create(model: impl HashArg, coords: Vector3, door: bool) -> Result<Option<Object>> {
        let handle =
            natives::try_create_object(model, coords.x, coords.y, coords.z, true, true, door)?;
        Ok(non_null(handle, Object))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Error;

    #[test]
    fn handles() {
        let car = Vehicle::from_handle(131073);
        assert_eq!(car.handle(), 131073);
        assert_eq!(car.to_handle(), 131073);
        assert_eq!(Entity::from(car), Entity::from_handle(131073));
        assert_eq!(i32::from(car), 131073);
        assert_eq!(car.to_string(), "131073");
        assert_eq!(Ped::default().handle(), 0);
        assert_eq!(EntityKind::from_type(2), EntityKind::Vehicle);
        assert_eq!(EntityKind::from_type(0), EntityKind::None);
        assert_eq!(EntityKind::from_type(9), EntityKind::None);
    }

    #[test]
    fn serialized_as_handles() {
        let bytes = crate::msgpack::pack(&[Ped::from_handle(5), Ped::from_handle(6)]).unwrap();
        assert_eq!(bytes, crate::msgpack::pack(&[5, 6]).unwrap());
        let peds: Vec<Ped> = crate::msgpack::unpack(&bytes).unwrap();
        assert_eq!(peds, [Ped::from_handle(5), Ped::from_handle(6)]);
    }

    #[test]
    fn needs_the_host() {
        let car = Vehicle::from_handle(1);
        assert!(matches!(car.exists(), Err(Error::Abi { .. })));
        assert!(matches!(car.coords(), Err(Error::Abi { .. })));
        assert!(matches!(
            Entity::from(car).as_vehicle(),
            Err(Error::Abi { .. })
        ));
    }
}
