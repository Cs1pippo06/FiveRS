// SPDX-License-Identifier: GPL-3.0-only
//! Game helpers (client/modules/game/utils.lua and vehicle_types.lua): text
//! in the world, the input string of a command, the type of a vehicle model.

use fivers::natives::client as natives;
use fivers::{joaat, Value};

use crate::lua::{self, str_of, Num};

/// `ESX.Game.Utils.DrawText3D(coords, text, size, font)`.
pub fn draw_text_3d(at: (f32, f32, f32), text: &str, size: f32, font: i32) {
    let cam = natives::get_final_rendered_cam_coord();
    let distance =
        ((at.0 - cam.x).powi(2) + (at.1 - cam.y).powi(2) + (at.2 - cam.z).powi(2)).sqrt() as f64;

    let mut scale = (size as f64 / distance) * 2.0;
    let fov = (1.0 / natives::get_gameplay_cam_fov() as f64) * 100.0;
    scale *= fov;

    natives::set_text_scale(0.0, (0.55 * scale) as f32);
    natives::set_text_font(font);
    natives::set_text_proportional(true);
    natives::set_text_colour(255, 255, 255, 215);
    natives::begin_text_command_display_text("STRING");
    natives::set_text_centre(true);
    natives::add_text_component_substring_player_name(text);
    natives::set_draw_origin(at.0, at.1, at.2, 0);
    natives::end_text_command_display_text(0.0, 0.0);
    natives::clear_draw_origin();
}

/// `ESX.HashString(str)`: `~INPUT_<hash>~`, the key of a command mapping.
pub fn hash_string(text: &str) -> String {
    format!("~INPUT_{:X}~", joaat(text))
}

const MISMATCHED: [(&str, &str); 33] = [
    ("airtug", "automobile"),
    ("avisa", "submarine"),
    ("blimp", "heli"),
    ("blimp2", "heli"),
    ("blimp3", "heli"),
    ("caddy", "automobile"),
    ("caddy2", "automobile"),
    ("caddy3", "automobile"),
    ("chimera", "automobile"),
    ("docktug", "automobile"),
    ("forklift", "automobile"),
    ("kosatka", "submarine"),
    ("mower", "automobile"),
    ("policeb", "bike"),
    ("ripley", "automobile"),
    ("rrocket", "automobile"),
    ("sadler", "automobile"),
    ("sadler2", "automobile"),
    ("scrap", "automobile"),
    ("slamtruck", "automobile"),
    ("Stryder", "automobile"),
    ("submersible", "submarine"),
    ("submersible2", "submarine"),
    ("thruster", "heli"),
    ("towtruck", "automobile"),
    ("towtruck2", "automobile"),
    ("tractor", "automobile"),
    ("tractor2", "automobile"),
    ("tractor3", "automobile"),
    ("trailersmall2", "trailer"),
    ("utillitruck", "automobile"),
    ("utillitruck2", "automobile"),
    ("utillitruck3", "automobile"),
];

/// `ESX.GetVehicleTypeClient(model)`: the type, or false for a model that
/// is not a vehicle of the game.
pub fn vehicle_type(model: &Value) -> Value {
    let hash = match str_of(model) {
        Some(name) => joaat(name),
        None => Num::of(model).map(|n| n.f() as i64 as u32).unwrap_or(0),
    };
    if !natives::is_model_in_cdimage(hash) || !natives::is_model_a_vehicle(hash) {
        return Value::Boolean(false);
    }
    if let Some((_, kind)) = MISMATCHED.iter().find(|(name, _)| joaat(name) == hash) {
        return lua::s(*kind);
    }
    let kind = match natives::get_vehicle_class_from_name(hash) {
        8 | 13 => "bike",
        11 => "trailer",
        14 => "boat",
        15 => "heli",
        16 => "plane",
        21 => "train",
        _ => "automobile",
    };
    lua::s(kind)
}
