use std::{collections::HashMap, path::PathBuf};

use crate::{
    asset_manager::*, building3d::Building3DPieceBlueprint, index_types::*, instance3d::Instance3D,
    model_material::ModelMaterial, scene3d::*,
};

use noobwerkz_shared::{
    index_types::*,
    shapes::{Shape3D, to_shared_shape},
};

use kira::{AudioManager, AudioManagerSettings, DefaultBackend};
use noobwerkz_skeletal_animation::animation_graph_definition::AnimationGraphDefinition;
use rapier3d::geometry::SharedShape;

pub struct UserContext {
    pub asset_mgr: AssetManager,
    pub scenes: Scenes3D<Scene3D>,
    pub active_scene: Scene3DIndex,
    pub audio_mgr: Option<AudioManager>,
    pub shapes: SharedShapes<SharedShape>,
    pub shapes_by_name: HashMap<String, SharedShapeIndex>,
    pub shape_names: HashMap<SharedShapeIndex, String>,
    pub names_to_textures: HashMap<String, TextureIndex>,
    pub building_piece_blueprints: Building3DPieceBlueprints<Building3DPieceBlueprint>,
    pub building_pieces_by_name: HashMap<String, Building3DPieceBlueprintIndex>,
    pub building_pieces_names: HashMap<Building3DPieceBlueprintIndex, String>,
    pub time_elapsed: u128, // TODO: Replace with web_time::Duration??
}

impl UserContext {
    pub fn new() -> Self {
        let asset_mgr = AssetManager::new();
        let scenes = Scenes3D::new();
        let audio_mgr_res = AudioManager::<DefaultBackend>::new(AudioManagerSettings::default());
        let mut audio_mgr: Option<AudioManager> = None;

        match audio_mgr_res {
            Ok(val) => audio_mgr = Some(val),
            Err(err) => {
                println!("Could not create audio manager. Error: {}", err)
            }
        }
        Self {
            asset_mgr,
            scenes,
            active_scene: Scene3DIndex::new(0),
            shapes: SharedShapes::new(),
            shapes_by_name: HashMap::new(),
            shape_names: HashMap::new(),
            names_to_textures: HashMap::new(),
            building_piece_blueprints: Building3DPieceBlueprints::new(),
            building_pieces_by_name: HashMap::new(),
            building_pieces_names: HashMap::new(),
            audio_mgr,
            time_elapsed: 0,
        }
    }

    pub fn add_scene(&mut self, scene: Scene3D) -> Scene3DIndex {
        self.scenes.push(scene);
        Scene3DIndex::from(self.scenes.len() - 1)
    }

    pub fn load_character(
        &mut self,
        path: &PathBuf,
        name: &str,
        scene_id: Scene3DIndex,
        instances: &Vec<Instance3D>,
        animgraph_definition: &AnimationGraphDefinition,
        device: &mut wgpu::Device,
        queue: &mut wgpu::Queue,
        debug_material: &ModelMaterial,
        texture_bind_group_layout: &wgpu::BindGroupLayout,
        bone_matrices_bind_group_layout: &wgpu::BindGroupLayout,
    ) {
        let character = self.asset_mgr.load_protobuf_skinned_3d_model_from_file(
            &path,
            name,
            device,
            queue,
            debug_material,
            texture_bind_group_layout,
        );

        match character {
            Ok(val) => {
                self.scenes[scene_id].add_characters(
                    device,
                    bone_matrices_bind_group_layout,
                    val,
                    instances,
                    animgraph_definition,
                    &self.asset_mgr.skinned_models[val].animations,
                    self.asset_mgr.skinned_models[val].skeleton.clone(),
                    &self.asset_mgr.skinned_models[val].animations_idx_by_name,
                    name.to_owned(),
                );
            }
            Err(err) => {
                println!(
                    "Could not load skinned mode for character {}. Error: {}",
                    name, err
                );
            }
        }
    }

    pub fn add_shape(&mut self, shape: &Shape3D) -> Option<SharedShapeIndex> {
        let new_index = SharedShapeIndex::new(self.shapes.len());
        let shared = to_shared_shape(shape);
        match shared {
            Some(val) => {
                self.shapes.push(val);
                return Some(new_index);
            }
            None => {
                return None;
            }
        }
    }
}
