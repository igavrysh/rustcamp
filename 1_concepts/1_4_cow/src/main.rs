use std::ffi::OsStr;
use task_1_4::get_config_path;

fn main() -> Result<(), &'static OsStr> {
    let config_path = get_config_path()?;

    println!("using config: {}", config_path.to_string_lossy());

    Ok(())
}
