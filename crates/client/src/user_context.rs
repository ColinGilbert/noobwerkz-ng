use std::{collections::HashMap, path::PathBuf};

use crate::{
    asset_manager::*, index_types::*, instance3d::Instance3D, model_material::ModelMaterial,
    scene3d::*, texture::Texture, terrain_model::*, model3d::*, skinned_model3d::*, resource::*,
};

use noobwerkz_shared::{
    index_types::*,
    shapes::{Shape3D, to_shared_shape},
};


use crate::terrain_model::TerrainModel3DVertex;
use kira::{AudioManager, AudioManagerSettings, DefaultBackend};
use noobwerkz_proto::protobuf_schema::*;
use noobwerkz_shared::bone::Bone;
use noobwerkz_shared::serialized_model3d::*;
use noobwerkz_shared::skeleton::Skeleton;
use noobwerkz_skeletal_animation::animation::Animation;
use noobwerkz_skeletal_animation::animation_channel::AnimationChannel;
use noobwerkz_skeletal_animation::animation_graph::AnimationIndex;
use noobwerkz_skeletal_animation::animation_graph_definition::AnimationGraphDefinition;
use rapier3d::geometry::SharedShape;
use std::sync::Arc;
use wgpu::util::DeviceExt;

pub struct UserContext {
    pub asset_mgr: AssetManager,
    pub scenes: Scenes3D<Scene3D>,
    pub active_scene: Scene3DIndex,
    pub audio_mgr: Option<AudioManager>,
    pub shapes: SharedShapes<SharedShape>,
    pub textures: HashMap<TextureIndex, Texture>,
    pub names_to_textures: HashMap<String, TextureIndex>,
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
            textures: HashMap::new(),
            names_to_textures: HashMap::new(),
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



    // TODO: Robustify
    pub fn load_skinned_3d_model_from_protobuf(
        &mut self,
        model_proto: SerializedModel3DProtobuf,
        default_material: &ModelMaterial,
        path: &std::path::Path,
        device: &mut wgpu::Device,
        queue: &mut wgpu::Queue,
        texture_layout: &wgpu::BindGroupLayout,
    ) -> Option<SkinnedModel3D> {
        let mut model_results = SkinnedModel3D::new();
        let model = SerializedModel3D::from_protobuf(model_proto);
        if model.is_none() {
            println!("Could not load skinned 3d model from protobuf");
            return None;
        }
        let mut model = model.unwrap();
        for m in model.meshes.iter_mut() {
            // println!("Mesh {}", m.name);
            let mut verts = Vec::<Model3DVertex>::new();
            let mut indices = Vec::<u32>::new();
            if m.positions.len() != m.normals.len() {
                println!("Not enough normals");
                // TODO: Generate normals
                return None;
            }
            if m.positions.len() != m.uvs.len() {
                println!("Not enough UVs");
                m.uvs.resize(m.positions.len(), [0.0, 0.0]);
            }
            if m.positions.len() != m.bone_indices.len() {
                m.bone_indices.resize(m.positions.len(), [0, 0, 0, 0]);
                //return Option::None;
            }
            if m.positions.len() != m.bone_weights.len() {
                m.bone_weights
                    .resize(m.positions.len(), [0.0, 0.0, 0.0, 0.0]);
                //return Option::None;
            }
            let mut i = 0;

            //m.recalculate_normals();

            // let matrix = glam::Mat4::from_quat(glam::Quat::from_axis_angle(glam::Vec3{x: 1.0, y: 0.0, z: 0.0}, 90.0));
            while i < m.positions.len() {
                let mut v = Model3DVertex::new();
                v.position = m.positions[i];
                v.normal = m.normals[i];
                v.tex_coords = [m.uvs[i][0], m.uvs[i][1]];
                i += 1;
                verts.push(v);
            }

            i = 0;
            while i < m.indices.len() {
                indices.push(m.indices[i]);
                i += 1;
            }
            calculate_tangents_and_bitangents(&mut verts, &indices);

            let mut skinned_verts = Vec::<SkinnedModelVertex3D>::new();

            for (i, v) in verts.iter().enumerate() {
                let mut sv = SkinnedModelVertex3D::from_vert(&v);
                let mut bi = [0; 4]; //m.bone_indices[i];
                for (ii, bone_index) in m.bone_indices[i].iter().enumerate() {
                    // let bone_name = model.bone_names[*bone_index as usize].clone();
                    // let new_index = model.bones[*bone_index as usize];
                    // .bone_names_to_idx[&bone_name];
                    bi[ii] = *bone_index as u32;
                }
                sv.bone_indices = bi;
                sv.bone_indices = m.bone_indices[i];
                sv.bone_weights = m.bone_weights[i];
                skinned_verts.push(sv);
            }

            let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(&format!("{:?} Skinned Vertex Buffer", m.name)),
                contents: bytemuck::cast_slice(&skinned_verts),
                usage: wgpu::BufferUsages::VERTEX,
            });

            let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(&format!("{:?} Skinned Index Buffer", m.name)),
                contents: bytemuck::cast_slice(&indices),
                usage: wgpu::BufferUsages::INDEX,
            });

            model_results.meshes.push(SkinnedTexturedMesh3D {
                name: m.name.clone(),
                vertex_buffer,
                index_buffer,
                num_elements: indices.len() as u32,
                material: ModelMaterialIndex::new(m.material_index as usize),
                translation: glam::Vec3::from_array(m.translation),
                rotation: glam::Quat::from_array(m.rotation),
                scale: glam::Vec3::from_array(m.scale),
                dimensions: glam::Vec3::from_array(m.dimensions),
            });
        }

        if model.materials.len() == 0 {
            model_results.materials.push(default_material.clone());
        }

        for m in &model.materials {
            let name = &m.name;
            let diffuse_texture: Texture;
            if m.diffuse_texture_path != "" {
                let mut full_path = PathBuf::new();
                for p in path {
                    full_path.push(p);
                }
                full_path.push(&m.diffuse_texture_path);
                let diffuse_texture_result = futures::executor::block_on(load_texture(
                    &full_path,
                    false,
                    device,
                    queue,
                    texture_layout,
                ));
                match diffuse_texture_result {
                    Ok(value) => {
                        diffuse_texture = value;
                    }
                    Err(value) => {
                        println!(
                            "Could not load diffuse texture {}, error: {}",
                            m.diffuse_texture_path, value
                        );
                        diffuse_texture = default_material.diffuse_texture.clone();
                    }
                }
            } else {
                diffuse_texture = default_material.diffuse_texture.clone();
            }

            let normal_texture: Texture;
            if m.normals_texture_path != "" {
                let mut full_path = PathBuf::new();
                for p in path {
                    full_path.push(p);
                }
                full_path.push(&m.normals_texture_path);
                let normal_texture_result = futures::executor::block_on(load_texture(
                    &full_path,
                    true,
                    device,
                    queue,
                    texture_layout,
                ));
                match normal_texture_result {
                    Ok(value) => {
                        normal_texture = value;
                    }
                    Err(value) => {
                        println!(
                            "Could not load normals texture {}, error: {}",
                            m.normals_texture_path, value
                        );
                        normal_texture = default_material.normal_texture.clone();
                    }
                }
            } else {
                normal_texture = default_material.normal_texture.clone();
            }

            let material = ModelMaterial::new(
                device,
                &name,
                diffuse_texture,
                normal_texture,
                texture_layout,
                m.base_colour,
                m.metallic,
                m.roughness,
            );

            model_results.materials.push(material);
        }

        let mut skeleton = Skeleton::new();

        for b in &model.bones {
            let mut bone = Bone::new();
            bone.position = glam::Vec3::from_array(b.translation);
            bone.orientation = glam::Quat::from_array(b.rotation);
            bone.scale = glam::Vec3::from_array(b.scale);
            skeleton.bones.push(bone);
            skeleton.parents.push(b.parent);
        }

        skeleton.num_bones = skeleton.bones.len();

        for (i, b) in model.bone_names.iter().enumerate() {
            skeleton.bone_names_to_idx.insert(b.clone(), i);
            skeleton.bone_idx_to_names.insert(i, b.clone());
        }

        //println!("Bones              {:?}", model.bone_names);

        for ibp in &model.inverse_bind_matrices {
            skeleton
                .inverse_bind_matrices
                .push(glam::Mat4::from_cols_array_2d(ibp));
        }
        model_results.skeleton = Arc::new(skeleton);

        let mut anim_channels = Vec::new();

        for a in model.animations.clone() {
            let mut serialized_keyframes_by_bone_idx =
                HashMap::<usize, Vec<SerializedAnimation3DKeyframeTypes>>::new();
            let mut serialized_times_by_bone_idx = HashMap::<usize, Vec<f32>>::new();
            for s in &a.channels {
                if !serialized_keyframes_by_bone_idx.contains_key(&s.bone) {
                    serialized_keyframes_by_bone_idx.insert(s.bone, Vec::new());
                }
                let serialized_keyframes =
                    serialized_keyframes_by_bone_idx.get_mut(&s.bone).unwrap();
                serialized_keyframes.push(s.data.clone());
                serialized_times_by_bone_idx.insert(s.bone, s.times.clone());
            }

            for (i, sk) in serialized_keyframes_by_bone_idx {
                let channel = AnimationChannel::from_serialized(
                    model_results.skeleton.clone(),
                    &sk,
                    &serialized_times_by_bone_idx[&i],
                    i,
                );
                match channel {
                    Some(val) => {
                        anim_channels.push(val);
                    }
                    None => {
                        println!("Invalid animation channel detected.");
                        return None;
                    }
                }
            }
            let animation = Animation::new(&anim_channels, true);

            model_results.animations.push(Arc::new(animation.clone()));
        }

        for (n, i) in &model.animations_by_name {
            model_results
                .animation_names
                .insert(AnimationIndex::new(*i), n.clone());
            model_results
                .animations_idx_by_name
                .insert(n.clone(), AnimationIndex::new(*i));
        }

        // println!("Animation names {:?},", model_results.animation_names);

        Some(model_results)
    }

    pub fn load_3d_model_from_serialized(
        &mut self,
        model: &mut SerializedModel3D,
        default_material: &ModelMaterial,
        filepath: &std::path::Path,
        device: &mut wgpu::Device,
        queue: &mut wgpu::Queue,
        texture_layout: &wgpu::BindGroupLayout,
    ) -> Option<Model3D> {
        let mut model_results = Model3D::new();

        for m in model.meshes.iter_mut() {
            let mut verts = Vec::<Model3DVertex>::new();
            let mut indices = Vec::<u32>::new();
            if m.positions.len() != m.normals.len() {
                return Option::None;
            }
            if m.positions.len() != m.uvs.len() {
                m.uvs.resize(m.positions.len(), [0.0, 0.0]);
            }
            m.recalculate_normals();
            let mut i = 0;
            while i < m.positions.len() {
                let mut v = Model3DVertex::new();
                v.position = m.positions[i];
                v.normal = m.normals[i];
                v.tex_coords = [m.uvs[i][0], m.uvs[i][1]];
                i += 1;
                verts.push(v);
            }
            i = 0;
            while i < m.indices.len() {
                indices.push(m.indices[i]);
                i += 1;
            }

            //;
            calculate_tangents_and_bitangents(&mut verts, &indices);

            // println!("Full path: {}", full_path);
            let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(&format!("{:?} Vertex Buffer", m.name)),
                contents: bytemuck::cast_slice(&verts),
                usage: wgpu::BufferUsages::VERTEX,
            });
            let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(&format!("{:?} Index Buffer", m.name)),
                contents: bytemuck::cast_slice(&indices),
                usage: wgpu::BufferUsages::INDEX,
            });

            model_results.meshes.push(TexturedMesh3D {
                name: m.name.clone(),
                vertex_buffer,
                index_buffer,
                num_elements: indices.len() as u32,
                material: ModelMaterialIndex::new(m.material_index as usize),
                translation: glam::Vec3::from_array(m.translation),
                rotation: glam::Quat::from_array(m.rotation),
                scale: glam::Vec3::from_array(m.scale),
                dimensions: glam::Vec3::from_array(m.dimensions),
            });
        }

        if model.materials.len() == 0 {
            model_results.materials.push(default_material.clone());
        }

        for m in model.materials.iter_mut() {
            let name = &m.name;
            let diffuse_texture: Texture;
            if m.diffuse_texture_path != "" {
                let mut path = PathBuf::new();
                for p in filepath {
                    path.push(p);
                }
                path.push(&m.diffuse_texture_path);
                let diffuse_path = path.as_path();
                let diffuse_texture_result = futures::executor::block_on(load_texture(
                    &diffuse_path,
                    false,
                    device,
                    queue,
                    texture_layout,
                ));
                match diffuse_texture_result {
                    Ok(value) => {
                        diffuse_texture = value;
                    }
                    Err(value) => {
                        println!(
                            "Could not load diffuse texture {}, error: {}",
                            m.diffuse_texture_path, value
                        );
                        diffuse_texture = default_material.diffuse_texture.clone();
                    }
                }
            } else {
                diffuse_texture = default_material.diffuse_texture.clone();
            }

            let normal_texture: Texture;
            // let normals_path = path.clone() + &"/".to_owned() + &m.normals_texture_path;
            if m.normals_texture_path != "" {
                let mut path = PathBuf::new();
                for p in filepath {
                    path.push(p);
                }
                path.push(&m.normals_texture_path);
                println!("Normal texture path {:?}", path);
                let normal_texture_result = futures::executor::block_on(load_texture(
                    path.as_path(),
                    true,
                    device,
                    queue,
                    texture_layout,
                ));
                match normal_texture_result {
                    Ok(value) => {
                        normal_texture = value;
                    }
                    Err(value) => {
                        println!(
                            "Could not load normals texture {}, error: {}",
                            m.normals_texture_path, value
                        );
                        normal_texture = default_material.normal_texture.clone();
                    }
                }
            } else {
                normal_texture = default_material.normal_texture.clone();
            }

            let material = ModelMaterial::new(
                device,
                name,
                diffuse_texture,
                normal_texture,
                texture_layout,
                m.base_colour,
                m.metallic,
                m.roughness,
            );
            model_results.materials.push(material);
        }

        Some(model_results)
    }

    pub fn load_3d_model_from_protobuf(
        &mut self,
        model_proto: SerializedModel3DProtobuf,
        default_material: &ModelMaterial,
        filepath: &std::path::Path,
        device: &mut wgpu::Device,
        queue: &mut wgpu::Queue,
        texture_layout: &wgpu::BindGroupLayout,
    ) -> Option<Model3D> {
        // let mut model_results = Model3D::new();
        let model = SerializedModel3D::from_protobuf(model_proto);
        if model.is_none() {
            return None;
        }
        return self.load_3d_model_from_serialized(
            &mut model.unwrap(),
            default_material,
            filepath,
            device,
            queue,
            texture_layout,
        );
    }

    pub fn load_3d_terrain_model_from_protobuf(
        &mut self,
        model_proto: SerializedTerrainModel3DProtobuf,
        default_material: &ModelMaterial,
        filepath: &std::path::Path,
        device: &mut wgpu::Device,
        queue: &mut wgpu::Queue,
        texture_layout: &wgpu::BindGroupLayout,
    ) -> Option<TerrainModel3D> {
        // This is the function we port...
        let model = SerializedTerrainModel3D::from_protobuf(model_proto);
        if model.is_none() {
            return None;
        }
        return self.load_3d_terrain_model_from_serialized(
            &mut model.unwrap(),
            default_material,
            filepath,
            device,
            queue,
            texture_layout,
        );
    }

    pub fn load_3d_terrain_model_from_serialized(
        &mut self,
        model: &mut SerializedTerrainModel3D,
        default_material: &ModelMaterial,
        filepath: &std::path::Path,
        device: &mut wgpu::Device,
        queue: &mut wgpu::Queue,
        texture_layout: &wgpu::BindGroupLayout,
    ) -> Option<TerrainModel3D> {
        // This is the function we port...
        let mut model_results = TerrainModel3D::new();
        for m in model.meshes.iter_mut() {
            let mut verts = Vec::<TerrainModel3DVertex>::new();
            let mut indices = Vec::<u32>::new();
            if m.positions.len() != m.normals.len() {
                return None;
            }
            if m.positions.len() != m.uvs.len() {
                m.uvs.resize(m.positions.len(), [0.0, 0.0]);
            }
            let mut i = 0;
            while i < m.positions.len() {
                let mut v = TerrainModel3DVertex::new();
                v.position = m.positions[i];
                v.normal = m.normals[i];
                i += 1;
                verts.push(v);
            }
            i = 0;
            while i < m.indices.len() {
                indices.push(m.indices[i]);
                i += 1;
            }

            // println!("Full path: {}", full_path);
            let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(&format!("{:?} Vertex Buffer", m.name)),
                contents: bytemuck::cast_slice(&verts),
                usage: wgpu::BufferUsages::VERTEX,
            });
            let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(&format!("{:?} Index Buffer", m.name)),
                contents: bytemuck::cast_slice(&indices),
                usage: wgpu::BufferUsages::INDEX,
            });

            model_results.meshes.push(TexturedMesh3D {
                name: m.name.clone(),
                vertex_buffer,
                index_buffer,
                num_elements: indices.len() as u32,
                material: ModelMaterialIndex::new(m.material_index as usize),
                translation: glam::Vec3::from_array(m.translation),
                rotation: glam::Quat::from_array(m.rotation),
                scale: glam::Vec3::from_array(m.scale),
                dimensions: glam::Vec3::from_array(m.dimensions),
            });
        }

        if model.materials.len() == 0 {
            model_results.materials.push(default_material.clone());
        }

        for m in model.materials.iter_mut() {
            let name = &m.name;
            let diffuse_texture: Texture;
            if m.diffuse_texture_path != "" {
                let mut path = PathBuf::new();
                for p in filepath {
                    path.push(p);
                }
                path.push(&m.diffuse_texture_path);
                let diffuse_path = path.as_path();
                let diffuse_texture_result = futures::executor::block_on(load_texture(
                    &diffuse_path,
                    false,
                    device,
                    queue,
                    texture_layout,
                ));
                match diffuse_texture_result {
                    Ok(value) => {
                        diffuse_texture = value;
                    }
                    Err(value) => {
                        println!(
                            "Could not load diffuse texture {}, error: {}",
                            m.diffuse_texture_path, value
                        );
                        diffuse_texture = default_material.diffuse_texture.clone();
                    }
                }
            } else {
                diffuse_texture = default_material.diffuse_texture.clone();
            }

            let normal_texture: Texture;
            // let normals_path = path.clone() + &"/".to_owned() + &m.normals_texture_path;
            if m.normals_texture_path != "" {
                let mut path = PathBuf::new();
                for p in filepath {
                    path.push(p);
                }
                path.push(&m.normals_texture_path);
                println!("Normal texture path {:?}", path);
                let normal_texture_result = futures::executor::block_on(load_texture(
                    path.as_path(),
                    true,
                    device,
                    queue,
                    texture_layout,
                ));
                match normal_texture_result {
                    Ok(value) => {
                        normal_texture = value;
                    }
                    Err(value) => {
                        println!(
                            "Could not load normals texture {}, error: {}",
                            m.normals_texture_path, value
                        );
                        normal_texture = default_material.normal_texture.clone();
                    }
                }
            } else {
                normal_texture = default_material.normal_texture.clone();
            }
            let material = ModelMaterial::new(
                device,
                name,
                diffuse_texture,
                normal_texture,
                texture_layout,
                m.base_colour,
                m.metallic,
                m.roughness,
            );
            model_results.materials.push(material);

            ////////////////////////////
        }
        Some(model_results)
    }

}
