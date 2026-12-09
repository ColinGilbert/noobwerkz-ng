use noobwerkz_client::building3d::Building3DPieceBlueprint;
use noobwerkz_client::camera3d::*;
use noobwerkz_client::glam;
use noobwerkz_client::glam::Vec3;
use noobwerkz_client::graphics::*;
use noobwerkz_client::index_types::*;
use noobwerkz_client::instance3d::*;
use noobwerkz_client::light3d::Light3DUniform;
use noobwerkz_client::model3d_node::*;
use noobwerkz_client::scene3d::*;
use noobwerkz_client::simple_particles::ParticleEffect;
use noobwerkz_client::user_context::UserContext;
use noobwerkz_shared::serialized_model3d::SerializedModel3D;
use rapier3d::geometry::SharedShape;
use rapier3d::math::Pose3;
// use noobwerkz_shared::serialized_model3d::*;
use std::fs;
use std::path::PathBuf;
// use noobwerkz_shared::noise::*;
// use noobwerkz_shared::serialized_model3d::SerializedMesh3D;
use crate::user_data::*;
use noobwerkz_proto::protobuf_schema::*;
use noobwerkz_shared::shapes::*;
use noobwerkz_skeletal_animation::animation_graph_definition::*;
use prost::Message;

// MODIFY ME!
pub fn user_setup(
    gfx_ctx: &mut GraphicsContext,
    user_ctx: &mut UserContext,
    lights: &mut Vec<Light3DUniform>,
) {
    let u = user_ctx;
    let user_data = USER_DATA
        .lock()
        .expect("UserData poisoned during user_update()");

    if user_data.works {
        println!("User data initialized");
    }
    let projection = Projection3D::new(
        gfx_ctx.config.height,
        gfx_ctx.config.width,
        degrees_to_radians(45.0),
        0.01,
        1000.0,
    );

    let mut path = std::path::PathBuf::new();
    path.push("res");
    let mut navmesh_config_path = path.clone();
    navmesh_config_path.push("navmesh_config.json");

    let s = Scene3D::new(
        &noobwerkz_client::glam::Vec3 {
            x: 0.0,
            y: -9.81,
            z: 0.0,
        },
        navmesh_config_path,
    );

    let current_scene = u.add_scene(s);

    let c = Camera3D::new(
        &noobwerkz_client::glam::Vec3 {
            x: 0.0,
            y: 1.0,
            z: 3.0,
        },
        &noobwerkz_client::glam::Vec3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        &noobwerkz_client::glam::Vec3::Y,
        0.1,
        0.1,
        projection,
    );

    let mut cesium_man_path = path.clone();
    cesium_man_path.push("cesium-man-model.bin");

    const SPACE_BETWEEN: f32 = 1.6;
    let mut cesium_man_instances = Vec::<Instance3D>::new();
    for outer in 0..10 {
        for inner in 0..10 {
            cesium_man_instances.push(Instance3D {
                position: noobwerkz_client::glam::Vec3::from_array([
                    SPACE_BETWEEN * outer as f32,
                    3.0,
                    SPACE_BETWEEN * inner as f32,
                ]),
                orientation: noobwerkz_client::glam::Quat::IDENTITY, //from_rotation_z(degrees_to_radians(90.0)) * noobwerkz_client::glam::Quat::from_rotation_x(degrees_to_radians(-90.0)),
                scale: noobwerkz_client::glam::Vec3::splat(1.0),
            });
        }
    }

    let mut cesium_man_animgraph_definition = AnimationGraphDefinition::new();
    let root_node_def = GenericNodeDefinition::Sampler(SamplerNodeDefinition {
        speed: 1.0,
        animation_name: "0".to_owned(),
        looping: true,
        name: "walk".to_owned(),
    });

    let root = cesium_man_animgraph_definition
        .graph
        .add_node(root_node_def);
    cesium_man_animgraph_definition.root = Some(root);

    u.load_character(
        &cesium_man_path,
        "CesiumMan",
        current_scene,
        &cesium_man_instances,
        &cesium_man_animgraph_definition,
        &mut gfx_ctx.device,
        &mut gfx_ctx.queue,
        &gfx_ctx.debug_material,
        &gfx_ctx.texture_bind_group_layout,
        &gfx_ctx.bone_matrices_bind_group_layout,
    );

    let mut king_path = path.clone();
    king_path.push("King.bin");

    let mut king_instances = Vec::<Instance3D>::new();
    for outer in 0..10 {
        for inner in 0..10 {
            king_instances.push(Instance3D {
                position: noobwerkz_client::glam::Vec3::from_array([
                    SPACE_BETWEEN * outer as f32,
                    -2.0,
                    SPACE_BETWEEN * inner as f32,
                ]),
                orientation: noobwerkz_client::glam::Quat::IDENTITY, //from_rotation_x(degrees_to_radians(-90.0)) * noobwerkz_client::glam::Quat::from_rotation_z(degrees_to_radians(-180.0)),
                scale: noobwerkz_client::glam::Vec3::splat(1.0),
            });
        }
    }

    let mut king_animgraph_definition = AnimationGraphDefinition::new();
    let root_node_def = GenericNodeDefinition::Sampler(SamplerNodeDefinition {
        speed: 1.0,
        animation_name: "Walk".to_owned(),
        looping: true,
        name: "walk".to_owned(),
    });

    let root = king_animgraph_definition.graph.add_node(root_node_def);

    king_animgraph_definition.root = Some(root);

    u.load_character(
        &king_path,
        "King",
        current_scene,
        &king_instances,
        &king_animgraph_definition,
        &mut gfx_ctx.device,
        &mut gfx_ctx.queue,
        &gfx_ctx.debug_material,
        &gfx_ctx.texture_bind_group_layout,
        &gfx_ctx.bone_matrices_bind_group_layout,
    );

    let mut avocado_path = path.clone();
    avocado_path.push("Avocado.bin");

    let avocado = u.asset_mgr.load_protobuf_3d_model_from_file(
        &avocado_path,
        "Avocado",
        &mut gfx_ctx.device,
        &mut gfx_ctx.queue,
        &gfx_ctx.debug_material,
        &gfx_ctx.texture_bind_group_layout,
    );

    match avocado {
        Ok(val) => {
            let mut instances = Instances::<Instance3D>::new();
            for x in 0..10 {
                for z in 0..10 {
                    instances.push(Instance3D {
                        position: noobwerkz_client::glam::Vec3::from_array([
                            SPACE_BETWEEN * x as f32,
                            0.0,
                            SPACE_BETWEEN * z as f32,
                        ]),
                        orientation: noobwerkz_client::glam::Quat::IDENTITY,
                        scale: noobwerkz_client::glam::Vec3::splat(10.0),
                    });
                }
            }
            u.scenes[current_scene]
                .model_nodes
                .push(Model3DNode::new(val, instances));
        }
        Err(err) => {
            println!("Could not load model from file. Error {}", err)
        }
    }

    lights.push(Light3DUniform::new(
        noobwerkz_client::glam::Vec3 {
            x: 5.0,
            y: 2.0,
            z: 5.0,
        },
        noobwerkz_client::glam::Vec3 {
            x: 1.0,
            y: 1.0,
            z: 1.0,
        },
        noobwerkz_client::glam::Vec3 {
            x: 0.0,
            y: 1.0,
            z: 1.0,
        },
        0.3,
        0.4,
        0.2,
    ));

    u.scenes[current_scene].cameras.push(c);

    let mut particles_definition_path = path.clone();
    particles_definition_path.push("spark.particle");

    let mut particles_image_path = path.clone();
    particles_image_path.push("sparkling-fireball.png");

    let image = image::ImageReader::open(particles_image_path)
        .unwrap()
        .decode()
        .unwrap();

    let rgba = image.as_bytes();
    println!(
        "Particle image width: {}, height: {}",
        image.width(),
        image.height()
    );
    gfx_ctx.particles_ctx.borrow_mut().register_texture(
        &gfx_ctx.device,
        &gfx_ctx.queue,
        "spark",
        rgba,
        image.width(),
        image.height(),
        &gfx_ctx.texture_bind_group_layout,
    );

    u.scenes[current_scene]
        .particle_system
        .borrow_mut()
        .register(
            "yellow-spark",
            ParticleEffect::parse(
                std::fs::read_to_string(particles_definition_path)
                    .unwrap()
                    .as_str(),
            ),
        );

    for x in 0..10 {
        for z in 0..10 {
            u.scenes[current_scene].particle_system.borrow_mut().spawn(
                "yellow-spark",
                [SPACE_BETWEEN * x as f32, 1.0, SPACE_BETWEEN * z as f32],
            );
        }
    }

    let mut buildings_path = path.clone();
    buildings_path.push("building_models");

    if !buildings_path.exists() {
        println!("Buildings path must exist");
    }
    if !buildings_path.is_dir() {
        println!("Building path must be a directory");
    }

    // TODO: Make this into a method somewhere in the client code
    for entry in fs::read_dir(buildings_path.clone()).unwrap() {
        let building_piece_filepath = entry.unwrap().path();
        if building_piece_filepath.extension().is_some() {
            if building_piece_filepath.extension().unwrap() == "bin" {
                let name = building_piece_filepath
                    .file_prefix()
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .to_owned();
                let data = fs::read(&building_piece_filepath).unwrap();
                let model_proto = SerializedModel3DProtobuf::decode(data.as_slice()).unwrap();
                let building_piece_model_idx = u
                    .asset_mgr
                    .load_3d_model_from_protobuf(
                        model_proto,
                        &gfx_ctx.debug_material,
                        &building_piece_filepath.parent().unwrap(),
                        &mut gfx_ctx.device,
                        &mut gfx_ctx.queue,
                        &gfx_ctx.texture_bind_group_layout,
                    )
                    .unwrap();
                let mut shapes = Vec::new();
                let model_proto = SerializedModel3DProtobuf::decode(data.as_slice()).unwrap();
                let serialized = SerializedModel3D::from_protobuf(model_proto).unwrap();
                for (_i, v) in serialized.hulls.iter() {
                    for m in v {
                        let mut vertices = Vec::new();
                        for p in m.positions.iter() {
                            vertices.push(glam::Vec3::from_array(*p));
                        }
                        let mut indices = Vec::new();
                        for i in m.indices.chunks(3) {
                            indices.push([i[0], i[1], i[2]]);
                        }

                        let shared_shape = SharedShape::convex_hull(&vertices);
                        match shared_shape {
                            Some(val) => {
                                shapes.push((Pose3::new(Vec3::splat(0.0), Vec3::splat(0.0)), val));
                            }
                            None => {
                                // A degenerate mesh was found. Don't add it to the shared shapes...
                            }
                        }
                    }
                }

                let shape = SharedShape::compound(shapes);
                let building_piece_shape_idx = u.shapes.push(shape);
                let building_piece_bluprint_index = Building3DPieceBlueprintIndex::new(u.building_piece_blueprints.len());
                
                u.building_piece_blueprints.push(Building3DPieceBlueprint {model_idx: building_piece_model_idx, hulls: building_piece_shape_idx });
                u.building_pieces_by_name.insert(name.clone(), building_piece_bluprint_index);
                u.building_pieces_names.insert(building_piece_bluprint_index, name.clone());
            }
        }
    }

    // let mut voxels = Vec::new();
    // voxels.push(glam::IVec3::new(0, 0, 0));
    // voxels.push(glam::IVec3::new(0, 1, 0));
    // voxels.push(glam::IVec3::new(0, -1, 0));
    // voxels.push(glam::IVec3::new(1, 0, 0));
    // voxels.push(glam::IVec3::new(0, 0, 1));
    // voxels.push(glam::IVec3::new(0, 0, 2));

    // // terrain_texture_path.push("");
    // u.scenes[current_scene].add_terrain(
    //     Shape3D::Voxels(glam::Vec3::new(1.0, 1.0, 1.0), voxels),
    //     glam::Vec3::new(0.0, -5.0, 0.0),
    //     glam::Quat::IDENTITY,
    //     &mut u.asset_mgr,
    //     &mut gfx_ctx.device,
    //     &mut gfx_ctx.queue,
    //     &gfx_ctx.debug_material,
    //     &terrain_texture_path,
    //     &gfx_ctx.texture_bind_group_layout,
    // );

    // let terrain_texture_path = path.clone();
    // const HEIGHTFIELD_SIZE: usize = 1024;

    // let mut noise_1 = vec![0.0f32; HEIGHTFIELD_SIZE * HEIGHTFIELD_SIZE];
    // let mut noise_2 = vec![0.0f32; HEIGHTFIELD_SIZE * HEIGHTFIELD_SIZE];
    // let mut noise_params_path = path.clone();
    // noise_params_path.push("noise_params_1.json");

    // let noise_params_1 =
    //     Noise2DParameters::from_json(fs::read_to_string(noise_params_path).unwrap());

    // let mut noise_params_path = path.clone();
    // noise_params_path.push("noise_params_2.json");
    // let noise_params_2 =
    //     Noise2DParameters::from_json(fs::read_to_string(noise_params_path).unwrap());

    // make_fbm_perlin_noise_2d(&noise_params_1, 0.0, 0.0, HEIGHTFIELD_SIZE, 0, &mut noise_1);
    // make_fbm_perlin_noise_2d(&noise_params_2, 0.0, 0.0, HEIGHTFIELD_SIZE, 0, &mut noise_2);

    // let mut noise = vec![0.0f32; HEIGHTFIELD_SIZE * HEIGHTFIELD_SIZE];

    // for ((i, n1), n2) in noise_1.iter().enumerate().zip(noise_2.iter()) {
    //     noise[i] = 0.50 * n1 + 0.50 * n2;
    //     noise[i] *= 1.0 / 100.0;
    // }

    // let mut heightmap_path = path.clone();
    // heightmap_path.push("terrain.png");
    // let heightmap = fs::read(heightmap_path).unwrap();

    // let pixels = image::load_from_memory(&heightmap).unwrap();
    // println!(
    //     "Heightmap height: {}, width: {}",
    //     pixels.height(),
    //     pixels.width()
    // );

    // let pixels = pixels.grayscale();

    // let pixels = pixels.to_luma32f();

    // noise.clear();
    // for p in pixels.iter() {
    //     noise.push(*p);
    // }
    // //make_noise_terraces(&mut noise, 5.0);
    // // make_noise_raised_to_power(&mut noise, 2.0);
    // make_noise_zero_or_above(&mut noise);

    // u.scenes[current_scene].add_terrain(
    //     Shape3D::HeightMap(
    //         noise,
    //         HEIGHTFIELD_SIZE,
    //         glam::Vec3 {
    //             x: 128 as f32,
    //             y: 128 as f32,
    //             z: 128 as f32,
    //         },
    //     ),
    //     glam::Vec3::new(0.0, -32.0, 0.0),
    //     glam::Quat::IDENTITY,
    //     &mut u.asset_mgr,
    //     &mut gfx_ctx.device,
    //     &mut gfx_ctx.queue,
    //     &gfx_ctx.debug_material,
    //     &terrain_texture_path,
    //     &gfx_ctx.texture_bind_group_layout,
    // );

    u.scenes[current_scene].add_terrain(
        Shape3D::Cuboid(100.0, 0.0, 100.0),
        Vec3::ZERO,
        glam::Quat::IDENTITY,
        &mut u.asset_mgr,
        &mut gfx_ctx.device,
        &mut gfx_ctx.queue,
        &gfx_ctx.debug_material,
        &PathBuf::new(),
        &gfx_ctx.texture_bind_group_layout,
    );

    u.scenes[current_scene].add_terrain(
        Shape3D::Cuboid(10.0, 5.0, 10.0),
        Vec3::ZERO,
        glam::Quat::IDENTITY,
        &mut u.asset_mgr,
        &mut gfx_ctx.device,
        &mut gfx_ctx.queue,
        &gfx_ctx.debug_material,
        &PathBuf::new(),
        &gfx_ctx.texture_bind_group_layout,
    );

    u.scenes[current_scene].build_navmesh(
        &mut u.asset_mgr,
        &mut gfx_ctx.device,
        &mut gfx_ctx.queue,
        &gfx_ctx.debug_material,
        &gfx_ctx.texture_bind_group_layout,
    );
    println!("Built navmesh!");
}
