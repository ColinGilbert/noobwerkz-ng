use std::path::{Path, PathBuf};

use noobwerkz_proto::protobuf_schema::SerializedModel3DProtobuf;
use prost::Message;

use crate::texture::Texture;

pub fn load_protobuf_model(filepath: &std::path::Path) -> Option<SerializedModel3DProtobuf> {
    let mut path = PathBuf::new();
    for p in filepath {
        path.push(p);
    }
    println!("Full path {:?}", path.as_path());
    let data = std::fs::read(path.as_path());
    if data.is_err() {
        return None;
    }
    // let deserialized_results = SerializedModel3D::unpack(&data.unwrap());
    let deserialized_results = SerializedModel3DProtobuf::decode(&*data.unwrap());
    match deserialized_results {
        Ok(deserialized) => Some(deserialized),
        Err(err) => {
            println!("Error loading 3D model: {}", err);
            None
        }
    }
}

pub async fn load_binary(filepath: &Path) -> anyhow::Result<Vec<u8>> {
    let data = { std::fs::read(filepath)? };

    Ok(data)
}

pub async fn load_texture(
    filepath: &Path,
    is_normal_map: bool,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture_bind_group_layout: &wgpu::BindGroupLayout,
) -> anyhow::Result<Texture> {
    let data = load_binary(filepath).await?;
    Texture::from_bytes(
        device,
        queue,
        &data,
        filepath.to_str().expect("Filepath must exist"),
        is_normal_map,
        texture_bind_group_layout,
        None,
    )
}
