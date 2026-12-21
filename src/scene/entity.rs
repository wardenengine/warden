#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entity {
    pub id: u32,
    pub generation: u32,
}
pub struct EntityAllocator {
    generations: Vec<u32>,
    free_ids: Vec<u32>,
}
