use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug, Clone)]
pub struct Args {
    #[arg(short, long, default_value = "yt_shelf_output")]
    pub output_folder: PathBuf,

    #[arg(short, long, default_value = ".env")]
    pub env_path: PathBuf,
}
