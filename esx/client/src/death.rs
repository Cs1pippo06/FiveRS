// SPDX-License-Identifier: GPL-3.0-only
//! The death of the player (client/modules/death.lua): `esx:onPlayerDeath`
//! with the killer and the cause.

use fivers::natives::client as natives;
use fivers::prelude::*;
use fivers::Value;

use crate::data;
use crate::lua::obj;
use crate::util::round_to;

fn rounded(v: fivers::Vector3) -> Value {
    obj(vec![
        ("x", round_to(v.x as f64, 1)),
        ("y", round_to(v.y as f64, 1)),
        ("z", round_to(v.z as f64, 1)),
    ])
}

fn died() {
    let ped = data::ped();
    let killer_entity = natives::get_ped_source_of_death(ped);
    let death_cause = natives::get_ped_cause_of_death(ped);
    let killer_id = natives::network_get_player_index_from_ped(killer_entity);
    let killer_server_id = natives::get_player_server_id(killer_id);
    let is_active = natives::network_is_player_active(killer_id);

    let data = if killer_entity != ped && is_active {
        let victim = natives::get_entity_coords(ped, false);
        let killer = natives::get_entity_coords(killer_entity, false);
        let distance = ((victim.x - killer.x).powi(2)
            + (victim.y - killer.y).powi(2)
            + (victim.z - killer.z).powi(2))
        .sqrt();
        obj(vec![
            ("victimCoords", rounded(victim)),
            ("killerCoords", rounded(killer)),
            ("killedByPlayer", Value::Boolean(true)),
            ("deathCause", Value::from(death_cause)),
            ("distance", round_to(distance as f64, 1)),
            ("killerServerId", Value::from(killer_server_id)),
            ("killerClientId", Value::from(killer_id)),
        ])
    } else {
        let coords = natives::get_entity_coords(ped, false);
        obj(vec![
            ("victimCoords", rounded(coords)),
            ("killedByPlayer", Value::Boolean(false)),
            ("deathCause", Value::from(death_cause)),
        ])
    };
    let _ = events::trigger_event("esx:onPlayerDeath", &(data.clone(),));
    let _ = events::trigger_server_event("esx:onPlayerDeath", &(data,));
}

pub fn register() {
    events::on("esx:onPlayerSpawn", || {
        spawn_now(async {
            while !data::is_loaded() {
                wait(0).await;
            }
            while data::is_loaded() && !data::is_dead() {
                let ped = data::ped();
                if natives::does_entity_exist(ped)
                    && (natives::is_ped_dead_or_dying(ped, true)
                        || natives::is_ped_fatally_injured(ped))
                {
                    died();
                    break;
                }
                wait(250).await;
            }
        });
    });
}
