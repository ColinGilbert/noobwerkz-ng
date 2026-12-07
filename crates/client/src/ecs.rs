#![allow(unused)]
use crate::building3d::Building3D;
use crate::ecs_components_common::*;
use crate::index_types::*;
use crate::scene3d::Characters3DContext;
use noobwerkz_shared::index_types::SharedShapeIndex;
use rapier3d::math::Orientation;
use winit::dpi::Position;
use zero_ecs::*;

#[derive(Default)]
pub struct CharacterTypeIndexComponent {
    pub val: Characters3DContextIndex,
}

#[derive(Default)]
pub struct CharacterInstanceIndexComponent {
    pub val: Character3DIndex,
}

pub struct CharactersContextsResource<'a> {
    pub val: &'a mut Vec<Characters3DContext>,
}

impl<'a> CharactersContextsResource<'a> {
    pub fn new(contexts: &'a mut Vec<Characters3DContext>) -> Self {
        Self { val: contexts }
    }
}

#[entity]
#[derive(Default)]
pub struct CharacterEntity {
    pub type_idx: CharacterTypeIndexComponent,
    pub instance_idx: CharacterInstanceIndexComponent,
    pub position: PositionComponent,
    pub velocity: VelocityComponent,
    pub orientation: OrientationComponent,
    pub speed: SpeedComponent,
    pub path: PathComponent,
    pub character_component: CharacterComponent, // Sometimes we need to filter on this
}

#[derive(Default)]
pub struct Model3DIndexComponent {
    pub val: Model3DIndex,
}

#[derive(Default)]
pub struct SharedShapeIndexComponent {
    pub val: SharedShapeIndex,
}
#[derive(Default)]
pub struct BuildingComponent {
    pub val: Building3D,
}

#[entity]
#[derive(Default)]
pub struct BuildingEntity {
    pub building_component: BuildingComponent,
    pub position: PositionComponent,
    pub orientation: OrientationComponent,
}


ecs_world!(CharacterEntity, BuildingEntity);


#[system_for_each(World)]
fn update_positions(
    type_idx: &CharacterTypeIndexComponent,
    instance_idx: &CharacterInstanceIndexComponent,
    position: &mut PositionComponent,
    velocity: &mut VelocityComponent,
    orientation: &mut OrientationComponent,
    speed: &mut SpeedComponent,
    path: &mut PathComponent,
    dt: &DeltaTimeResource,
    all_characters_contexts: &mut CharactersContextsResource,
) {
    let characters_ctx = &mut all_characters_contexts.val[type_idx.val.get() as usize];
    let character = &mut characters_ctx.characters[instance_idx.val];
    let mut position_temp = position.val;
    let mut orientation_temp = orientation.val;
    let mut velocity_temp = velocity.val;
    position_temp += velocity_temp * dt.val;
    position.val = position_temp;
    // character.
    character.common.position = position_temp;
    character.common.orientation = orientation_temp;
    let mut speed_temp = speed.val;
    let path = &mut path.val;
}
