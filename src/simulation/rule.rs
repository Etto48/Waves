use crate::simulation::simulation::DataType;

#[derive(Debug, Clone, Copy)]
pub enum Rule {
    Attraction {
        src_field: usize,
        dst_field: usize,
        strength: DataType,
    }
}