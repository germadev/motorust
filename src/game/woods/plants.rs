//! What grows in the woods any circuit may have (see [`crate::game::woods`]),
//! made in code as Japan's and the jungle's are ([`crate::game::forest`]).

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use crate::game::forest::{Flora, Growth, Leaves};
use crate::game::jungle::kit::{
    BARK, PALE_BARK, RED_BARK, bark_of, blade_of, crown_of, frond_of, lances_of, needles_of,
    ribbed_of, sheet, spray_of, stone_of,
};
use crate::game::shapes::{Paint, curve, rope};
use motorust_engine::geometry::{fbm, random01, smoothstep};

/// Every one of them, so that none is told of in one place and not in
/// another.
macro_rules! plants {
    ($($(#[$about:meta])* $plant:ident),+ $(,)?) => {
        /// What grows, each in a few shapes.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
        pub enum Plant {
            $($(#[$about])* $plant),+
        }

        const EVERY: &[Plant] = &[$(Plant::$plant),+];
    };
}

plants! {
    // Round the Mediterranean.
    /// Its umbrella of needles on a bare trunk.
    StonePine,
    /// A pine of the coast, bent by the wind.
    AleppoPine,
    Cypress,
    Olive,
    HolmOak,
    Poplar,
    /// In blossom.
    Almond,
    DatePalm,
    FanPalm,
    Oleander,
    /// In its yellow flowers.
    Broom,
    /// The low scrub of the hills: rosemary, lentisk, a little lavender.
    Garrigue,
    Lavender,
    Agave,
    PricklyPear,
    /// Several as one, for the hills and what is far off: pines and oaks.
    PineWood,
    /// Pale limestone, bare.
    Limestone,

    // The north.
    Oak,
    Beech,
    Birch,
    Spruce,
    /// Laden with snow: what a spruce is up by the snow line.
    SnowySpruce,
    /// The giants of an old forest, their trunks bare up to where the light
    /// is.
    Giant,
    /// A beech turned, copper and gold; and a maple, red.
    CopperBeech,
    RedMaple,
    /// A silver trunk under a golden crown, taller than any other.
    Mallorn,
    /// Several as one: oaks and beeches; spruces; and those turned.
    Woodland,
    SpruceWood,
    SnowySpruceWood,
    TurnedWood,
    Hawthorn,
    Gorse,
    Heather,
    Bracken,
    Granite,

    // The desert.
    Saguaro,
    JoshuaTree,
    Ocotillo,
    Yucca,
    BarrelCactus,
    Sagebrush,
    /// Straw-coloured, in tufts.
    DryGrass,
    /// A tree dead long ago, bleached.
    Snag,
    Juniper,
    Sandstone,

    // A tropical island in its flowers.
    FlameTree,
    Jacaranda,
    Banyan,
    Banana,
    Bougainvillea,
    Hibiscus,
    /// Big leaves in the shade.
    Broadleaves,
    /// Several as one.
    TropicalWood,
}

impl Flora for Plant {
    const ALL: &'static [Plant] = EVERY;

    fn room(self) -> f32 {
        use Plant::*;
        match self {
            PineWood | Woodland | SpruceWood | SnowySpruceWood | TurnedWood | TropicalWood => 6.0,
            Mallorn | Giant | Banyan => 3.0,
            StonePine | HolmOak | Oak | Beech | CopperBeech | FlameTree | Jacaranda => 2.6,
            AleppoPine | Olive | RedMaple | Almond | JoshuaTree => 2.1,
            Limestone | Granite | Sandstone => 2.1,
            Cypress | Poplar | Birch | Spruce | SnowySpruce | DatePalm | FanPalm | Hawthorn
            | Juniper | Snag | Saguaro | Bougainvillea => 1.5,
            _ => 0.6,
        }
    }

    fn seen(self) -> Option<f32> {
        use Plant::*;
        match self {
            Limestone | Granite | Sandstone => Some(420.0),
            Hawthorn | Juniper | Bougainvillea | Oleander | Snag => Some(320.0),
            PricklyPear | Banana | Broom | Gorse | Ocotillo => Some(230.0),
            Garrigue | Agave | Hibiscus | Yucca | BarrelCactus | Sagebrush => Some(170.0),
            Lavender | Heather | Bracken | DryGrass | Broadleaves => Some(130.0),
            _ => None,
        }
    }

    fn shades(self) -> bool {
        use Plant::*;
        self.lightens() && self.room() < 6.0
            || matches!(
                self,
                Limestone
                    | Granite
                    | Sandstone
                    | Hawthorn
                    | Juniper
                    | Bougainvillea
                    | Oleander
                    | Snag
                    | PricklyPear
                    | Yucca
                    | Banana
            )
    }

    fn laden(self) -> Option<Plant> {
        match self {
            Plant::Spruce => Some(Plant::SnowySpruce),
            Plant::SpruceWood => Some(Plant::SnowySpruceWood),
            _ => None,
        }
    }

    fn grow(self, grow: &mut Growth, seed: u32) {
        match self {
            Plant::StonePine => stone_pine(grow, seed),
            Plant::AleppoPine => bent_pine(grow, seed),
            Plant::Cypress => spire(grow, &CYPRESS, (8.5, 5.0), 0.72, true, seed),
            Plant::Poplar => spire(grow, &POPLAR, (11.0, 5.0), 1.15, false, seed),
            Plant::Olive => olive(grow, seed),
            Plant::HolmOak => broad(grow, &HOLM, &BROAD_OAK, seed),
            Plant::Oak => broad(grow, &OAKS, &BROAD_OAK, seed),
            Plant::Beech => broad(grow, &BEECHES, &TALL_BEECH, seed),
            Plant::CopperBeech => broad(grow, &COPPER, &TALL_BEECH, seed),
            Plant::RedMaple => broad(grow, &REDS, &LOW_MAPLE, seed),
            Plant::Mallorn => broad(grow, &GOLDS, &MALLORN, seed),
            Plant::Almond => broad(grow, &BLOSSOM, &LOW_ALMOND, seed),
            Plant::FlameTree => broad(grow, &FLAMES, &PARASOL, seed),
            Plant::Jacaranda => broad(grow, &VIOLETS, &PARASOL, seed),
            Plant::Banyan => broad(grow, &TROPICS, &BROAD_BANYAN, seed),
            Plant::Birch => birch(grow, seed),
            Plant::Spruce => spruce(grow, (13.0, 7.0), 0.1, false, seed),
            Plant::SnowySpruce => spruce(grow, (12.0, 6.0), 0.06, true, seed),
            Plant::Giant => giant(grow, seed),
            Plant::DatePalm => palm(grow, (6.5, 5.0), (3.3, 0.46), 24, seed),
            Plant::FanPalm => palm(grow, (3.0, 3.0), (1.7, 0.5), 20, seed),
            Plant::Oleander => bush(grow, &LAUREL, Some(&PINKS), (1.35, 1.15), 5, seed),
            Plant::Broom => bush(grow, &BROOM, Some(&YELLOWS), (0.95, 0.95), 4, seed),
            Plant::Gorse => bush(grow, &GORSE, Some(&YELLOWS), (0.95, 0.75), 4, seed),
            Plant::Garrigue => bush(grow, &SCRUB, None, (0.85, 0.5), 4, seed),
            Plant::Lavender => bush(grow, &SAGE, Some(&LILACS), (0.6, 0.42), 3, seed),
            Plant::Heather => bush(grow, &HEATH, Some(&HEATHER), (0.75, 0.34), 4, seed),
            Plant::Sagebrush => bush(grow, &SAGE, None, (0.75, 0.5), 3, seed),
            Plant::Hawthorn => bush(grow, &OAKS, None, (1.5, 1.6), 5, seed),
            Plant::Juniper => bush(grow, &JUNIPER, None, (1.3, 1.5), 5, seed),
            Plant::Bougainvillea => bush(grow, &LAUREL, Some(&MAGENTAS), (1.5, 1.4), 5, seed),
            Plant::Hibiscus => bush(grow, &TROPICS, Some(&SCARLETS), (0.9, 0.85), 4, seed),
            Plant::Agave => agave(grow, seed),
            Plant::PricklyPear => prickly_pear(grow, seed),
            Plant::Bracken => {
                grow.crown(0.04 * Vec3::Y, 9, (1.05, 0.21), 0.6, &FERNS, 4, seed);
            }
            Plant::Broadleaves => {
                grow.crown(0.1 * Vec3::Y, 9, (1.4, 0.36), 0.72, &BIG_LEAVES, 4, seed);
                grow.crown(0.5 * Vec3::Y, 5, (1.0, 0.3), 0.6, &BIG_LEAVES, 4, seed + 70);
            }
            Plant::Banana => banana(grow, seed),
            Plant::Saguaro => saguaro(grow, seed),
            Plant::JoshuaTree => joshua_tree(grow, seed),
            Plant::Ocotillo => ocotillo(grow, seed),
            Plant::Yucca => yucca(grow, seed),
            Plant::BarrelCactus => barrel(grow, seed),
            Plant::DryGrass => dry_grass(grow, seed),
            Plant::Snag => snag(grow, seed),
            Plant::PineWood => wood(grow, &[&PINES, &PINES, &HOLM], needles_of, seed),
            Plant::Woodland => wood(grow, &[&OAKS, &BEECHES, &OAKS], spray_of, seed),
            Plant::TurnedWood => wood(grow, &[&COPPER, &REDS, &GOLDS, &COPPER], spray_of, seed),
            Plant::TropicalWood => wood(grow, &[&TROPICS, &TROPICS, &LAUREL], spray_of, seed),
            Plant::SpruceWood => spruce_wood(grow, false, seed),
            Plant::SnowySpruceWood => spruce_wood(grow, true, seed),
            Plant::Limestone => rocks(grow, stone_of(0.66, 0.61, 0.52), seed),
            Plant::Granite => rocks(grow, stone_of(0.43, 0.43, 0.41), seed),
            Plant::Sandstone => rocks(grow, stone_of(0.62, 0.39, 0.26), seed),
        }
    }
}

/// The colours of their leaves, as photographs have them: darker and greyer
/// than one thinks of them.
const PINES: [Color; 3] = [
    crown_of(0.213, 0.312, 0.125),
    crown_of(0.275, 0.362, 0.138),
    crown_of(0.175, 0.263, 0.125),
];
const CYPRESS: [Color; 3] = [
    crown_of(0.125, 0.2, 0.1),
    crown_of(0.163, 0.237, 0.112),
    crown_of(0.112, 0.175, 0.1),
];
const POPLAR: [Color; 3] = [
    crown_of(0.27, 0.35, 0.12),
    crown_of(0.32, 0.39, 0.15),
    crown_of(0.23, 0.31, 0.12),
];
const OLIVES: [Color; 3] = [
    crown_of(0.33, 0.37, 0.25),
    crown_of(0.39, 0.42, 0.3),
    crown_of(0.27, 0.32, 0.2),
];
const HOLM: [Color; 4] = [
    crown_of(0.2, 0.263, 0.112),
    crown_of(0.263, 0.312, 0.15),
    crown_of(0.163, 0.225, 0.1),
    crown_of(0.312, 0.35, 0.175),
];
const OAKS: [Color; 4] = [
    crown_of(0.241, 0.333, 0.103),
    crown_of(0.31, 0.38, 0.127),
    crown_of(0.196, 0.287, 0.092),
    crown_of(0.368, 0.402, 0.149),
];
const BEECHES: [Color; 4] = [
    crown_of(0.29, 0.38, 0.11),
    crown_of(0.34, 0.42, 0.14),
    crown_of(0.23, 0.33, 0.1),
    crown_of(0.4, 0.42, 0.14),
];
const COPPER: [Color; 5] = [
    crown_of(0.5, 0.3, 0.1),
    crown_of(0.58, 0.38, 0.12),
    crown_of(0.44, 0.24, 0.09),
    crown_of(0.6, 0.45, 0.14),
    crown_of(0.4, 0.33, 0.12),
];
const REDS: [Color; 4] = [
    crown_of(0.44, 0.12, 0.07),
    crown_of(0.53, 0.19, 0.08),
    crown_of(0.38, 0.1, 0.07),
    crown_of(0.58, 0.29, 0.1),
];
const GOLDS: [Color; 3] = [
    crown_of(0.63, 0.5, 0.13),
    crown_of(0.7, 0.57, 0.18),
    crown_of(0.55, 0.44, 0.12),
];
const BLOSSOM: [Color; 3] = [
    crown_of(0.77, 0.63, 0.64),
    crown_of(0.82, 0.72, 0.71),
    crown_of(0.7, 0.54, 0.57),
];
const SPRUCES: [Color; 3] = [
    crown_of(0.115, 0.196, 0.103),
    crown_of(0.161, 0.241, 0.127),
    crown_of(0.092, 0.172, 0.103),
];
/// On a spruce's boughs.
const SNOW: Color = crown_of(0.8, 0.84, 0.9);
const LAUREL: [Color; 3] = [
    crown_of(0.18, 0.27, 0.11),
    crown_of(0.23, 0.31, 0.13),
    crown_of(0.15, 0.23, 0.1),
];
const TROPICS: [Color; 4] = [
    crown_of(0.17, 0.33, 0.09),
    crown_of(0.24, 0.39, 0.12),
    crown_of(0.13, 0.27, 0.09),
    crown_of(0.31, 0.42, 0.14),
];
const SCRUB: [Color; 5] = [
    crown_of(0.24, 0.27, 0.14),
    crown_of(0.31, 0.32, 0.18),
    crown_of(0.19, 0.24, 0.12),
    crown_of(0.36, 0.34, 0.2),
    crown_of(0.27, 0.31, 0.2),
];
const SAGE: [Color; 3] = [
    crown_of(0.37, 0.4, 0.3),
    crown_of(0.43, 0.44, 0.34),
    crown_of(0.32, 0.34, 0.24),
];
const JUNIPER: [Color; 3] = [
    crown_of(0.2, 0.25, 0.14),
    crown_of(0.25, 0.29, 0.17),
    crown_of(0.17, 0.21, 0.12),
];
const BROOM: [Color; 2] = [crown_of(0.3, 0.36, 0.1), crown_of(0.36, 0.4, 0.12)];
const GORSE: [Color; 2] = [crown_of(0.17, 0.23, 0.09), crown_of(0.22, 0.27, 0.1)];
const HEATH: [Color; 3] = [
    crown_of(0.25, 0.2, 0.15),
    crown_of(0.31, 0.22, 0.2),
    crown_of(0.23, 0.24, 0.13),
];
/// And of their flowers.
const PINKS: [Color; 3] = [
    crown_of(0.78, 0.36, 0.46),
    crown_of(0.86, 0.6, 0.66),
    crown_of(0.7, 0.24, 0.36),
];
const YELLOWS: [Color; 2] = [crown_of(0.78, 0.62, 0.1), crown_of(0.7, 0.54, 0.1)];
const LILACS: [Color; 2] = [crown_of(0.44, 0.35, 0.6), crown_of(0.52, 0.42, 0.66)];
const HEATHER: [Color; 3] = [
    crown_of(0.48, 0.27, 0.42),
    crown_of(0.56, 0.36, 0.48),
    crown_of(0.4, 0.22, 0.33),
];
const MAGENTAS: [Color; 3] = [
    crown_of(0.72, 0.14, 0.42),
    crown_of(0.8, 0.24, 0.5),
    crown_of(0.82, 0.38, 0.22),
];
const SCARLETS: [Color; 3] = [
    crown_of(0.8, 0.14, 0.12),
    crown_of(0.86, 0.42, 0.34),
    crown_of(0.84, 0.6, 0.16),
];
const FLAMES: [Color; 4] = [
    crown_of(0.74, 0.2, 0.08),
    crown_of(0.8, 0.29, 0.1),
    crown_of(0.3, 0.38, 0.12),
    crown_of(0.68, 0.15, 0.08),
];
const VIOLETS: [Color; 3] = [
    crown_of(0.47, 0.37, 0.68),
    crown_of(0.54, 0.45, 0.74),
    crown_of(0.4, 0.31, 0.6),
];
/// Leaves that are not cut out of a mass.
const AGAVES: [Color; 3] = [
    blade_of(0.34, 0.42, 0.35),
    blade_of(0.4, 0.47, 0.38),
    blade_of(0.29, 0.38, 0.32),
];
const SPIKES: [Color; 3] = [
    blade_of(0.36, 0.4, 0.22),
    blade_of(0.42, 0.44, 0.27),
    blade_of(0.3, 0.35, 0.18),
];
const BIG_LEAVES: [Color; 3] = [
    blade_of(0.19, 0.38, 0.12),
    blade_of(0.26, 0.45, 0.14),
    blade_of(0.13, 0.31, 0.12),
];
const FERNS: [Color; 4] = [
    frond_of(0.27, 0.38, 0.12),
    frond_of(0.35, 0.42, 0.15),
    frond_of(0.48, 0.34, 0.14),
    frond_of(0.22, 0.33, 0.11),
];
const PALMS: [Color; 3] = [
    frond_of(0.28, 0.37, 0.17),
    frond_of(0.34, 0.41, 0.2),
    frond_of(0.23, 0.33, 0.15),
];
const STRAWS: [Color; 3] = [
    crown_of(0.62, 0.52, 0.3),
    crown_of(0.7, 0.6, 0.37),
    crown_of(0.52, 0.45, 0.26),
];
/// Barks.
const BIRCH_BARK: Color = bark_of(0.8, 0.78, 0.72);
const SILVER_BARK: Color = bark_of(0.66, 0.66, 0.63);
const BLEACHED: Color = bark_of(0.66, 0.6, 0.52);
const SHAGGY: Color = bark_of(0.44, 0.36, 0.27);
const WHIP: Color = bark_of(0.38, 0.4, 0.26);
const CACTUS: Color = ribbed_of(0.27, 0.37, 0.19);
const PAD: Color = ribbed_of(0.34, 0.44, 0.22);

fn one_of(colors: &[Color], random: f32) -> Color {
    colors[(random * colors.len() as f32) as usize % colors.len()]
}

fn around(turn: f32) -> Vec3 {
    Vec3::new(turn.cos(), 0.0, turn.sin())
}

fn leafy(mass: Color) -> Leaves {
    Leaves {
        mass,
        sprays: spray_of(mass),
    }
}

/// How a broad-leaved tree stands: how tall (m) at least and how much more,
/// how much of that its trunk is before it forks, how thick there (m), how
/// far out its boughs go and how big the mounds of leaves on them are (m),
/// how flat those are, and how many.
struct Stand {
    tall: (f32, f32),
    bare: f32,
    thick: f32,
    out: f32,
    mound: f32,
    flat: f32,
    count: u32,
    bark: Color,
}

const BROAD_OAK: Stand = Stand {
    tall: (6.5, 3.0),
    bare: 0.32,
    thick: 0.42,
    out: 3.3,
    mound: 1.75,
    flat: 0.76,
    count: 11,
    bark: BARK,
};
const TALL_BEECH: Stand = Stand {
    tall: (10.5, 4.5),
    bare: 0.34,
    thick: 0.4,
    out: 3.0,
    mound: 1.85,
    flat: 0.8,
    count: 13,
    bark: PALE_BARK,
};
const LOW_MAPLE: Stand = Stand {
    tall: (6.0, 2.5),
    bare: 0.28,
    thick: 0.27,
    out: 2.5,
    mound: 1.45,
    flat: 0.62,
    count: 11,
    bark: BARK,
};
const LOW_ALMOND: Stand = Stand {
    tall: (4.0, 1.4),
    bare: 0.3,
    thick: 0.22,
    out: 2.0,
    mound: 1.1,
    flat: 0.75,
    count: 9,
    bark: BARK,
};
const MALLORN: Stand = Stand {
    tall: (17.0, 6.0),
    bare: 0.45,
    thick: 0.62,
    out: 4.3,
    mound: 2.5,
    flat: 0.62,
    count: 13,
    bark: SILVER_BARK,
};
const PARASOL: Stand = Stand {
    tall: (5.6, 1.8),
    bare: 0.42,
    thick: 0.32,
    out: 3.9,
    mound: 1.7,
    flat: 0.42,
    count: 11,
    bark: PALE_BARK,
};
const BROAD_BANYAN: Stand = Stand {
    tall: (8.0, 3.0),
    bare: 0.3,
    thick: 0.75,
    out: 4.6,
    mound: 2.3,
    flat: 0.62,
    count: 13,
    bark: PALE_BARK,
};

/// A trunk that forks, and a mound of leaves on each of its boughs, lower and
/// wider round the outside.
fn broad(grow: &mut Growth, colors: &[Color], stand: &Stand, seed: u32) {
    let random = |n: u32| random01(seed + n);
    let tall = stand.tall.0 + stand.tall.1 * random(0);
    let sway = 0.05 * tall;
    let fork = Vec3::new(
        sway * (2.0 * random(1) - 1.0),
        stand.bare * tall,
        sway * (2.0 * random(2) - 1.0),
    );
    // It spreads where it goes into the ground.
    let trunk = [Vec3::Y * -0.8, Vec3::Y * 0.12, 0.5 * fork, fork];
    grow.wood(
        &curve(&trunk, 5),
        8,
        (1.35 * stand.thick, 0.68 * stand.thick),
        stand.bark,
    );
    let whole = random(3);
    let last = (stand.count - 1) as f32;
    for k in 0..stand.count {
        let share = k as f32 / last;
        let turn = TAU * (0.382 * k as f32 + 0.1 * random(10 + k));
        let out = stand.out * (1.0 - 0.8 * share * share) * (0.72 + 0.4 * random(30 + k));
        let up = tall * (stand.bare + (1.0 - stand.bare) * (0.22 + 0.62 * share))
            + 0.06 * tall * random(50 + k);
        let end = Vec3::Y * up + fork.with_y(0.0) + around(turn) * out;
        if k < 6 {
            let bow = fork.lerp(end, 0.55) + around(turn) * 0.12 * out;
            grow.wood(
                &curve(&[fork, bow, end], 4),
                5,
                (0.46 * stand.thick, 0.12 * stand.thick),
                stand.bark,
            );
        }
        let mass = one_of(colors, whole + 0.42 * random(70 + k));
        let size = Vec3::new(1.0, stand.flat, 1.0) * stand.mound * (0.82 + 0.42 * random(90 + k));
        let count = (13.0 * stand.mound.sqrt()) as u32;
        grow.leaves(end, size, leafy(mass), count, seed + 100 + k);
    }
}

/// A tree all up: a cypress, of one dark flame, or a poplar, a little open
/// and its trunk in sight.
fn spire(grow: &mut Growth, colors: &[Color], tall: (f32, f32), wide: f32, close: bool, seed: u32) {
    let random = |n: u32| random01(seed + n);
    let tall = tall.0 + tall.1 * random(0);
    let lean = 0.02 * tall * around(TAU * random(1));
    let foot = if close { 0.05 } else { 0.17 };
    let trunk = [Vec3::Y * -0.7, Vec3::Y * 0.5 * tall, Vec3::Y * 0.9 * tall];
    let bark = if close { BARK } else { PALE_BARK };
    grow.wood(&trunk, 6, (0.24, 0.05), bark);
    let whole = random(2);
    let count = if grow.far { 6 } else { 10 };
    for k in 0..count {
        let up = (k as f32 + 0.5) / count as f32;
        // Widest a third of the way up, and pointed.
        let girth = wide
            * (0.62 + 0.95 * up).min(1.0)
            * (1.0 - up.powf(2.6)).max(0.12)
            * (0.88 + 0.26 * random(10 + k));
        let aside = around(TAU * (0.382 * k as f32 + random(3))) * if close { 0.1 } else { 0.3 };
        let at = Vec3::Y * tall * foot.lerp(0.97, up) + lean * up + aside * wide;
        let size = Vec3::new(girth, 0.82 * tall / count as f32, girth);
        let mass = one_of(colors, whole + 0.3 * random(30 + k));
        let sides = if grow.far { (6, 3) } else { (9, 5) };
        grow.clump(at, size, sides, mass, seed + 100 + k);
        let sprays = if close {
            needles_of(mass)
        } else {
            spray_of(mass)
        };
        grow.sprays(at, size, if close { 9 } else { 14 }, sprays, seed + 200 + k);
    }
}

/// A bare trunk that opens at its top, like the ribs of an umbrella, under
/// one flat cloud of needles.
fn stone_pine(grow: &mut Growth, seed: u32) {
    let random = |n: u32| random01(seed + n);
    let tall = 8.5 + 4.5 * random(0);
    let lean = around(TAU * random(1)) * 0.09 * tall * random(2);
    let fork = Vec3::Y * 0.6 * tall + lean;
    let trunk = curve(
        &[Vec3::Y * -0.7, Vec3::Y * 0.3 * tall - 0.2 * lean, fork],
        7,
    );
    grow.wood(&trunk, 8, (0.42, 0.26), RED_BARK);
    let whole = random(3);
    for k in 0..8 {
        let inner = k == 7;
        let turn = TAU * (k as f32 + 0.5 * random(10 + k)) / 7.0;
        let out = if inner { 0.0 } else { 0.24 * tall } * (0.78 + 0.4 * random(20 + k));
        let up = tall * if inner { 0.95 } else { 0.86 } + 0.35 * random(30 + k);
        let end = Vec3::Y * up + lean + around(turn) * out;
        if !inner {
            let bow = fork.lerp(end, 0.5) - 0.25 * Vec3::Y;
            grow.wood(&curve(&[fork, bow, end], 4), 5, (0.17, 0.05), RED_BARK);
        }
        let mass = one_of(&PINES, whole + 0.4 * random(40 + k));
        let wide = 0.155 * tall * (0.9 + 0.35 * random(50 + k));
        let size = Vec3::new(wide, 0.42 * wide, wide);
        let parts = if grow.far { (6, 3) } else { (9, 5) };
        grow.clump(end, size, parts, mass, seed + 100 + k);
        grow.sprays(end, 1.04 * size, 17, needles_of(mass), seed + 200 + k);
    }
}

/// A pine of the cliffs, leaning away from the sea's wind, its tufts in
/// clouds with air between them.
fn bent_pine(grow: &mut Growth, seed: u32) {
    let random = |n: u32| random01(seed + n);
    let tall = 7.0 + 4.5 * random(0);
    let wind = around(TAU * random(1));
    let bent = 0.2 * tall * (0.4 + random(2));
    let line = curve(
        &[
            Vec3::Y * -0.7,
            Vec3::Y * 0.35 * tall + 0.1 * bent * wind,
            Vec3::Y * 0.7 * tall + 0.55 * bent * wind,
            Vec3::Y * 0.95 * tall + bent * wind,
        ],
        9,
    );
    grow.wood(&line, 7, (0.34, 0.09), PALE_BARK);
    let whole = random(3);
    for k in 0..9 {
        let share = k as f32 / 8.0;
        let from = line[((0.4 + 0.58 * share) * (line.len() - 1) as f32) as usize];
        let way = (around(TAU * (0.382 * k as f32 + 0.1 * random(10 + k))) + 0.4 * wind)
            .normalize_or(Vec3::X);
        let out = (2.7 - 1.6 * share) * (0.7 + 0.5 * random(20 + k));
        let end = from + way * out + Vec3::Y * (0.5 + 0.5 * random(30 + k));
        grow.wood(&[from, end], 4, (0.11, 0.04), PALE_BARK);
        let mass = one_of(&PINES, whole + 0.4 * random(40 + k));
        let wide = 1.55 + 0.5 * random(50 + k) - 0.5 * share;
        let size = Vec3::new(wide, 0.56 * wide, wide);
        let parts = if grow.far { (6, 3) } else { (9, 5) };
        grow.clump(end, 0.92 * size, parts, mass, seed + 100 + k);
        grow.sprays(end, size, 16, needles_of(mass), seed + 200 + k);
    }
}

/// A short trunk of two or three twisted into one, and a crown of silver,
/// thin enough for them to be seen in it.
fn olive(grow: &mut Growth, seed: u32) {
    let random = |n: u32| random01(seed + n);
    let whole = random(3);
    for stem in 0..3 {
        let random = |n: u32| random01(seed + 40 * stem + 60 + n);
        let turn = TAU * (stem as f32 + 0.4 * random(0)) / 3.0;
        let foot = around(turn) * 0.24;
        let knee = around(turn + 1.9) * 0.3 + Vec3::Y * (0.8 + 0.3 * random(1));
        let end = around(turn + 0.7) * (1.1 + 0.5 * random(2)) + Vec3::Y * (2.1 + 0.7 * random(3));
        let line = curve(&[foot - 0.5 * Vec3::Y, knee, end], 6);
        grow.wood(&line, 6, (0.3, 0.09), PALE_BARK);
        for piece in 0..3 {
            let random = |n: u32| random01(seed + 200 + 31 * stem + 7 * piece + n);
            let off = around(turn + 2.1 * piece as f32) * 0.85 + Vec3::Y * 0.55 * piece as f32;
            let mass = one_of(&OLIVES, whole + 0.4 * random(0));
            let size = Vec3::new(1.05, 0.8, 1.05) * (0.85 + 0.4 * random(1));
            let leaves = Leaves {
                mass,
                sprays: lances_of(mass),
            };
            grow.leaves(end + off, size, leaves, 16, seed + 300 + 5 * stem + piece);
        }
    }
}

/// Two or three white stems together, slender, light through their leaves.
fn birch(grow: &mut Growth, seed: u32) {
    for stem in 0..3 {
        let random = |n: u32| random01(seed + 61 * stem + n);
        let way = around(TAU * (stem as f32 + 0.5 * random(0)) / 3.0);
        let tall = 7.5 + 4.0 * random(1);
        let top = way * (0.8 + 0.09 * tall) + Vec3::Y * tall;
        let line = curve(
            &[
                way * 0.35 - 0.6 * Vec3::Y,
                way * 0.6 + 0.5 * tall * Vec3::Y,
                top,
            ],
            6,
        );
        // (Seen from afar too: it is by its white that one knows it.)
        grow.wood(&line, 6, (0.2, 0.04), BIRCH_BARK);
        for k in 0..5 {
            let share = k as f32 / 4.0;
            let on = line[2 + (3.6 * share) as usize];
            let turn = TAU * (0.382 * k as f32 + random(5));
            let at = on + around(turn) * (0.85 - 0.45 * share) + 0.3 * Vec3::Y;
            let mass = one_of(&BEECHES, random(20 + k));
            let size =
                Vec3::new(1.0, 1.05, 1.0) * (1.1 - 0.35 * share) * (0.8 + 0.4 * random(30 + k));
            grow.leaves(at, size, leafy(mass), 15, seed + 100 + 7 * stem + k);
        }
    }
}

/// Tiers of hanging boughs, one over another, each a little less wide.
fn spruce(grow: &mut Growth, tall: (f32, f32), bare: f32, snowy: bool, seed: u32) {
    let random = |n: u32| random01(seed + n);
    let tall = tall.0 + tall.1 * random(0);
    grow.wood(
        &[Vec3::Y * -0.8, Vec3::Y * 0.96 * tall],
        7,
        (0.022 * tall, 0.04),
        BARK,
    );
    let whole = random(1);
    let tiers = if grow.far { 6 } else { 11 };
    let sides = if grow.far { 6 } else { 10 };
    for tier in 0..tiers {
        let up = tier as f32 / (tiers - 1) as f32;
        let at = Vec3::Y * tall * bare.lerp(0.9, up);
        let wide = 0.17 * tall * (1.0 - up).powf(0.85) + 0.45;
        let mass = one_of(&SPRUCES, whole + 0.3 * random(10 + tier));
        skirt(
            grow,
            at,
            wide,
            0.75 * tall * (0.9 - bare) / tiers as f32 + 0.5 * wide,
            sides,
            boughs(mass, snowy),
            seed + 100 + tier,
        );
        grow.sprays(
            at + 0.12 * wide * Vec3::Y,
            Vec3::new(0.86 * wide, 0.35 * wide, 0.86 * wide),
            if snowy { 7 } else { 14 },
            needles_of(mass),
            seed + 200 + tier,
        );
    }
}

/// The colours of a tier of a conifer's under it, along its foot and at its
/// top: `mass`, and the snow on it if it is `snowy`.
fn boughs(mass: Color, snowy: bool) -> [Color; 3] {
    match snowy {
        true => [mass, mass.mix(&SNOW, 0.72), SNOW],
        false => [mass; 3],
    }
}

/// A tier of a conifer's: a cone about the trunk, its foot ragged and
/// hanging, each bough its own length.
fn skirt(
    grow: &mut Growth,
    at: Vec3,
    wide: f32,
    high: f32,
    sides: usize,
    [under, foot, top]: [Color; 3],
    seed: u32,
) {
    let random = |n: usize| random01(seed * 5 + (n % sides) as u32);
    sheet(
        &mut grow.mesh,
        (sides, 2),
        Vec2::new(TAU * wide, high),
        |u, v| {
            // (In straight lines from one bough and one of its edges to the
            // next, not in steps: what way it faces is told from its slopes.)
            let along = u * sides as f32;
            let first = along.floor();
            let bough = |n: f32| 0.72 + 0.5 * random(n.rem_euclid(sides as f32) as usize);
            let bough = bough(first).lerp(bough(first + 1.0), along - first);
            let turn = TAU * u + 0.8 * (seed % 9) as f32;
            // From under it, out to its foot, and up to the trunk.
            let edges = [
                Vec2::new(0.25, -0.02),
                Vec2::new(bough, -0.24 * bough),
                Vec2::new(0.03, 1.0),
            ];
            let Vec2 { x: out, y: up } = if v < 0.5 {
                edges[0].lerp(edges[1], 2.0 * v)
            } else {
                edges[1].lerp(edges[2], 2.0 * v - 1.0)
            };
            at + around(turn) * wide * out + Vec3::Y * (high * up)
        },
        |_, v| match v {
            v if v < 0.25 => under,
            v if v < 0.75 => foot,
            _ => top,
        },
    );
}

/// A tree older than the road, as thick as a house, whose boughs begin where
/// the others' end.
fn giant(grow: &mut Growth, seed: u32) {
    let random = |n: u32| random01(seed + n);
    let tall = 24.0 + 9.0 * random(0);
    let thick = 0.95 + 0.45 * random(1);
    // Its roots, out over the ground.
    for k in 0..6 {
        let turn = TAU * (k as f32 + 0.6 * random(10 + k)) / 6.0;
        let out = around(turn) * thick * (2.0 + 0.8 * random(20 + k));
        let line = [
            Vec3::Y * 1.7 * thick,
            0.45 * out + Vec3::Y * 0.55 * thick,
            out - Vec3::Y * 0.5,
        ];
        grow.wood(&curve(&line, 4), 5, (0.5 * thick, 0.16 * thick), RED_BARK);
    }
    let trunk = [Vec3::Y * -1.0, Vec3::Y * 0.4 * tall, Vec3::Y * 0.97 * tall];
    grow.wood(&curve(&trunk, 6), 10, (thick, 0.12), RED_BARK);
    // A few dead ones low down.
    for k in 0..4 {
        let from = Vec3::Y * tall * (0.16 + 0.07 * k as f32);
        let end = from + around(TAU * random(40 + k)) * (1.6 + random(50 + k)) - 0.4 * Vec3::Y;
        grow.wood(&[from, end], 4, (0.1, 0.03), BARK);
    }
    let whole = random(2);
    let count = if grow.far { 7 } else { 12 };
    for k in 0..count {
        let up = k as f32 / (count - 1) as f32;
        let turn = TAU * (0.382 * k as f32 + 0.12 * random(60 + k));
        let wide = 3.4 * (1.0 - up).powf(0.6) + 0.7;
        let at = Vec3::Y * tall * 0.42.lerp(0.97, up) + around(turn) * 0.62 * wide;
        let mass = one_of(&SPRUCES, whole + 0.35 * random(80 + k));
        let size = Vec3::new(wide, 0.4 * wide + 0.5, wide) * (0.68 + 0.25 * random(100 + k));
        let parts = if grow.far { (6, 3) } else { (8, 5) };
        grow.clump(at, size, parts, mass, seed + 100 + k);
        grow.sprays(at, size, 16, needles_of(mass), seed + 200 + k);
    }
}

/// A trunk with the stumps of its old fronds on it, and a crown of them.
fn palm(grow: &mut Growth, tall: (f32, f32), (long, wide): (f32, f32), fronds: u32, seed: u32) {
    let random = |n: u32| random01(seed + n);
    let tall = tall.0 + tall.1 * random(0);
    let lean = around(TAU * random(1)) * 0.1 * tall * random(2);
    let top = Vec3::Y * tall + lean;
    let line = curve(
        &[Vec3::Y * -0.6, Vec3::Y * 0.5 * tall + 0.25 * lean, top],
        6,
    );
    grow.wood(&line, 8, (0.29, 0.2), PALE_BARK);
    if grow.far {
        // From afar, a ball of green, flat over and hanging round it.
        let size = Vec3::new(0.72 * long, 0.42 * long, 0.72 * long);
        let mass = crown_of(0.25, 0.33, 0.15);
        grow.clump(top + 0.05 * long * Vec3::Y, size, (8, 4), mass, seed + 90);
        return;
    }
    let boss = Vec3::new(0.36, 0.5, 0.36);
    grow.clump(top, boss, (7, 4), bark_of(0.42, 0.32, 0.2), seed + 91);
    grow.crown(
        top + 0.25 * Vec3::Y,
        fronds,
        (long, wide),
        0.85,
        &PALMS,
        5,
        seed + 40,
    );
    // Last year's, hanging.
    let dry = [frond_of(0.46, 0.36, 0.2)];
    grow.crown(top, 6, (0.62 * long, 0.8 * wide), 1.9, &dry, 4, seed + 60);
}

fn banana(grow: &mut Growth, seed: u32) {
    for k in 0..3 {
        let random = |n: u32| random01(seed + 19 * k + n);
        let foot = around(TAU * (k as f32 + random(0)) / 3.0) * 0.75;
        let top = 1.15 * foot + Vec3::Y * (1.4 + 1.3 * random(1));
        let line = [foot - 0.4 * Vec3::Y, foot.lerp(top, 0.5), top];
        grow.wood(&line, 6, (0.15, 0.09), bark_of(0.4, 0.42, 0.2));
        grow.crown(top, 7, (2.1, 0.4), 0.7, &BIG_LEAVES, 5, seed + 40 + 13 * k);
    }
}

/// A bush in so many mounds, `wide` and `high` (m), and its flowers over it,
/// if it has any.
fn bush(
    grow: &mut Growth,
    colors: &[Color],
    flowers: Option<&[Color]>,
    (wide, high): (f32, f32),
    mounds: u32,
    seed: u32,
) {
    let bloom = flowers.map(|flowers| one_of(flowers, random01(seed + 5)));
    let whole = random01(seed + 6);
    for k in 0..mounds {
        let random = |n: u32| random01(seed + 17 * k + n);
        let inner = k == 0;
        let turn = TAU * (k as f32 + random(0)) / (mounds - 1).max(1) as f32;
        let at = around(turn) * wide * if inner { 0.0 } else { 0.72 + 0.4 * random(1) }
            + Vec3::Y * high * (0.45 + 0.3 * random(2)) * if inner { 1.35 } else { 0.8 };
        let mass = one_of(colors, whole + 0.5 * random(3));
        let size = Vec3::new(0.78 * wide, 0.72 * high, 0.78 * wide) * (0.75 + 0.45 * random(4));
        let count = (7.0 + 5.0 * wide) as u32;
        grow.leaves(at, size, leafy(mass), count, seed + 90 + k);
        if let Some(bloom) = bloom {
            grow.sprays(at, 1.08 * size, count + 5, spray_of(bloom), seed + 190 + k);
        }
    }
}

/// A rosette of thick leaves; one in three has flowered, once and for all,
/// on a stalk as tall as a tree.
fn agave(grow: &mut Growth, seed: u32) {
    let random = |n: u32| random01(seed + n);
    grow.crown(0.05 * Vec3::Y, 18, (1.25, 0.17), 0.3, &AGAVES, 4, seed);
    grow.crown(0.12 * Vec3::Y, 9, (0.95, 0.13), 0.1, &AGAVES, 3, seed + 50);
    if random(1) < 0.4 {
        let top = Vec3::Y * (3.6 + 1.4 * random(2));
        grow.wood(&[Vec3::ZERO, top], 5, (0.07, 0.04), WHIP);
        for k in 0..6 {
            let on = top * (0.66 + 0.06 * k as f32);
            let end = on + around(2.4 * k as f32) * (0.62 - 0.07 * k as f32) + 0.2 * Vec3::Y;
            grow.wood(&[on, end], 3, (0.03, 0.02), WHIP);
            let size = Vec3::new(0.24, 0.11, 0.24);
            grow.clump(end, size, (6, 3), crown_of(0.6, 0.55, 0.22), seed + 80 + k);
        }
    }
}

/// Pads out of pads.
fn prickly_pear(grow: &mut Growth, seed: u32) {
    for stem in 0..6 {
        let mut foot = around(TAU * stem as f32 / 6.0) * 0.55 * random01(seed + 9 * stem);
        let mut turn = TAU * random01(seed + 9 * stem + 1);
        let mut lean = 0.55 * around(TAU * stem as f32 / 6.0);
        for pad in 0..3 {
            let random = |n: u32| random01(seed + 100 + 23 * stem + 7 * pad + n);
            if pad == 2 && random(0) < 0.3 {
                break;
            }
            let high = 0.66 * (0.8 + 0.4 * random(1)) * (1.0 - 0.13 * pad as f32);
            let way = (Vec3::Y + lean).normalize();
            let across = Quat::from_rotation_y(turn) * Vec3::X;
            let across = across.reject_from(way).normalize_or(Vec3::X);
            let face = way.cross(across);
            let middle = foot + way * 0.5 * high;
            sheet(
                &mut grow.mesh,
                (8, 6),
                Vec2::new(0.5, 0.5),
                |u, v| {
                    let (round, up) = (TAU * u, PI * v);
                    let out = up.sin() * (0.8 - 0.22 * up.cos());
                    middle + across * (0.47 * high * out * round.cos())
                        - face * (0.075 * out * round.sin())
                        - way * (0.52 * high * up.cos())
                },
                |_, _| PAD,
            );
            foot += way * 0.92 * high + across * 0.12 * (random(2) - 0.5);
            turn += 0.9 + 1.4 * random(3);
            lean = 0.85 * around(TAU * random(4));
        }
    }
}

/// Arms that fork and fork again, shaggy, each with its tuft of spikes.
fn joshua_tree(grow: &mut Growth, seed: u32) {
    let random = |n: u32| random01(seed + n);
    let fork = Vec3::new(0.3 * random(0), 1.5 + 0.9 * random(1), 0.3 * random(2));
    grow.wood(&[Vec3::Y * -0.5, 0.5 * fork, fork], 7, (0.32, 0.24), SHAGGY);
    for arm in 0..4 {
        let random = |n: u32| random01(seed + 30 + 29 * arm + n);
        let turn = TAU * (arm as f32 + 0.5 * random(0)) / 4.0;
        let knee =
            fork + around(turn) * (0.9 + 0.5 * random(1)) + Vec3::Y * (0.4 + 0.6 * random(2));
        let bow = fork.lerp(knee, 0.6) - 0.16 * Vec3::Y;
        grow.wood(&curve(&[fork, bow, knee], 4), 6, (0.21, 0.17), SHAGGY);
        for finger in 0..2 {
            let random = |n: u32| random01(seed + 200 + 29 * arm + 11 * finger + n);
            let way = around(turn + 1.7 * (finger as f32 - 0.5) + 0.6 * (random(0) - 0.5));
            let end = knee + way * (0.35 + 0.4 * random(1)) + Vec3::Y * (0.6 + 0.9 * random(2));
            grow.wood(&[knee, end], 5, (0.2, 0.15), SHAGGY);
            if grow.far {
                let size = Vec3::splat(0.5);
                grow.clump(
                    end,
                    size,
                    (6, 3),
                    crown_of(0.32, 0.36, 0.19),
                    seed + 9 * arm + finger,
                );
                continue;
            }
            let heart = crown_of(0.3, 0.33, 0.18);
            grow.clump(
                end,
                Vec3::splat(0.3),
                (6, 3),
                heart,
                seed + 9 * arm + finger,
            );
            let seed = seed + 300 + 31 * arm + 17 * finger;
            grow.crown(end, 14, (0.62, 0.05), 0.2, &SPIKES, 1, seed);
            // (Those under it hang, dry.)
            grow.crown(
                end - 0.1 * Vec3::Y,
                9,
                (0.5, 0.05),
                1.3,
                &SPIKES,
                1,
                seed + 5,
            );
        }
    }
}

/// Whips of thorns out of one foot, a flame at the end of each.
fn ocotillo(grow: &mut Growth, seed: u32) {
    for k in 0..11 {
        let random = |n: u32| random01(seed + 17 * k + n);
        let way = around(TAU * (0.382 * k as f32 + 0.1 * random(0)));
        let tall = 2.7 + 1.5 * random(1);
        let out = 0.45 + 0.75 * random(2);
        let line = curve(
            &[
                0.08 * way - 0.3 * Vec3::Y,
                0.45 * out * way + 0.5 * tall * Vec3::Y,
                1.25 * out * way + tall * Vec3::Y,
            ],
            5,
        );
        grow.wood(&line, 4, (0.045, 0.018), WHIP);
        let flame = crown_of(0.74, 0.22, 0.1);
        let size = Vec3::new(0.06, 0.24, 0.06);
        grow.clump(line[5], size, (5, 3), flame, seed + k);
    }
}

fn yucca(grow: &mut Growth, seed: u32) {
    let random = |n: u32| random01(seed + n);
    grow.crown(0.25 * Vec3::Y, 26, (0.95, 0.05), 0.12, &SPIKES, 2, seed);
    if random(1) < 0.55 {
        let top = Vec3::Y * (1.9 + 0.9 * random(2));
        grow.wood(&[Vec3::ZERO, top], 4, (0.045, 0.025), WHIP);
        let cream = crown_of(0.74, 0.7, 0.56);
        let size = Vec3::new(0.24, 0.62, 0.24);
        grow.leaves(top - 0.4 * Vec3::Y, size, leafy(cream), 7, seed + 80);
    }
}

fn barrel(grow: &mut Growth, seed: u32) {
    for k in 0..3 {
        let random = |n: u32| random01(seed + 13 * k + n);
        let size = [0.44, 0.3, 0.22][k as usize] * (0.85 + 0.4 * random(0));
        let at = around(TAU * random(1)) * [0.0, 0.62, 0.55][k as usize];
        let ribs = 16.0;
        sheet(
            &mut grow.mesh,
            (16, 7),
            Vec2::new(2.0, 1.0),
            |u, v| {
                let (round, up) = (TAU * u, PI * v);
                let rib = 1.0 + 0.05 * (0.5 * ribs * round).cos();
                let out = up.sin().max(0.0).powf(0.7) * size * rib;
                at + around(round) * out + Vec3::Y * size * (0.95 - 1.2 * up.cos())
            },
            |_, _| CACTUS,
        );
        let crown = crown_of(0.7, 0.42, 0.14);
        let top = at + Vec3::Y * 2.1 * size;
        grow.clump(
            top,
            0.3 * Vec3::new(size, 0.4 * size, size),
            (6, 3),
            crown,
            seed + k,
        );
    }
}

fn dry_grass(grow: &mut Growth, seed: u32) {
    for k in 0..7 {
        let random = |n: u32| random01(seed + 17 * k + n);
        let way = around(TAU * 0.382 * k as f32);
        let at = way * 0.8 * (k as f32 / 7.0).sqrt() + Vec3::Y * (0.18 + 0.2 * random(0));
        let straw = lances_of(one_of(&STRAWS, random(1)));
        let facing = (0.55 * Vec3::Y + around(TAU * random(2))).normalize();
        grow.spray(
            at,
            facing,
            Vec3::Y,
            0.42 + 0.22 * random(3),
            straw,
            seed + k,
        );
    }
}

/// What is left of a tree: its boughs, broken off.
fn snag(grow: &mut Growth, seed: u32) {
    let random = |n: u32| random01(seed + n);
    let tall = 3.4 + 2.4 * random(0);
    let lean = around(TAU * random(1)) * 0.22 * tall;
    let line = curve(
        &[
            Vec3::Y * -0.6,
            Vec3::Y * 0.45 * tall - 0.15 * lean,
            Vec3::Y * tall + lean,
        ],
        8,
    );
    grow.wood(&line, 7, (0.27, 0.05), BLEACHED);
    for k in 0..6 {
        let random = |n: u32| random01(seed + 40 + 17 * k + n);
        let from = line[3 + (k as usize * 4) / 6];
        let way = around(TAU * (0.382 * k as f32 + 0.15 * random(0)));
        let long = 0.9 + 1.0 * random(1);
        let bow = from + way * 0.55 * long + 0.1 * Vec3::Y;
        let end = from + way * long + Vec3::Y * (0.4 + 0.7 * random(2)) + 0.3 * lean * random(3);
        grow.wood(&curve(&[from, bow, end], 4), 5, (0.1, 0.02), BLEACHED);
        let twig = bow + (way + around(TAU * random(4))) * 0.4 + 0.5 * Vec3::Y;
        grow.wood(&[bow, twig], 3, (0.045, 0.012), BLEACHED);
    }
}

/// A wood's trees, seven of them, in few pieces, their crowns down to one
/// another: each of one of `kinds` of leaves.
fn wood(grow: &mut Growth, kinds: &[&[Color]], sprays: fn(Color) -> Color, seed: u32) {
    let parts = if grow.far { (5, 3) } else { (7, 4) };
    for k in 0..7 {
        let random = |n: u32| random01(seed + 17 * k + n);
        let out = if k == 6 { 0.0 } else { 4.6 + 2.8 * random(0) };
        let foot = around(TAU * k as f32 / 6.0) * out;
        let tall = 5.2 + 4.4 * random(1);
        let trunk = [foot - Vec3::Y * 2.5, foot + Vec3::Y * tall];
        grow.wood(&trunk, 4, (0.3, 0.2), BARK);
        let colors = kinds[(random(4) * kinds.len() as f32) as usize % kinds.len()];
        let whole = random(5);
        for piece in 0..if grow.far { 2 } else { 3 } {
            let random = |n: u32| random01(seed + 200 + 29 * k + 7 * piece + n);
            let aside = around(TAU * (piece as f32 / 3.0 + random(0))) * 1.25;
            let at = foot + aside + Vec3::Y * tall * (0.62 + 0.36 * random(1));
            let size = Vec3::new(1.0, 0.86, 1.0) * (2.3 + 0.9 * random(2));
            let mass = one_of(colors, whole + 0.35 * random(3));
            grow.clump(at, size, parts, mass, seed + 300 + 7 * k + piece);
            if piece == 2 {
                grow.sprays(at, size, 14, sprays(mass), seed + 350 + k);
            }
        }
        if grow.far {
            continue;
        }
        let low = foot * 1.1 + Vec3::Y * 0.24 * tall;
        let shade = one_of(colors, random(6));
        let size = Vec3::new(2.7, 2.1, 2.7) * (0.8 + 0.4 * random(3));
        grow.clump(low, size, (6, 3), shade, seed + 400 + k);
    }
}

/// The same, of spruces: in tiers.
fn spruce_wood(grow: &mut Growth, snowy: bool, seed: u32) {
    let (tiers, sides) = if grow.far { (3, 5) } else { (5, 7) };
    for k in 0..9 {
        let random = |n: u32| random01(seed + 17 * k + n);
        let out = if k == 8 { 0.0 } else { 3.2 + 3.0 * random(0) };
        let foot = around(TAU * k as f32 / 8.0) * out;
        let tall = 11.0 + 7.0 * random(1);
        let trunk = [foot - Vec3::Y * 2.5, foot + Vec3::Y * 0.6 * tall];
        grow.wood(&trunk, 3, (0.26, 0.12), BARK);
        let mass = one_of(&SPRUCES, random(2));
        for tier in 0..tiers {
            let up = tier as f32 / tiers as f32;
            let wide = 0.2 * tall * (1.0 - up).powf(0.9);
            let at = foot + Vec3::Y * tall * (0.14 + 0.78 * up);
            let high = 0.82 * tall / tiers as f32 + 0.4 * wide;
            let colors = boughs(mass, snowy);
            skirt(
                grow,
                at,
                wide,
                high,
                sides,
                colors,
                seed + 200 + 5 * k + tier,
            );
        }
    }
}

/// Rocks of a bed that comes out of the ground: broken flat over and at
/// their sides, one big and those that have come off it.
fn rocks(grow: &mut Growth, color: Color, seed: u32) {
    let random = |n: u32| random01(seed + n);
    for k in 0..4 {
        let share = [1.0, 0.55, 0.4, 0.28][k as usize];
        let size = Vec3::new(
            1.9 + 0.6 * random(k),
            1.15 + 0.7 * random(5 + k),
            1.4 + 0.5 * random(10 + k),
        ) * share;
        let turn = TAU * (0.29 * k as f32 + 0.2 * random(15 + k));
        let at = around(turn) * [0.0, 1.9, 2.1, 1.7][k as usize] + 0.1 * size.y * Vec3::Y;
        let tilt =
            Quat::from_rotation_y(turn) * Quat::from_rotation_z(0.3 * (random(20 + k) - 0.5));
        let salt = seed as f32 * 0.37 + 9.0 * k as f32;
        let parts = if k == 0 { (16, 9) } else { (10, 6) };
        sheet(
            &mut grow.mesh,
            parts,
            Vec2::new(TAU * size.x, PI * size.y),
            |u, v| {
                let (round, up) = (TAU * u, PI * v);
                let out = Vec3::new(up.sin() * round.cos(), -up.cos(), up.sin() * round.sin());
                // Squarer than round, and stepped where its beds lie.
                let square = out.signum() * out.abs().powf(0.62);
                let on = Vec2::new(out.x * 1.7 + out.y, out.z * 1.7 - 0.7 * out.y) + salt;
                let lump = 0.68 + 0.5 * smoothstep(0.3, 0.62, fbm(on, 3));
                let mut point = square * size * lump;
                let bed = 0.42;
                let step = (point.y / bed).floor() * bed;
                let within = smoothstep(0.35, 0.65, (point.y - step) / bed);
                point.y = point.y.lerp(step + within * bed, 0.6);
                at + tilt * point
            },
            |_, _| color,
        );
    }
}

/// A column taller than a house, ribbed, and its arms, up like it.
fn saguaro(grow: &mut Growth, seed: u32) {
    let random = |n: u32| random01(seed + n);
    let tall = 5.0 + 3.6 * random(0);
    let lean = 0.03 * tall * around(TAU * random(1));
    let line = curve(
        &[Vec3::Y * -0.5, Vec3::Y * 0.5 * tall, Vec3::Y * tall + lean],
        9,
    );
    ribbed(grow, &line, 0.34 + 0.08 * random(2));
    let arms = (4.6 * random(3)) as u32;
    for k in 0..arms {
        let random = |n: u32| random01(seed + 40 + 17 * k + n);
        let from = Vec3::Y * tall * (0.36 + 0.2 * random(0)) + 0.4 * lean;
        let way = around(TAU * (k as f32 / arms as f32 + 0.12 * random(1)));
        let out = 0.85 + 0.35 * random(2);
        let up = tall * (0.2 + 0.24 * random(3));
        let line = curve(
            &[
                from,
                from + 0.72 * out * way + 0.04 * Vec3::Y,
                from + out * way + 0.45 * Vec3::Y,
                from + 1.04 * out * way + up * Vec3::Y,
            ],
            8,
        );
        ribbed(grow, &line, 0.21 + 0.06 * random(4));
    }
}

/// One of its columns, round at its end.
fn ribbed(grow: &mut Growth, line: &[Vec3], thick: f32) {
    let long: f32 = line.windows(2).map(|ends| ends[0].distance(ends[1])).sum();
    rope(
        &mut grow.mesh,
        line,
        if grow.far { 5 } else { 12 },
        |along| {
            let left = (1.0 - along) * long / thick;
            thick * (1.0 - (1.0 - left.min(1.0)).powi(2)).max(0.03).sqrt()
        },
        |along| Paint::new(CACTUS, Vec2::new(1.5, along * long)),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::forest::SHAPES;
    use crate::game::woods::Woods;
    use motorust_engine::track::{Track, closed_curve};
    use motorust_engine::world::terrain::{Terrain, signed_distance};

    /// A conifer's tiers face out, not up as the ground does: lit from behind,
    /// a spruce is dark.
    #[test]
    fn a_spruce_s_boughs_face_out() {
        let mut grow = Growth::default();
        skirt(&mut grow, Vec3::Y * 4.0, 3.0, 5.0, 7, [BARK; 3], 5);
        let mesh = grow.mesh.build();
        let floats = |attribute| mesh.attribute(attribute).unwrap().as_float3().unwrap();
        let normals = floats(Mesh::ATTRIBUTE_NORMAL);
        for (point, normal) in floats(Mesh::ATTRIBUTE_POSITION).iter().zip(normals) {
            let (out, faces) = (Vec3::from(*point).with_y(0.0), Vec3::from(*normal));
            assert!(faces.y < 0.8, "{faces} at {point:?}");
            assert!(
                point[1] < 4.0 || faces.dot(out) > 0.0,
                "{faces} at {point:?}"
            );
        }
    }

    #[test]
    fn no_plant_is_heavier_than_a_wood_of_them_can_bear() {
        crate::game::forest::tests::assert_light(|_: Plant| 3300);
        assert_eq!(SHAPES, 3);
    }

    #[test]
    fn the_woods_of_the_circuits_keep_off_the_track_and_the_water() {
        let mut kinds = Vec::new();
        for circuit in crate::game::CIRCUITS.iter() {
            let Some(woods) = circuit.scenery.themes.get::<Woods>() else {
                continue;
            };
            let name = circuit.name;
            // Its trees are all these, or all the engine's, over the shrubs of
            // these: never one kind among the other.
            let low = [
                Plant::Hibiscus,
                Plant::Bougainvillea,
                Plant::Broadleaves,
                Plant::Bracken,
                Plant::Agave,
            ];
            assert!(
                circuit.scenery.trees.is_empty()
                    || (woods.groves.iter())
                        .all(|grove| grove.plants.iter().all(|plant| low.contains(plant))),
                "{name}"
            );
            let track = Track::new(&circuit.layout);
            let terrain = Terrain::new(&track, &circuit.scenery);
            let mut count = 0;
            let lakes: Vec<_> = (circuit.scenery.dams.iter())
                .map(|dam| closed_curve(dam.lake, 4.0))
                .collect();
            let mut by_a_lake = vec![0; lakes.len()];
            for grove in woods.groves {
                let mut here = 0;
                let snow = circuit.scenery.snow;
                let all = grove.grown(&track, &terrain, |_, _| true);
                for grown in all.into_iter().filter_map(|one| one.under(snow)) {
                    let at = grown.at.translation.xz();
                    assert!(
                        track.nearest(at).distance > track.wall() + 0.7,
                        "{name}, {at}"
                    );
                    assert!(terrain.height(at) > terrain.water_level(at), "{name}, {at}");
                    // (A dam's lake has them round it, and none in it.)
                    for (shore, near) in lakes.iter().zip(&mut by_a_lake) {
                        let out = -signed_distance(shore, at);
                        assert!(out > 0.0, "{name}: in the lake at {at}");
                        *near += (out < 40.0) as usize;
                    }
                    here += 1;
                    if !kinds.contains(&grown.plant) {
                        kinds.push(grown.plant);
                    }
                }
                assert!(here > 0, "{name}: nothing grows along {:?}", grove.plants);
                count += here;
            }
            assert!((500..9000).contains(&count), "{name}: {count}");
            assert!(
                by_a_lake.iter().all(|&near| near > 3),
                "{name}: {by_a_lake:?}"
            );
        }
        let missing: Vec<_> = (Plant::ALL.iter())
            .filter(|plant| !kinds.contains(plant))
            // (The tropics' trees, which no circuit grows since Loop Island has
            // low-poly ones: kept for one that will.)
            .filter(|plant| {
                !matches!(
                    plant,
                    Plant::FlameTree
                        | Plant::Jacaranda
                        | Plant::Banyan
                        | Plant::Banana
                        | Plant::TropicalWood
                )
            })
            .collect();
        assert!(missing.is_empty(), "that grow nowhere: {missing:?}");
    }
}
