use serde::Deserialize;

#[derive(Deserialize)]
pub struct MeResponse {
    name: String,
}

impl MeResponse {
    pub fn name(&self) -> &str {
        &self.name
    }
}
