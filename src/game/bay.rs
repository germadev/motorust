//! The roadside of the Mediterranean bays ([`Bay`]), La Bahía and Turbo
//! Bay: seafront street lamps, whitewashed and painted village houses, red
//! and white lighthouses, sailing and motor yachts at anchor, and Turbo
//! Bay's seafront hotels and date palms.
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a circuit's file
//! writes it in its `themes` as `"bay": (...)`.
//!
//! All of them are Meshy's models, in the pack `bay` ([`PACK`], see
//! `docs/bay-props.md`), in place of what the engine builds of them: a
//! circuit with this theme writes its lamps, lighthouses, boats, hotels and
//! palms here and not in its `scenery`, and its houses are where the engine places them
//! (its `scenery`'s `houses`), each one of this theme's ([`Theme::spawn_house`]).

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::prelude::*;

use crate::game::mine::spawn_piece;
use motorust_engine::geometry::random01;
use motorust_engine::track::Track;
use motorust_engine::world::Assets3d;
use motorust_engine::world::prop_pack::PropPack;
use motorust_engine::world::props::{Footprint, House, row_points};
use motorust_engine::world::scenery::{Boat, BoatKind, Lighthouse, Row, Scenery};
use motorust_engine::world::terrain::{SEA_LEVEL, Terrain};
use motorust_engine::world::themes::Theme;

/// The pack of the bays' props made with Meshy (`assets/models/bay/`).
pub const PACK: &str = "bay";
/// Its pieces placed here.
const LAMP: &str = "bay_street_lamp";
const LAMP_GLASS: &str = "bay_lamp_glass";
const LIGHTHOUSE: &str = "bay_lighthouse";
const LIGHTHOUSE_GLASS: &str = "bay_lighthouse_glass";
const SAILBOAT: &str = "bay_sailboat";
const MOTOR_YACHT: &str = "bay_motor_yacht";
const PALM: &str = "bay_palm";
/// The seafront's hotels: a white tower, a coral block stepped back at
/// the top, a glass tower.
const HOTELS: [&str; 3] = ["tb_hotel_a", "tb_hotel_b", "tb_hotel_c"];
/// How much room a hotel takes beyond its half width (m), and a palm in
/// all (m), as round the engine's.
const HOTEL_MARGIN: f32 = 3.0;
const PALM_ROOM: f32 = 3.0;
/// The grand hotel, 80 m long with its terrace, and the room it takes, as
/// the engine's.
const GRAND_HOTEL: &str = "tb_grand_hotel";
const GRAND_HOTEL_ROOM: f32 = 45.0;
/// The buoy, floating to its middle; the fishing boat, its bow to +Z,
/// and how deep it sits; the jetty, its lamp's end to -Z, how long it is,
/// how high its walk stands over its foot and over the water, and the room
/// it takes ashore.
const BUOY: &str = "bay_buoy";
const BUOY_DRAUGHT: f32 = 0.8;
const FISHING_BOAT: &str = "bay_fishing_boat";
const FISHING_DRAUGHT: f32 = 0.5;
const PIER: &str = "bay_harbour_pier";
const PIER_LENGTH: f32 = 25.0;
const PIER_DECK: f32 = 7.0;
const PIER_FREEBOARD: f32 = 1.0;
const PIER_ROOM: f32 = 8.0;

/// Where the foot of a lamp's post is, from the piece's origin (m): its
/// arm and lantern reach out to +X from it.
const LAMP_FOOT: Vec3 = Vec3::new(-0.95, 0.0, 0.0);
/// How high the lighthouse is made (m): put smaller where the circuit asks
/// for a smaller one.
const LIGHTHOUSE_HEIGHT: f32 = 28.0;
/// How far round a lighthouse no tree grows, for each metre of its height
/// (as round the engine's).
const LIGHTHOUSE_CLEARING: f32 = 1.5;
/// How deep the boats sit in the sea (m): their keels' bottom below it.
const SAILBOAT_DRAUGHT: f32 = 1.0;
const YACHT_DRAUGHT: f32 = 0.8;
/// How far into the ground a house stands (m), so that no gap shows under
/// it where the ground is not quite level.
const HOUSE_SUNK: f32 = 0.3;

/// The roadside of a Mediterranean bay: its street lamps in rows, its
/// lighthouses, its boats at anchor, its seafront's hotels and palms, and
/// the houses it builds where the engine places them (`houses`, the kinds
/// they are chosen from).
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bay {
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub lamps: &'static [Row],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub lighthouses: &'static [Lighthouse],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub boats: &'static [Boat],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub houses: &'static [HouseKind],
    /// Rows of tall hotels facing the road, one of [`HOTELS`] each.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub hotels: &'static [Row],
    /// Rows of date palms.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub palms: &'static [Row],
    /// The grand hotel, as the engine's (`grand_hotel`): how far along the
    /// road and how far to its side, its front to the road.
    #[serde(default)]
    pub grand_hotel: Option<(f32, f32)>,
    /// Mooring buoys, in the sea.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub buoys: &'static [Vec2],
    /// Small fishing boats at anchor, their bows to `heading` (as the
    /// engine's boats').
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub fishing_boats: &'static [Moored],
    /// Stone jetties: where each meets the shore, and its far end (its
    /// lamp's) to `heading`, as a boat's bow, out to sea.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub piers: &'static [Moored],
}

/// Something in the water: where, and which way it points (its bow, or a
/// jetty's far end), as the engine's boats.
#[derive(Clone, Copy, Debug, serde::Deserialize)]
pub struct Moored {
    pub position: Vec2,
    pub heading: f32,
}

/// The houses of the pack.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Deserialize)]
pub enum HouseKind {
    /// Whitewashed, of one floor.
    Cottage,
    /// Whitewashed, of two floors, with a balcony.
    Village,
    /// Painted ochre, of two floors, with an outside stair to a roof
    /// terrace.
    Terrace,
    /// Painted cream, narrow, of three floors.
    TownHouse,
}

impl HouseKind {
    fn piece(self) -> &'static str {
        match self {
            HouseKind::Cottage => "bay_house_a",
            HouseKind::Village => "bay_house_b",
            HouseKind::Terrace => "bay_house_c",
            HouseKind::TownHouse => "bay_house_d",
        }
    }
}

impl Theme for Bay {
    fn packs() -> &'static [&'static str] {
        &[PACK]
    }

    /// Puts the lamps, the lighthouses and the boats in the world, and
    /// returns the ground round the lighthouses, where no house is put
    /// and no tree grows.
    fn spawn(
        &self,
        world: &mut ChildSpawnerCommands,
        track: &Track,
        terrain: &Terrain,
        scenery: &Scenery,
        assets: &mut Assets3d,
    ) -> Vec<Footprint> {
        // The pack's reference copied out of `assets`, so that its pieces can
        // be placed while `assets` is lent on.
        let packs = assets.packs;
        let pack = packs.get(PACK);
        let glow = assets.materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.95, 0.75),
            emissive: LinearRgba::rgb(6.0, 5.2, 2.6),
            ..default()
        });
        for row in self.lamps {
            spawn_lamps(world, track, terrain, scenery, row, pack, &glow, assets);
        }
        for boat in self.boats {
            spawn_piece(
                world,
                pack,
                boat_piece(boat.kind),
                boat_placed(boat),
                &mut assets.mirrored,
            );
        }
        let glass = pack.piece(LIGHTHOUSE_GLASS).mesh.clone();
        let mut taken: Vec<Footprint> = self
            .lighthouses
            .iter()
            .map(|lighthouse| {
                let placed = lighthouse_placed(terrain, lighthouse);
                spawn_piece(world, pack, LIGHTHOUSE, placed, &mut assets.mirrored);
                world.spawn((placed, Mesh3d(glass.clone()), MeshMaterial3d(glow.clone())));
                (lighthouse.position, lighthouse.height * LIGHTHOUSE_CLEARING)
            })
            .collect();
        for row in self.hotels {
            let reach_of = |name: &str| {
                let piece = pack.piece(name);
                (piece.high.x - piece.low.x).max(piece.high.z - piece.low.z) / 2.0
            };
            for (name, placed, room) in hotel_spots(track, terrain, row, reach_of) {
                spawn_piece(world, pack, name, placed, &mut assets.mirrored);
                taken.push((placed.translation.xz(), room));
            }
        }
        for &buoy in self.buoys {
            let random = random01((buoy.x * 7.0 + buoy.y * 13.0) as i32 as u32);
            let placed = Transform::from_xyz(buoy.x, SEA_LEVEL - BUOY_DRAUGHT, buoy.y)
                .with_rotation(Quat::from_rotation_y(random * TAU));
            spawn_piece(world, pack, BUOY, placed, &mut assets.mirrored);
        }
        for boat in self.fishing_boats {
            spawn_piece(
                world,
                pack,
                FISHING_BOAT,
                fishing_boat_placed(boat),
                &mut assets.mirrored,
            );
        }
        for pier in self.piers {
            spawn_piece(world, pack, PIER, pier_placed(pier), &mut assets.mirrored);
            taken.push((pier.position, PIER_ROOM));
        }
        if let Some((along, lateral)) = self.grand_hotel {
            let placed = grand_hotel_placed(track, terrain, along, lateral);
            spawn_piece(world, pack, GRAND_HOTEL, placed, &mut assets.mirrored);
            taken.push((placed.translation.xz(), GRAND_HOTEL_ROOM));
        }
        for row in self.palms {
            for placed in palm_spots(track, terrain, row) {
                spawn_piece(world, pack, PALM, placed, &mut assets.mirrored);
                taken.push((placed.translation.xz(), PALM_ROOM));
            }
        }
        taken
    }

    /// One of its houses where the engine has placed one, its front to the
    /// road, chosen by where it stands; none if it has no houses.
    fn spawn_house(
        &self,
        world: &mut ChildSpawnerCommands,
        house: &House,
        assets: &mut Assets3d,
    ) -> bool {
        let Some(kind) = house_kind(self.houses, house) else {
            return false;
        };
        let packs = assets.packs;
        spawn_piece(
            world,
            packs.get(PACK),
            kind.piece(),
            house_placed(house),
            &mut assets.mirrored,
        );
        true
    }
}

/// Which of `kinds` the house is, by where it stands.
fn house_kind(kinds: &[HouseKind], house: &House) -> Option<HouseKind> {
    if kinds.is_empty() {
        return None;
    }
    let seed = (house.position.x * 7.0 + house.position.y * 13.0).abs() as u32;
    let pick = (random01(seed + 31_000) * kinds.len() as f32) as usize;
    Some(kinds[pick.min(kinds.len() - 1)])
}

/// Where a house stands: on its ground floor, a little into the ground,
/// its front (the pieces' +Z) where the engine's faces, to the road (its
/// -Z turned by its heading).
fn house_placed(house: &House) -> Transform {
    Transform::from_xyz(house.position.x, house.base - HOUSE_SUNK, house.position.y)
        .with_rotation(Quat::from_rotation_y(house.heading + PI))
}

/// The piece of a kind of boat.
fn boat_piece(kind: BoatKind) -> &'static str {
    match kind {
        BoatKind::Sailboat => SAILBOAT,
        BoatKind::Yacht => MOTOR_YACHT,
    }
}

/// Where a boat floats: its bow where the engine's points (its -Z turned
/// by its heading), sunk to its waterline. The sailboat's bow is to the
/// piece's -X, the yacht's to its +X.
fn boat_placed(boat: &Boat) -> Transform {
    let (bow, draught) = match boat.kind {
        BoatKind::Sailboat => (-FRAC_PI_2, SAILBOAT_DRAUGHT),
        BoatKind::Yacht => (FRAC_PI_2, YACHT_DRAUGHT),
    };
    Transform::from_xyz(boat.position.x, SEA_LEVEL - draught, boat.position.y)
        .with_rotation(Quat::from_rotation_y(boat.heading + bow))
}

/// Where a fishing boat floats, its bow (+Z) turned as the engine's boats'.
fn fishing_boat_placed(boat: &Moored) -> Transform {
    Transform::from_xyz(
        boat.position.x,
        SEA_LEVEL - FISHING_DRAUGHT,
        boat.position.y,
    )
    .with_rotation(Quat::from_rotation_y(boat.heading + PI))
}

/// Where a jetty stands: from its foot on the shore out to `heading`, its
/// walk a little over the water.
fn pier_placed(pier: &Moored) -> Transform {
    let rotation = Quat::from_rotation_y(pier.heading);
    let out = (rotation * Vec3::NEG_Z).xz();
    let middle = pier.position + out * PIER_LENGTH / 2.0;
    Transform::from_xyz(middle.x, SEA_LEVEL + PIER_FREEBOARD - PIER_DECK, middle.y)
        .with_rotation(rotation)
}

/// Where a lighthouse stands, as tall as asked.
fn lighthouse_placed(terrain: &Terrain, lighthouse: &Lighthouse) -> Transform {
    let base = terrain.height(lighthouse.position);
    Transform::from_xyz(lighthouse.position.x, base, lighthouse.position.y)
        .with_scale(Vec3::splat(lighthouse.height / LIGHTHOUSE_HEIGHT))
}

/// Where each hotel of a row stands, which it is and the room it takes:
/// its front (+Z) to the road, on the lowest ground under it, as the
/// engine's (`reach_of` a piece: half its width or depth, the greater).
fn hotel_spots(
    track: &Track,
    terrain: &Terrain,
    row: &Row,
    reach_of: impl Fn(&str) -> f32,
) -> Vec<(&'static str, Transform, f32)> {
    row_points(track, row)
        .into_iter()
        .enumerate()
        .map(|(k, (index, point))| {
            let pick = (random01(k as u32 * 8 + 81_000) * HOTELS.len() as f32) as usize;
            let name = HOTELS[pick.min(HOTELS.len() - 1)];
            let reach = reach_of(name);
            let base = [Vec2::ZERO, Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
                .map(|offset| terrain.height(point + offset * reach))
                .into_iter()
                .fold(f32::INFINITY, f32::min);
            let toward = track.offset_point(index, 0.0) - point;
            let placed = Transform::from_xyz(point.x, base, point.y)
                .with_rotation(Quat::from_rotation_y(toward.x.atan2(toward.y)));
            (name, placed, reach + HOTEL_MARGIN)
        })
        .collect()
}

/// Where the grand hotel stands, as the engine's: on the ground at its
/// middle (its terrace's), its front to the road.
fn grand_hotel_placed(track: &Track, terrain: &Terrain, along: f32, lateral: f32) -> Transform {
    let index = track.index_at(along);
    let point = track.offset_point(index, lateral);
    let toward = track.offset_point(index, 0.0) - point;
    Transform::from_xyz(point.x, terrain.height(point), point.y)
        .with_rotation(Quat::from_rotation_y(toward.x.atan2(toward.y)))
}

/// Where each palm of a row stands, turned and sized each its own way, as
/// the engine's: none in the water.
fn palm_spots(track: &Track, terrain: &Terrain, row: &Row) -> Vec<Transform> {
    row_points(track, row)
        .into_iter()
        .enumerate()
        .filter(|(_, (_, point))| terrain.height(*point) >= terrain.water_level(*point) + 1.0)
        .map(|(k, (_, point))| {
            let random = |n: u32| random01(k as u32 * 8 + n + 71_000 + row.lateral as u32);
            Transform::from_xyz(point.x, terrain.height(point) - 0.2, point.y)
                .with_rotation(Quat::from_rotation_y(random(0) * TAU))
                .with_scale(Vec3::splat(0.85 + 0.35 * random(1)))
        })
        .collect()
}

/// Street lamps in a row, their arms over the road, as the engine's stand:
/// on a bridge's deck where the road crosses one, and none where the rock
/// rises behind the wall.
#[allow(clippy::too_many_arguments)]
fn spawn_lamps(
    world: &mut ChildSpawnerCommands,
    track: &Track,
    terrain: &Terrain,
    scenery: &Scenery,
    row: &Row,
    pack: &PropPack,
    glow: &Handle<StandardMaterial>,
    assets: &mut Assets3d,
) {
    let glass = pack.piece(LAMP_GLASS).mesh.clone();
    for placed in lamp_spots(track, terrain, scenery, row) {
        spawn_piece(world, pack, LAMP, placed, &mut assets.mirrored);
        world.spawn((placed, Mesh3d(glass.clone()), MeshMaterial3d(glow.clone())));
    }
}

/// Where each lamp of a row stands (see [`spawn_lamps`]): its post's foot
/// on the point of the row, its arm (+X) over the road.
fn lamp_spots(track: &Track, terrain: &Terrain, scenery: &Scenery, row: &Row) -> Vec<Transform> {
    let lap = track.lap_length();
    row_points(track, row)
        .into_iter()
        .filter_map(|(index, point)| {
            let road = track.surface_point(index, row.side.sign() * row.lateral).y;
            let on_deck = scenery.bridges.iter().any(|bridge| {
                bridge
                    .span
                    .contains(index as f32 * track.step_length(), lap)
            });
            let base = if on_deck { road } else { terrain.height(point) };
            if base - road > 1.5 {
                return None;
            }
            let (_, heading) = track.pose_at(index);
            let facing = if row.side.sign() > 0.0 {
                heading
            } else {
                heading + PI
            };
            let rotation = Quat::from_rotation_y(facing);
            let foot = Vec3::new(point.x, base, point.y);
            Some(Transform::from_translation(foot - rotation * LAMP_FOOT).with_rotation(rotation))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::CIRCUITS;
    use motorust_engine::bike::model::imported::read;
    use motorust_engine::world::prop_pack::bounds;

    /// The props' pack, read as the game reads it.
    fn pack() -> Vec<(String, Mesh)> {
        crate::game::register();
        read(motorust_engine::content::file(&format!(
            "models/{PACK}/props.bin"
        )))
        .meshes
        .into_iter()
        .map(|piece| (piece.name, piece.mesh))
        .collect()
    }

    fn piece(name: &str) -> Mesh {
        pack()
            .into_iter()
            .find(|(piece, _)| piece == name)
            .unwrap_or_else(|| panic!("{name} is in the pack"))
            .1
    }

    /// The bays' circuits, each with its theme.
    fn bays() -> Vec<(&'static str, &'static Bay)> {
        CIRCUITS
            .iter()
            .filter_map(|circuit| Some((circuit.name, circuit.scenery.themes.get::<Bay>()?)))
            .collect()
    }

    #[test]
    fn the_pack_has_every_piece_the_theme_places() {
        let names: Vec<String> = pack().into_iter().map(|(name, _)| name).collect();
        let houses = [
            HouseKind::Cottage,
            HouseKind::Village,
            HouseKind::Terrace,
            HouseKind::TownHouse,
        ]
        .map(HouseKind::piece);
        for name in [
            LAMP,
            LAMP_GLASS,
            LIGHTHOUSE,
            LIGHTHOUSE_GLASS,
            SAILBOAT,
            MOTOR_YACHT,
            PALM,
        ]
        .into_iter()
        .chain(houses)
        .chain(HOTELS)
        {
            assert!(
                names.iter().any(|piece| piece == name),
                "{name} is not in the pack"
            );
        }
    }

    #[test]
    fn la_bahia_and_turbo_bay_have_their_lamps_lighthouses_boats_and_houses_from_the_theme() {
        let bays = bays();
        assert_eq!(bays.len(), 2, "La Bahía and Turbo Bay have the theme");
        for circuit in CIRCUITS.iter() {
            let Some(bay) = circuit.scenery.themes.get::<Bay>() else {
                continue;
            };
            let scenery = &circuit.scenery;
            assert!(!bay.lamps.is_empty() && !bay.lighthouses.is_empty() && !bay.boats.is_empty());
            assert!(
                !bay.houses.is_empty(),
                "{}: its houses are the theme's",
                circuit.name
            );
            assert!(
                scenery.lamps.is_empty()
                    && scenery.lighthouses.is_empty()
                    && scenery.boats.is_empty()
                    && scenery.hotels.is_empty()
                    && scenery.palms.is_empty()
                    && scenery.buoys.is_empty()
                    && scenery.grand_hotel.is_none(),
                "{}: the engine builds none of the theme's",
                circuit.name
            );
            assert!(
                scenery.houses.max > 0,
                "{}: the engine still places its houses",
                circuit.name
            );
        }
    }

    #[test]
    fn a_lamps_post_stands_on_its_foot_and_its_lantern_hangs_out_over_the_road() {
        let (post, _) = bounds(&piece(LAMP));
        let (glass_low, glass_high) = bounds(&piece(LAMP_GLASS));
        assert!(
            (post.x - (LAMP_FOOT.x - 0.6)).abs() < 0.2,
            "the post's foot at its -X side"
        );
        let lantern = (glass_low.x + glass_high.x) / 2.0 - LAMP_FOOT.x;
        assert!(lantern > 1.5, "the lantern {lantern} m out from the post");
        assert!(glass_low.y > 5.0, "the lantern up by the arm");
    }

    #[test]
    fn a_lamp_turned_to_either_side_holds_its_arm_over_the_road() {
        for circuit in CIRCUITS.iter() {
            let Some(bay) = circuit.scenery.themes.get::<Bay>() else {
                continue;
            };
            let track = Track::new(&circuit.layout);
            for row in bay.lamps {
                for (index, point) in row_points(&track, row).into_iter().take(5) {
                    let (_, heading) = track.pose_at(index);
                    let facing = if row.side.sign() > 0.0 {
                        heading
                    } else {
                        heading + PI
                    };
                    let arm = Quat::from_rotation_y(facing) * Vec3::X;
                    let middle = track.offset_point(index, 0.0);
                    let toward = (middle - point).normalize();
                    assert!(
                        arm.x * toward.x + arm.z * toward.y > 0.9,
                        "{}: a lamp's arm over the road",
                        circuit.name
                    );
                }
            }
        }
    }

    #[test]
    fn boats_point_their_bows_as_the_engine_does_and_float() {
        for kind in [BoatKind::Sailboat, BoatKind::Yacht] {
            let boat = Boat {
                position: Vec2::ZERO,
                heading: 0.7,
                kind,
            };
            let placed = boat_placed(&boat);
            let (low, high) = bounds(&piece(boat_piece(kind)));
            // The bow: the far end of the piece along its length.
            let end = match kind {
                BoatKind::Sailboat => Vec3::new(low.x, 0.0, 0.0),
                BoatKind::Yacht => Vec3::new(high.x, 0.0, 0.0),
            };
            let bow = placed.rotation * end;
            let engine = Quat::from_rotation_y(boat.heading) * Vec3::NEG_Z;
            assert!(bow.normalize().dot(engine) > 0.99, "{kind:?}'s bow");
            assert!(placed.translation.y < SEA_LEVEL, "{kind:?} sits in the sea");
        }
    }

    #[test]
    fn turbo_bays_hotels_face_the_road_and_its_palms_stand_on_land() {
        let circuit = CIRCUITS
            .iter()
            .find(|circuit| {
                circuit
                    .scenery
                    .themes
                    .get::<Bay>()
                    .is_some_and(|bay| !bay.hotels.is_empty())
            })
            .expect("Turbo Bay has its hotels");
        let bay = circuit.scenery.themes.get::<Bay>().unwrap();
        let track = Track::new(&circuit.layout);
        let terrain = Terrain::new(&track, &circuit.scenery);
        let reach_of = |name: &str| {
            let (low, high) = bounds(&piece(name));
            (high.x - low.x).max(high.z - low.z) / 2.0
        };
        let mut hotels = 0;
        for row in bay.hotels {
            for (name, placed, room) in hotel_spots(&track, &terrain, row, reach_of) {
                let at = placed.translation.xz();
                let nearest = track.nearest(at);
                let front = placed.rotation * Vec3::Z;
                let toward = (nearest.point - at).normalize();
                assert!(
                    front.x * toward.x + front.z * toward.y > 0.9,
                    "{name} faces the road"
                );
                assert!(
                    nearest.distance > room - HOTEL_MARGIN + 11.5,
                    "{name} clear of the road"
                );
                hotels += 1;
            }
        }
        assert!(hotels >= 5, "a seafront of hotels");
        let mut palms = 0;
        for row in bay.palms {
            for placed in palm_spots(&track, &terrain, row) {
                let at = placed.translation.xz();
                assert!(terrain.height(at) >= terrain.water_level(at) + 1.0);
                palms += 1;
            }
        }
        assert!(palms >= 20, "palms along the seafront");
    }

    #[test]
    fn turbo_bays_grand_hotel_is_the_theme_s_and_faces_the_road_clear_of_it() {
        let circuit = CIRCUITS
            .iter()
            .find(|circuit| {
                circuit
                    .scenery
                    .themes
                    .get::<Bay>()
                    .is_some_and(|bay| bay.grand_hotel.is_some())
            })
            .expect("Turbo Bay has its grand hotel");
        assert!(
            circuit.scenery.grand_hotel.is_none(),
            "not the engine's too"
        );
        let (along, lateral) = circuit
            .scenery
            .themes
            .get::<Bay>()
            .unwrap()
            .grand_hotel
            .unwrap();
        let track = Track::new(&circuit.layout);
        let terrain = Terrain::new(&track, &circuit.scenery);
        let placed = grand_hotel_placed(&track, &terrain, along, lateral);
        let at = placed.translation.xz();
        let nearest = track.nearest(at);
        let front = placed.rotation * Vec3::Z;
        let toward = (nearest.point - at).normalize();
        assert!(
            front.x * toward.x + front.z * toward.y > 0.9,
            "it faces the road"
        );
        let (low, high) = bounds(&piece(GRAND_HOTEL));
        assert!(
            (high.x - low.x - 80.0).abs() < 0.1,
            "as long as {}",
            high.x - low.x
        );
        // Its terrace's front well off the road.
        assert!(
            nearest.distance - high.z > 20.0,
            "{} m off",
            nearest.distance - high.z
        );
        assert!(GRAND_HOTEL_ROOM > (high.x - low.x) / 2.0);
    }

    #[test]
    fn buoys_and_boats_float_in_the_sea_and_jetties_reach_out_into_it_from_the_shore() {
        for circuit in CIRCUITS.iter() {
            let Some(bay) = circuit.scenery.themes.get::<Bay>() else {
                continue;
            };
            let name = circuit.name;
            let track = Track::new(&circuit.layout);
            let terrain = Terrain::new(&track, &circuit.scenery);
            // Deep enough under each that it floats and does not stand on
            // the bottom (a boat's keel 1.5 m below its waterline).
            let afloat = |at: Vec2, depth: f32| terrain.height(at) < SEA_LEVEL - depth;
            for &buoy in bay.buoys {
                assert!(
                    afloat(buoy, BUOY_DRAUGHT + 0.3),
                    "{name}: the buoy at {buoy}"
                );
            }
            for boat in bay.fishing_boats {
                assert!(
                    afloat(boat.position, 1.0),
                    "{name}: the fishing boat at {}",
                    boat.position
                );
                let bow = fishing_boat_placed(boat).rotation * Vec3::Z;
                let engine = Quat::from_rotation_y(boat.heading) * Vec3::NEG_Z;
                assert!(
                    bow.dot(engine) > 0.99,
                    "{name}: its bow as the engine's boats'"
                );
            }
            for boat in bay.boats {
                assert!(
                    afloat(boat.position, 1.5),
                    "{name}: the boat at {}",
                    boat.position
                );
            }
            assert!(
                !bay.buoys.is_empty() && !bay.fishing_boats.is_empty() && !bay.piers.is_empty()
            );
            for pier in bay.piers {
                let placed = pier_placed(pier);
                let out = (placed.rotation * Vec3::NEG_Z).xz();
                let end = pier.position + out * PIER_LENGTH;
                let water = SEA_LEVEL;
                assert!(
                    terrain.height(pier.position) > water - 0.5,
                    "{name}: its foot ashore"
                );
                assert!(
                    terrain.height(end) < water - 1.5,
                    "{name}: its end in the sea"
                );
                let deck = placed.translation.y + PIER_DECK;
                assert!((deck - water - PIER_FREEBOARD).abs() < 0.01);
                // Its walk over the shore where it starts, not buried.
                assert!(
                    terrain.height(pier.position) < deck + 0.5,
                    "{name}: its walk over the beach"
                );
                assert!(
                    track.nearest(pier.position).distance > 15.0,
                    "{name}: off the road"
                );
                // Its lamp at its far end.
                let (low, high) = bounds(&piece(PIER));
                assert!((high.z - low.z - PIER_LENGTH).abs() < 0.1);
            }
        }
    }

    #[test]
    fn houses_face_the_road_and_stand_on_their_ground() {
        let house = House {
            position: Vec2::new(10.0, 20.0),
            heading: 0.4,
            width: 10.0,
            depth: 8.0,
            floors: 1,
            base: 3.0,
            paint: Color::WHITE,
        };
        let placed = house_placed(&house);
        let front = placed.rotation * Vec3::Z;
        let engine = Quat::from_rotation_y(house.heading) * Vec3::NEG_Z;
        assert!(front.dot(engine) > 0.999, "the front where the engine's is");
        assert!((placed.translation.y - (house.base - HOUSE_SUNK)).abs() < 1e-5);
        assert_eq!(house_kind(&[], &house), None, "no houses, the engine's");
        assert!(house_kind(&[HouseKind::Cottage, HouseKind::Village], &house).is_some());
    }

    #[test]
    fn the_pieces_fit_what_they_stand_for() {
        for kind in [
            HouseKind::Cottage,
            HouseKind::Village,
            HouseKind::Terrace,
            HouseKind::TownHouse,
        ] {
            let (low, high) = bounds(&piece(kind.piece()));
            let size = high - low;
            // Within the smallest of the engine's places for a house (9 x 7 m).
            assert!(size.x < 9.0 && size.z < 7.0, "{kind:?} is {size}");
        }
        let (low, high) = bounds(&piece(LIGHTHOUSE));
        assert!((high.y - low.y - LIGHTHOUSE_HEIGHT).abs() < 0.1);
    }
}
