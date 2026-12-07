use std::collections::HashMap;
use glam::Mat4;
use noobwerkz_shared::index_types::SharedShapeIndex;
use rapier3d::geometry::{Collider};
use crate::{index_types::Model3DIndex};

pub struct Building3DPieceTemplate {
    pub name: String,
}

pub struct Building3DPieceBlueprint {
    pub model_idx: Model3DIndex,
    pub hulls: SharedShapeIndex,
}

pub struct Building3DPiece {
    pub model_idx: Model3DIndex,
    pub collider: Collider,
    pub matrix: Mat4,
}

#[derive(Default)]
pub struct Building3D {
    pub floors: HashMap<isize, Vec<Building3DPiece>>,
}

impl Building3D {
    pub fn new() -> Self {
        Self {
            floors: HashMap::new(),
        }
    }

}