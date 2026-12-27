//! Woods made in code for any circuit ([`Woods`]): what grows round the
//! Mediterranean, in the woods and on the moors of the north, in the deserts
//! of the American West, and on a tropical island in its flowers (see
//! [`plants`]), and their rock faces ([`crags`]). A circuit's file says what grows where, in its [`Grove`]s, in
//! place of the engine's trees (its `trees: []`).
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a circuit's
//! file writes it in its `themes` as `"woods": (...)`. It is the last put in
//! the world, clear of the houses and of what the other themes have put by
//! the road.

use bevy::prelude::*;

use super::forest::{Grove, planted};
use super::middle_earth::MiddleEarth;
use crags::Crag;
use motorust_engine::track::Track;
use motorust_engine::world::Assets3d;
use motorust_engine::world::props::Footprint;
use motorust_engine::world::scenery::Scenery;
use motorust_engine::world::terrain::Terrain;
use motorust_engine::world::themes::{Stage, Theme};
use plants::Plant;

pub mod crags;
pub mod plants;

/// A circuit's woods, and where they leave the view open: about each point,
/// so many metres.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Woods {
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak")]
    pub groves: &'static [Grove<Plant>],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub open: &'static [(Vec2, f32)],
    /// Its rock faces with their relief.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub crags: &'static [Crag],
}

impl Theme for Woods {
    fn stage(&self) -> Stage {
        Stage::AfterHouses
    }

    fn spawn(
        &self,
        world: &mut ChildSpawnerCommands,
        track: &Track,
        terrain: &Terrain,
        scenery: &Scenery,
        assets: &mut Assets3d,
    ) -> Vec<Footprint> {
        crags::spawn(world, track, terrain, self.crags, assets);
        let mut taken = std::mem::take(&mut assets.occupied);
        taken.extend(self.open);
        let before = taken.len();
        // Middle-earth's landmarks are seen from afar over what is low.
        let views = (scenery.themes.get::<MiddleEarth>())
            .map_or(Vec::new(), |middle_earth| middle_earth.views(track));
        planted(
            world,
            track,
            (terrain, scenery.snow),
            self.groves,
            (&mut taken, &views),
            assets,
        );
        taken.split_off(before)
    }
}
