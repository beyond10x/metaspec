//! The neighbours of a point of a [`Space`]: one marked place one step along its range, every
//! other place kept (`story:search-hill-climb`). A place has up to two neighbours, the next and
//! the previous value of its range; a place of one value has none.

use crate::search::space::Space;

/// The neighbours of `point`, numbered as [`Space::point`] numbers points, in ascending order;
/// none past the last point.
pub fn of(space: &Space, point: u64) -> Vec<u64> {
    let Some(at) = space.positions(point) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (k, place) in space.places.iter().enumerate() {
        let steps = [at[k].checked_sub(1), Some(at[k] + 1)];
        for i in steps
            .into_iter()
            .flatten()
            .filter(|&i| i < place.range.len())
        {
            let mut moved = at.clone();
            moved[k] = i;
            out.extend(space.number(&moved));
        }
    }
    out.sort_unstable();
    out
}
