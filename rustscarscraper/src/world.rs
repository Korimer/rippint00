use crate::urls::{PageLocation, ScarUrl};

use std::collections::{HashSet, VecDeque};

enum Direction {
    N,E,S,W
}

enum LocationType {}

struct Cord(usize, usize);

struct TileMetaData {
    pagelocation: Box<PageLocation>,
    location_type: Box<str>,
    has_dz: Box<bool>,
    full_page: Box<str>
}

struct TileData {
    location: Cord,
    reachable_via: Box<ScarUrl>,
    meta: TileMetaData
}

struct World {
    grid: VecDeque<VecDeque<TileData>>,
    unexplored: HashSet<Cord>,
}
