// This code serves as a simplified way for asset loading.
use crate::{
    index_types::*, model_material::ModelMaterial, model3d::*, resource::*, skinned_model3d::*,
    terrain_model::*, texture::*,
};
use anyhow::{ anyhow};
use kira::sound::static_sound::StaticSoundData;
use noobwerkz_proto::protobuf_schema::*;
use noobwerkz_shared::{
    bone::Bone, serialized_model3d::{
        SerializedAnimation3DKeyframeTypes, SerializedModel3D, SerializedTerrainModel3D,
    }, skeleton::Skeleton,
};
use noobwerkz_skeletal_animation::{
    animation::Animation, animation_channel::AnimationChannel, animation_graph::AnimationIndex,
};
use std::{collections::*, path::*, result::Result::*, sync::Arc};
use wgpu::util::DeviceExt;

pub struct AssetManager {
    pub models_by_name: HashMap<String, Model3DIndex>,
    pub skinned_models_by_name: HashMap<String, SkinnedModel3DIndex>,
    pub textures_by_name: HashMap<String, TextureIndex>,
    pub audio_clips_by_name: HashMap<String, AudioClipIndex>,

    pub model_names: HashMap<Model3DIndex, String>,
    pub skinned_model_names: HashMap<SkinnedModel3DIndex, String>,
    pub texture_names: HashMap<TextureIndex, String>,
    pub audio_clip_names: HashMap<AudioClipIndex, String>,

    pub models: Models3D<Model3D>,
    pub skinned_models: SkinnedModels3D<SkinnedModel3D>,
    pub terrain_models: TerrainModels3D<TerrainModel3D>,
    pub textures: Textures<Texture>,
    pub audio_clips: AudioClips<StaticSoundData>,
}

impl AssetManager {
    pub fn new() -> Self {
        Self {
            models_by_name: HashMap::new(),
            skinned_models_by_name: HashMap::new(),
            textures_by_name: HashMap::new(),
            audio_clips_by_name: HashMap::new(),
            model_names: HashMap::new(),
            skinned_model_names: HashMap::new(),
            texture_names: HashMap::new(),
            audio_clip_names: HashMap::new(),
            models: Models3D::new(),
            skinned_models: SkinnedModels3D::<SkinnedModel3D>::new(),
            terrain_models: TerrainModels3D::<TerrainModel3D>::new(),
            textures: Textures::new(),
            audio_clips: AudioClips::new(),
        }
    }

    pub fn load_protobuf_3d_model_from_file(
        &mut self,
        filepath: &std::path::PathBuf,
        name: &str,
        device: &mut wgpu::Device,
        queue: &mut wgpu::Queue,
        default_material: &ModelMaterial,
        texture_layout: &wgpu::BindGroupLayout,
    ) -> anyhow::Result<Model3DIndex> {
        let serialized_opt = load_protobuf_model(filepath.as_path());

        match serialized_opt {
            Some(serialized) => {
                let mut path = filepath.clone();
                path.pop();
                let model = self.load_3d_model_from_protobuf(
                    serialized,
                    default_material,
                    &path.as_path(),
                    device,
                    queue,
                    texture_layout,
                );
                match model {
                    Ok(val) => {
                        return anyhow::Result::Ok(val);
                    }
                    Err(err) => {
                        return anyhow::Result::Err(anyhow!(format!(
                            "Could not load protobuf model {} from file: {}",
                            name, err
                        )));
                    }
                }
            }
            None => Err(anyhow!("AssetManager: Could not load serialized 3D model")),
        }
    }

    pub fn load_protobuf_3d_model_from_mem(
        &mut self,
        serialized: SerializedModel3DProtobuf,
        name: &str,
        texture_filepath: &PathBuf,
        device: &mut wgpu::Device,
        queue: &mut wgpu::Queue,
        default_material: &ModelMaterial,
        texture_layout: &wgpu::BindGroupLayout,
    ) -> anyhow::Result<Model3DIndex> {
        let model = self.load_3d_model_from_protobuf(
            serialized,
            default_material,
            &texture_filepath.as_path(),
            device,
            queue,
            texture_layout,
        );
        match model {
            Ok(val) => {
                return anyhow::Result::Ok(val);
            }
            Err(err) => {
                return anyhow::Result::Err(anyhow!(format!(
                    "Could not load protobuf model {} from memory: {}",
                    name, err
                )));
            }
        }
    }

    pub fn load_protobuf_skinned_3d_model_from_file(
        &mut self,
        filepath: &std::path::PathBuf,
        name: &str,
        device: &mut wgpu::Device,
        queue: &mut wgpu::Queue,
        default_material: &ModelMaterial,
        texture_layout: &wgpu::BindGroupLayout,
    ) -> anyhow::Result<SkinnedModel3DIndex> {
        let serialized_opt = load_protobuf_model(filepath.as_path());
        match serialized_opt {
            Some(serialized) => {
                let mut path = filepath.clone();
                path.pop();
                let model = self.load_skinned_3d_model_from_protobuf(
                    serialized,
                    default_material,
                    &path.as_path(),
                    device,
                    queue,
                    texture_layout,
                );
                match model {
                    Ok(val) => {
                        return anyhow::Result::Ok(val);
                    }
                    Err(err) => {
                        return anyhow::Result::Err(anyhow!(format!(
                            "Skinned model {} refused to load properly from file: {}",
                            name, err
                        )));
                    }
                }
            }
            None => Err(anyhow!(
                "AssetManager: Could not load serialized 3D skinned model from file."
            )),
        }
    }

    pub fn load_protobuf_terrain_3d_model_from_mem(
        &mut self,
        serialized: SerializedTerrainModel3DProtobuf,
        texture_filepath: &PathBuf,
        device: &mut wgpu::Device,
        queue: &mut wgpu::Queue,
        default_material: &ModelMaterial,
        texture_layout: &wgpu::BindGroupLayout,
    ) -> anyhow::Result<TerrainModel3DIndex> {
        let model = self.load_3d_terrain_model_from_protobuf(
            serialized,
            default_material,
            &texture_filepath.as_path(),
            device,
            queue,
            texture_layout,
        );
        match model {
            Ok(val) => {
                return anyhow::Result::Ok(val);
            }
            Err(err) => {
                return anyhow::Result::Err(anyhow!(format!(
                    "Could not load terrain model from memory:, {}", err
                )));
            }
        }
    }

    pub fn load_serialized_3d_model_from_mem(
        &mut self,
        serialized: &mut SerializedModel3D,
        name: &str,
        texture_filepath: &PathBuf,
        device: &mut wgpu::Device,
        queue: &mut wgpu::Queue,
        default_material: &ModelMaterial,
        texture_layout: &wgpu::BindGroupLayout,
    ) -> anyhow::Result<Model3DIndex> {
        let model = self.load_3d_model_from_serialized(
            serialized,
            default_material,
            &texture_filepath.as_path(),
            device,
            queue,
            texture_layout,
        );
        match model {
            Ok(val) => {
                return anyhow::Result::Ok(val);
            }
            Err(err) => {
                return anyhow::Result::Err(anyhow!(format!(
                    "Could not load model {} from memory: {}",
                    name, err
                )));
            }
        }
    }

    pub fn load_serialized_terrain_3d_model_from_mem(
        &mut self,
        serialized: &mut SerializedTerrainModel3D,
        texture_filepath: &PathBuf,
        device: &mut wgpu::Device,
        queue: &mut wgpu::Queue,
        default_material: &ModelMaterial,
        texture_layout: &wgpu::BindGroupLayout,
    ) -> anyhow::Result<TerrainModel3DIndex> {
        let model = self.load_3d_terrain_model_from_serialized(
            serialized,
            default_material,
            &texture_filepath.as_path(),
            device,
            queue,
            texture_layout,
        );
        match model {
            Ok(val) => {
                return anyhow::Result::Ok(val);
            }
            Err(err) => {
                return anyhow::Result::Err(anyhow!(format!("Could not load terrain model from memory: {}", err)));
            }
        }
    }

    pub fn load_skinned_3d_model_from_protobuf(
        &mut self,
        model_proto: SerializedModel3DProtobuf,
        default_material: &ModelMaterial,
        path: &std::path::Path,
        device: &mut wgpu::Device,
        queue: &mut wgpu::Queue,
        texture_layout: &wgpu::BindGroupLayout,
    ) -> anyhow::Result<SkinnedModel3DIndex> {
        let mut model_results = SkinnedModel3D::new();
        let model = SerializedModel3D::from_protobuf(model_proto);
        if model.is_none() {
            return anyhow::Result::Err(anyhow!("Could not load skinned 3d model from protobuf"));
        }
        let mut model = model.unwrap();
        for m in model.meshes.iter_mut() {
            // println!("Mesh {}", m.name);
            let mut verts = Vec::<Model3DVertex>::new();
            let mut indices = Vec::<u32>::new();
            if m.positions.len() != m.normals.len() {
                return anyhow::Result::Err(anyhow!("Not enough normals")); // TODO: Generate normals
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
                let diffuse_pathname = full_path.clone().into_string().unwrap();
                let diffuse_texture_result = self.load_texture_from_file(
                    &full_path,
                    &diffuse_pathname,
                    false,
                    device,
                    queue,
                    texture_layout,
                );
                match diffuse_texture_result {
                    Ok(value) => {
                        diffuse_texture = self.textures[value].clone();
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
                let normals_filename = full_path.clone().into_string().unwrap();
                let normal_texture_result = self.load_texture_from_file(
                    &full_path,
                    &normals_filename,
                    true,
                    device,
                    queue,
                    texture_layout,
                );
                match normal_texture_result {
                    Ok(value) => {
                        normal_texture = self.textures[value].clone();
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
                        return anyhow::Result::Err(anyhow!("Invalid animation channel detected"));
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
        let index_results = SkinnedModel3DIndex::new(self.skinned_models.len());
        self.skinned_models.push(model_results);
        Ok(index_results)
    }

    pub fn load_3d_model_from_serialized(
        &mut self,
        model: &mut SerializedModel3D,
        default_material: &ModelMaterial,
        filepath: &std::path::Path,
        device: &mut wgpu::Device,
        queue: &mut wgpu::Queue,
        texture_layout: &wgpu::BindGroupLayout,
    ) -> anyhow::Result<Model3DIndex> {
        let mut model_results = Model3D::new();

        for m in model.meshes.iter_mut() {
            let mut verts = Vec::<Model3DVertex>::new();
            let mut indices = Vec::<u32>::new();
            if m.positions.len() != m.normals.len() {
                return anyhow::Result::Err(anyhow!(
                    "No normals when loading model from serialized representation."
                ));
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
                let diffuse_filename = path.clone().into_string().unwrap();
                let diffuse_path = path.as_path();
                let diffuse_texture_result = self.load_texture_from_file(
                    &diffuse_path,
                    &diffuse_filename,
                    false,
                    device,
                    queue,
                    texture_layout,
                );
                match diffuse_texture_result {
                    Ok(value) => {
                        diffuse_texture = self.textures[value].clone();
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
                let normals_filename = path.clone().into_string().unwrap();
                let normal_texture_result = self.load_texture_from_file(
                    path.as_path(),
                    &normals_filename,
                    true,
                    device,
                    queue,
                    texture_layout,
                );
                match normal_texture_result {
                    Ok(value) => {
                        normal_texture = self.textures[value].clone();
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

        let model_idx_result = Model3DIndex::new(self.models.len());

        self.models.push(model_results);

        anyhow::Result::Ok(model_idx_result)
    }

    pub fn load_3d_model_from_protobuf(
        &mut self,
        model_proto: SerializedModel3DProtobuf,
        default_material: &ModelMaterial,
        filepath: &std::path::Path,
        device: &mut wgpu::Device,
        queue: &mut wgpu::Queue,
        texture_layout: &wgpu::BindGroupLayout,
    ) -> anyhow::Result<Model3DIndex> {
        // let mut model_results = Model3D::new();
        let model = SerializedModel3D::from_protobuf(model_proto);
        if model.is_none() {
            return anyhow::Result::Err(anyhow!(
                "Error loading model from protobuf: No model found."
            ));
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
    ) -> anyhow::Result<TerrainModel3DIndex> {
        // This is the function we port...
        let model = SerializedTerrainModel3D::from_protobuf(model_proto);
        if model.is_none() {
            return anyhow::Result::Err(anyhow!("Could not load 3D terrain model from protobuf."));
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
    ) -> anyhow::Result<TerrainModel3DIndex> {
        // This is the function we port...
        let mut model_results = TerrainModel3D::new();
        for m in model.meshes.iter_mut() {
            let mut verts = Vec::<TerrainModel3DVertex>::new();
            let mut indices = Vec::<u32>::new();
            if m.positions.len() != m.normals.len() {
                return anyhow::Result::Err(anyhow!("Normals not equal to positions."));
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
                let diffuse_pathname = path.clone().into_string().unwrap();
                let diffuse_texture_result = self.load_texture_from_file(
                    &diffuse_path,
                    &diffuse_pathname,
                    false,
                    device,
                    queue,
                    texture_layout,
                );
                match diffuse_texture_result {
                    Ok(value) => {
                        diffuse_texture = self.textures[value].clone();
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
                let normals_pathname = path.clone().into_string().unwrap();
                let normal_texture_result = self.load_texture_from_file(
                    path.as_path(),
                    &normals_pathname,
                    true,
                    device,
                    queue,
                    texture_layout,
                );
                match normal_texture_result {
                    Ok(value) => {
                        normal_texture = self.textures[value].clone();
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

        let index_results = TerrainModel3DIndex::new(self.terrain_models.len());

        self.terrain_models.push(model_results);

        anyhow::Result::Ok(index_results)
    }

    // Deduplicates based on name
    pub fn load_texture_from_file(
        &mut self,
        filepath: &Path,
        name: &String,
        is_normal_map: bool,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        texture_bind_group_layout: &wgpu::BindGroupLayout,
    ) -> anyhow::Result<TextureIndex> {
        let results = self.textures_by_name.get(name);
        if results.is_none() {
        let tex = futures::executor::block_on(load_texture(filepath, is_normal_map, device, queue, texture_bind_group_layout));
        match tex {
            anyhow::Result::Ok(val) => {
                self.textures.push(val);
                let idx = TextureIndex::new(self.textures.len() - 1);
                self.texture_names.insert(idx, name.to_owned());
                self.textures_by_name.insert(name.to_owned(), idx);
                return anyhow::Result::Ok(idx);
            }
            Err(msg) => {
                return anyhow::Result::Err(anyhow!(format!(
                    "Could not load texture file {}",
                    msg
                )));
            }
        }
    } else { // if we actually have a texture
        Ok(*results.unwrap())
    }
    }

    pub fn load_audio_clip_from_file(
        &mut self,
        filepath: &Path,
        name: &str,
    ) -> anyhow::Result<AudioClipIndex> {
        let audio_bytes = StaticSoundData::from_file(filepath);
        match audio_bytes {
            anyhow::Result::Ok(val) => {
                self.audio_clips.push(val);
                let idx = AudioClipIndex::new(self.audio_clips.len() - 1);
                self.audio_clip_names.insert(idx, name.to_owned());
                self.audio_clips_by_name.insert(name.to_owned(), idx);
                return anyhow::Result::Ok(idx);
            }
            Err(msg) => {
                return anyhow::Result::Err(anyhow!(format!("Could not load audio file {}", msg)));
            }
        }
    }


     pub fn get_texture_by_name(&self, name: &String) -> anyhow::Result<Texture> {
        if self.textures_by_name.contains_key(name) {
            let key = self.textures_by_name[name];
            return anyhow::Result::Ok(self.textures[key].clone())
        }
        anyhow::Result::Err(anyhow!(format!("Could not find texture {}", name)))
    }


    // pub fn load_skeleton_from_file(
    //     &mut self,
    //     filepath: &std::path::Path,
    //     name: &str,
    //     device: &wgpu::Device,
    //     queue: &wgpu::Queue,
    // ) {
    // }

    // pub fn load_animation_from_file(
    //     &mut self,
    //     filepath: &std::path::Path,
    //     name: &str,
    //     device: &wgpu::Device,
    //     queue: &wgpu::Queue,
    // ) {
    // }
}
