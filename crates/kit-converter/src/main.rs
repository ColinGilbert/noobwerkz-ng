use std::{fs, path::PathBuf, process::Command};

use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    pub input_dir: String,
    pub output_dir: String,
    pub concavity_threshold: f32,
}

fn main() {
    let args = Args::parse();
    let input_path = PathBuf::from(&args.input_dir);
    let output_path = PathBuf::from(&args.output_dir);

    if !input_path.exists() {
        println!("Input path must exist");
        return;
    }
    if !input_path.is_dir() {
        println!("Input path must be a directory");
        return;
    }
    if !output_path.exists() {
        println!("Output path must exist");
        return;
    }
    if !output_path.is_dir() {
        println!("Output path must be a directory");
        return;
    }

    for entry in fs::read_dir(input_path).unwrap() {
        let input_filepath = entry.unwrap().path();
        println!("File name: {}", input_filepath.clone().into_string().unwrap());
        if input_filepath.extension().is_some() {
            if input_filepath.extension().unwrap() == "gltf"
            || input_filepath.extension().unwrap() == "glb"
            {
                let mut output_filepath = output_path.clone();
                let mut output_filename = input_filepath.file_stem().unwrap().to_str().unwrap().to_owned();
                output_filename += ".bin";
                output_filepath.push(output_filename);
                Command::new("noobwerkz-gltf2-converter")
                    .arg(input_filepath.clone().into_string().unwrap())
                    .arg(output_filepath.clone().into_string().unwrap())
                    .arg(args.concavity_threshold.to_string())
                    .output()
                    .expect("process should execute successfully");
            }
            
            if input_filepath.extension().unwrap() == "png" {
                let mut output_filepath = output_path.clone();
                let output_filename = input_filepath.file_name().unwrap().to_str().unwrap().to_owned();
                output_filepath.push(output_filename);
                let _results = fs::copy(
                    input_filepath.clone().into_string().unwrap(),
                    output_filepath.clone().into_string().unwrap(),
                );
            }
        }
    }
}
