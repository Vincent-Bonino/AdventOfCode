use itertools::Itertools;
use rapidhash::RapidHashMap;

#[derive(Default)]
pub(super) struct LightGrid {
    /// Bidirectional relation graph
    pub graph: RapidHashMap<u32, Vec<u32>>,

    /// ID of the lights at the corners of the grid
    pub corners: Vec<u32>,

    /// Number of lights on the grid
    pub nb_lights: usize,

    /// Size of the grid (a square of size*size lights)
    pub size: usize,
}

impl LightGrid {
    pub fn new(graph: RapidHashMap<u32, Vec<u32>>) -> Self {
        let corners: Vec<u32> = graph
            .iter()
            .filter_map(|(k, v)| if v.len() == 2 { Some(*k) } else { None })
            .sorted()
            .collect();
        let nb_lights: usize = graph.keys().len();
        let size: usize = nb_lights.isqrt();

        Self {
            graph,
            corners,
            nb_lights,
            size,
        }
    }
}
