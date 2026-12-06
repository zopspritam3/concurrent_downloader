use std::env;

pub fn get_env_vars() -> Result<(String, String), env::VarError> {
    let home = env::var("HOME")?;
    let json_path = env::var("JSON")?;
    Ok((home, json_path))
}
